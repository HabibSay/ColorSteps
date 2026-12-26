import { ask, load } from "./engine.js";
import { bands, code, fit, strip, systemOf, theme } from "./views.js";

const $ = (selector) => document.querySelector(selector);
const $$ = (selector) => document.querySelectorAll(selector);

const demo = $("#demo");
const ramp = $("#ramp");
const picker = $("#picker");
const output = $("#code");
const status = $("#status");

function say(text, problem = false) {
  status.textContent = text;
  status.classList.toggle("problem", problem);
}

let state = JSON.parse($("#state").textContent);
let exports = [];

// Téléchargement adapté à l'ordinateur du visiteur.

const system = systemOf(navigator);
if (system) {
  const section = $(`#${system}`);
  const main = $("#download");
  section.classList.add("yours");
  main.firstChild.data = `Télécharger pour ${section.querySelector("h3").textContent}`;
  if (system === "linux") {
    // Rien n'indique la distribution : au visiteur de choisir entre les deux.
    main.href = "#linux";
  } else {
    main.href = section.querySelector("a").href;
    // Le premier lancement demande une explication, à lire pendant l'attente.
    main.addEventListener("click", () => setTimeout(() => section.scrollIntoView(), 400));
  }
}

// Démo.

function render(reply) {
  state.palette = reply.palette;
  exports = reply.exports;
  const { from, to, mode, easing } = reply.palette;

  document.documentElement.style = theme(reply.page);
  $("meta[name=theme-color]").content = from;
  for (const [name, color] of [["from", from], ["to", to]]) {
    demo.elements[`${name}-picker`].value = color.toLowerCase();
    const field = demo.elements[name];
    field.removeAttribute("aria-invalid");
    // Ne pas réécrire sous les doigts de la personne qui tape.
    if (field !== document.activeElement) field.value = color;
  }
  demo.elements.steps.value = reply.steps.length;
  $("#count").textContent = reply.steps.length;
  demo.elements.easing.value = easing;
  for (const radio of $$("[name=mode], [name=path]")) radio.checked = radio.value === mode;

  const focused = document.activeElement?.dataset?.key;
  ramp.classList.remove("opening");
  ramp.style = fit(reply.steps);
  ramp.innerHTML = bands(reply.steps);
  if (focused) ramp.querySelector(`[data-key="${focused}"]`)?.focus();
  for (const row of $$("[data-strip]")) row.innerHTML = strip(reply.modes[row.dataset.strip]);
  output.innerHTML = code(exports, state.export);
}

/** Envoie un changement au moteur. Renvoie faux si la couleur est illisible. */
function update(change = {}, action = null) {
  const palette = { ...state.palette, ...change };
  const reply = ask({ palette, format: state.format, action });
  if (reply) render(reply);
  return Boolean(reply);
}

let copied;
async function copy(text, target) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    say("Le navigateur refuse la copie. Sélectionnez le code à la main.", true);
    return;
  }
  clearTimeout(copied);
  for (const element of $$(".copied")) element.classList.remove("copied");
  target.classList.add("copied");
  say(`Copié : ${text}`);
  copied = setTimeout(() => {
    target.classList.remove("copied");
    say("");
  }, 1400);
}

const random = () =>
  `#${Math.floor(Math.random() * 0x1000000).toString(16).padStart(6, "0")}`;

function start() {
  demo.addEventListener("submit", (event) => event.preventDefault());
  demo.addEventListener("input", ({ target }) => {
    const { name, value } = target;
    if (name === "steps") update({ steps: Number(value) });
    else if (name === "mode" || name === "easing") update({ [name]: value });
    else if (name.endsWith("-picker")) update({}, { [name.replace("-picker", "")]: value });
    else if (!update({}, { [name]: value })) target.setAttribute("aria-invalid", "true");
  });
  // En quittant un champ, il reprend la dernière couleur valide.
  demo.addEventListener("focusout", ({ target }) => {
    if (target.name === "from" || target.name === "to") {
      target.value = state.palette[target.name];
      target.removeAttribute("aria-invalid");
    }
  });
  $("#swap").addEventListener("click", () => update({}, "swap"));
  $("#shuffle").addEventListener("click", () => {
    update({ from: random().toUpperCase(), to: random().toUpperCase(), anchors: [] });
  });

  ramp.addEventListener("click", ({ target }) => {
    const button = target.closest("button");
    if (!button) return;
    const { copy: text, lock, edit } = button.dataset;
    if (text) copy(text, button.parentElement);
    else if (lock) update({}, { lock: Number(lock) });
    else openPicker(Number(edit), button);
  });

  for (const radio of $$("[name=path]")) {
    radio.addEventListener("change", () => update({ mode: radio.value }));
  }
  for (const radio of $$("[name=format]")) {
    radio.addEventListener("change", () => {
      state.format = radio.value;
      update();
    });
  }
  for (const radio of $$("[name=export]")) {
    radio.addEventListener("change", () => {
      state.export = radio.value;
      output.innerHTML = code(exports, state.export);
    });
  }
  $("#copy-code").addEventListener("click", ({ currentTarget }) =>
    copy(output.textContent, currentTarget),
  );
  // La page montre déjà ce dégradé : seuls les autres exports manquent.
  exports = ask({ palette: state.palette, format: state.format }).exports;
}

// Un seul nuancier pour toutes les bandes : elles sont réécrites à chaque
// changement, ce qui le refermerait s'il était dans l'une d'elles.
let edited = 0;
picker.addEventListener("input", () => update({}, { paint: [edited, picker.value] }));
function openPicker(index, button) {
  edited = index;
  const box = button.getBoundingClientRect();
  picker.style.left = `${box.left + scrollX}px`;
  picker.style.top = `${box.bottom + scrollY}px`;
  picker.value = ask({ palette: state.palette }).steps[index].color.toLowerCase();
  if (picker.showPicker) picker.showPicker();
  else picker.click();
}

try {
  const file = await fetch(new URL("engine.wasm", import.meta.url));
  if (!file.ok) throw new Error(`engine.wasm : ${file.status}`);
  await load(await file.arrayBuffer());
  start();
} catch (error) {
  console.error(error);
  say("La démo n’a pas démarré. Rechargez la page, ou essayez l’application.", true);
}
