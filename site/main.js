import { ask, load } from "./engine.js";
import { bands, code, fill, fit, icon, strip, systemOf } from "./views.js";

const $ = (selector) => document.querySelector(selector);
const $$ = (selector) => document.querySelectorAll(selector);

const demo = $("#demo");
const frame = $("#window");
const ramp = $("#ramp");
const picker = $("#picker");
const output = $("#code");
const status = $("#status");

let leaving;
/** Message en bas de l'écran. `paint` y montre la couleur copiée. */
function say(text, { paint = "", problem = false } = {}) {
  clearTimeout(leaving);
  // Un élément neuf à chaque fois : l'entrée se rejoue d'une copie à l'autre.
  const toast = document.createElement("p");
  toast.classList.toggle("problem", problem);
  if (!problem) toast.innerHTML = `<span style="${paint}">${icon("check")}</span>`;
  toast.append(text);
  status.replaceChildren(toast);
  if (!problem) leaving = setTimeout(() => status.replaceChildren(), 2500);
}

// `live` : les textes que la page écrit elle-même, dans sa langue.
const { live, ...state } = JSON.parse($("#state").textContent);
let exports = [];

// Téléchargement adapté à l'ordinateur du visiteur.

const system = systemOf(navigator);
if (system) {
  const section = $(`#${system}`);
  const main = $("#get");
  main.innerHTML = `${icon(system)}<span>${fill(live.downloadFor, section.querySelector("h3").textContent)}</span>`;
  // Sans certitude sur la distribution ou le processeur, le visiteur choisit.
  main.href = `#${system}`;
  const file = await fileFor(system, section);
  if (file) {
    main.href = file.href;
    file.classList.add("primary");
    // Le premier lancement demande une explication, à lire pendant l'attente.
    main.addEventListener("click", () => setTimeout(() => section.scrollIntoView(), 400));
  }
}

async function fileFor(system, section) {
  if (system === "windows") return section.querySelector("a");
  if (system === "linux") return null;
  // Seuls les navigateurs issus de Chromium distinguent les deux sortes de Mac.
  const hints = await navigator.userAgentData?.getHighEntropyValues?.(["architecture"]).catch(() => null);
  return hints?.architecture
    ? section.querySelector(`[data-processor="${hints.architecture}"]`)
    : null;
}

// Démo.

function render(reply) {
  state.palette = reply.palette;
  exports = reply.exports;
  const { from, to, mode, easing } = reply.palette;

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
  frame.style = fit(reply.steps);
  ramp.innerHTML = bands(reply.steps, live);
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

async function copy(text, message, paint) {
  try {
    await navigator.clipboard.writeText(text);
  } catch {
    say(live.copyRefused, { problem: true });
    return;
  }
  say(message, { paint });
}

const random = () =>
  `#${Math.floor(Math.random() * 0x1000000).toString(16).padStart(6, "0")}`;

function start() {
  demo.addEventListener("submit", (event) => event.preventDefault());
  demo.addEventListener("input", ({ target }) => {
    const { name, value } = target;
    if (name === "steps") update({ steps: Number(value) });
    else if (name === "mode" || name === "easing") update({ [name]: value });
    else if (name === "format") {
      state.format = value;
      update();
    } else if (name.endsWith("-picker")) update({}, { [name.replace("-picker", "")]: value });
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
  for (const button of $$("[data-shuffle]")) {
    button.addEventListener("click", () => update({}, { [button.dataset.shuffle]: random() }));
  }

  ramp.addEventListener("click", ({ target }) => {
    const button = target.closest("button");
    if (!button) return;
    const { copy: text, lock, edit } = button.dataset;
    if (text) copy(text, fill(live.copied, text), button.parentElement.style.cssText);
    else if (lock) update({}, { lock: Number(lock) });
    else openPicker(Number(edit), button);
  });

  for (const radio of $$("[name=path]")) {
    radio.addEventListener("change", () => update({ mode: radio.value }));
  }
  for (const radio of $$("[name=export]")) {
    radio.addEventListener("change", () => {
      state.export = radio.value;
      output.innerHTML = code(exports, state.export);
    });
  }
  $("#copy-code").addEventListener("click", () => copy(output.textContent, live.codeCopied));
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
  say(live.demoFailed, { problem: true });
}
