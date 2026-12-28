// La fenêtre du plugin. `build.mjs` place avant ce fichier le pont vers le moteur
// (`load`, `ask`), les textes (`textsFor`) et le moteur lui-même (`ENGINE`).

const $ = (selector) => document.querySelector(selector);
const send = (message) => parent.postMessage({ pluginMessage: message }, "*");
const fill = (text, value) => text.replace("{}", () => value);

const texts = textsFor(navigator.language);
const state = {
  palette: { from: "#0EBEFF", to: "#FF42B3", steps: 10, mode: "oklab", easing: "linear" },
  name: "",
  as: "variables",
};
let reply;
let selection = [];

function translate() {
  document.documentElement.lang = texts.lang;
  for (const element of document.querySelectorAll("[data-t]")) {
    element.textContent = texts[element.dataset.t];
  }
  for (const element of document.querySelectorAll("[data-label]")) {
    element.setAttribute("aria-label", texts[element.dataset.label]);
    if (element.tagName === "BUTTON") element.title = texts[element.dataset.label];
  }
  $("#name").placeholder = texts.namePlaceholder;
}

function say(text, problem = false) {
  $("#status").textContent = text;
  $("#status").classList.toggle("problem", problem);
}

let saving;
function remember() {
  clearTimeout(saving);
  saving = setTimeout(() => send({ type: "settings", settings: state }), 400);
}

/** Demande un nouveau dégradé au moteur. Faux si une couleur est illisible. */
function update(change = {}, action = null) {
  const palette = Object.assign({}, state.palette, change);
  const answer = ask({ palette, name: state.name, action });
  if (!answer) return false;
  reply = answer;
  state.palette = reply.palette;
  render();
  return true;
}

function render() {
  const { from, to, steps, mode, easing } = state.palette;
  for (const [id, color] of [["from", from], ["to", to]]) {
    const field = $(`#${id}`);
    $(`#${id}-picker`).value = color.toLowerCase();
    field.removeAttribute("aria-invalid");
    // Ne pas réécrire sous les doigts de la personne qui tape.
    if (field !== document.activeElement) field.value = color;
  }
  const slider = $("#steps");
  slider.value = steps;
  slider.style.setProperty("--part", `${((steps - slider.min) / (slider.max - slider.min)) * 100}%`);
  $("#count").textContent = steps;
  $("#mode").value = mode;
  $("#easing").value = easing;
  $("#ramp").replaceChildren(...reply.steps.map(({ color, ink }) => {
    const band = document.createElement("li");
    band.style.background = color;
    band.style.color = ink;
    band.textContent = color;
    return band;
  }));
  $("#create").textContent = fill(texts.create, reply.steps.length);
  document.querySelector(`[name=as][value=${state.as}]`).checked = true;
}

function renderSelection() {
  const button = $("#take");
  button.disabled = !selection.length;
  $("#take-label").textContent = selection.length ? texts.take : texts.takeHelp;
  const shown = selection.length > 1 ? [selection[0], selection[selection.length - 1]] : selection;
  $("#take-colors").replaceChildren(...shown.map((color) => {
    const dot = document.createElement("i");
    dot.style.background = color;
    return dot;
  }));
}

function changed(action) {
  say("");
  const readable = action();
  if (readable) remember();
  return readable;
}

function listen() {
  for (const id of ["from", "to"]) {
    const field = $(`#${id}`);
    $(`#${id}-picker`).addEventListener("input", (event) => {
      changed(() => update({ [id]: event.target.value.toUpperCase() }));
    });
    field.addEventListener("input", () => {
      const readable = changed(() => update({}, { [id]: field.value }));
      field.toggleAttribute("aria-invalid", !readable);
    });
    field.addEventListener("blur", render);
  }
  $("#swap").addEventListener("click", () => changed(() => update({}, "swap")));
  $("#steps").addEventListener("input", (event) => {
    changed(() => update({ steps: Number(event.target.value) }));
  });
  for (const id of ["mode", "easing"]) {
    $(`#${id}`).addEventListener("change", (event) => {
      changed(() => update({ [id]: event.target.value }));
    });
  }
  $("#take").addEventListener("click", () => changed(() => {
    const change = { from: selection[0] };
    if (selection.length > 1) change.to = selection[selection.length - 1];
    return update(change);
  }));
  $("#name").addEventListener("input", (event) => {
    state.name = event.target.value;
    changed(() => update());
  });
  for (const radio of document.querySelectorAll("[name=as]")) {
    radio.addEventListener("change", () => {
      state.as = radio.value;
      say("");
      remember();
    });
  }
  $("#create").addEventListener("click", () => {
    $("#create").disabled = true;
    say(texts.creating);
    const name = state.name.trim();
    send({
      type: "create",
      as: state.as,
      group: reply.group,
      // Un nom sans aucune lettre lisible ne désigne rien.
      named: Boolean(name) && reply.group !== "gradient",
      title: name ? `ColorSteps - ${name}` : "ColorSteps",
      colors: reply.steps.map(({ color }) => color),
    });
  });
}

const MADE = { variables: "madeVariables", styles: "madeStyles", layers: "madeLayers" };

const receive = {
  settings({ settings }) {
    if (!settings) return;
    const { palette, name, as } = settings;
    if (as in MADE) state.as = as;
    if (typeof name === "string") state.name = $("#name").value = name;
    if (!palette || !update(palette)) update();
  },
  selection({ colors }) {
    selection = colors;
    renderSelection();
  },
  created({ as, name, updated, left }) {
    $("#create").disabled = false;
    const parts = [fill(updated ? texts.updated : texts[MADE[as]], name)];
    if (left) parts.push(left === 1 ? texts.leftOne : fill(texts.left, left));
    say(parts.join(" "));
  },
  failed({ reason }) {
    $("#create").disabled = false;
    say(fill(texts.failed, reason), true);
  },
};

translate();
load(Uint8Array.from(atob(ENGINE), (c) => c.charCodeAt(0))).then(() => {
  update();
  renderSelection();
  listen();
  window.addEventListener("message", ({ data }) => {
    const message = data && data.pluginMessage;
    if (message && message.type in receive) receive[message.type](message);
  });
  send({ type: "ready" });
}).catch((error) => {
  console.error(error);
  $("#create").disabled = true;
  say(texts.broken, true);
});
