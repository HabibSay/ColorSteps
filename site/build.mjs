// Écrit le site dans site/dist, en anglais et en français. La dernière version publiée arrive par l'entrée
// standard, pour que les liens de téléchargement soient toujours les bons :
//
//   gh api repos/HabibSay/ColorSteps/releases/latest | node site/build.mjs

import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { ask, load } from "./engine.js";
import { en, fr } from "./texts.mjs";
import { bands, code, downloads, fit, icon, strip } from "./views.js";

const site = (path) => new URL(path, import.meta.url);
const read = (path) => readFileSync(site(path), "utf8");

const start = {
  palette: { from: "#FFC247", to: "#C2185B", steps: 9, mode: "oklab", easing: "linear" },
  format: "hex",
  export: "Tailwind 4",
};

const wasm = site("engine/target/wasm32-unknown-unknown/release/colorsteps_site.wasm");
await load(readFileSync(wasm));
const release = JSON.parse(readFileSync(0, "utf8"));
const reply = ask(start);

/** La page dans une langue. `root` mène de son adresse à la racine du site. */
function render({ live, page: texts, ...language }) {
  const parts = {
    ...language,
    lang: live.lang,
    root: language.path && "../",
    icons: read("icons.svg"),
    from: reply.palette.from,
    to: reply.palette.to,
    steps: String(reply.steps.length),
    fit: fit(reply.steps),
    bands: bands(reply.steps, live),
    code: code(reply.exports, start.export),
    state: JSON.stringify({ ...start, palette: reply.palette, live }),
    version: release.tag_name.replace(/^v/, ""),
  };
  for (const [mode, colors] of Object.entries(reply.modes)) parts[`strip-${mode}`] = strip(colors);
  for (const system of ["windows", "mac", "linux"]) {
    parts[system] = downloads(release, system, { page: texts, live });
  }
  const pick = (from, name) => {
    if (!(name in from)) throw new Error(`index.html demande « ${name} », inconnu`);
    return from[name];
  };

  let page = read("index.html")
    .replace(/\{\{icon ([\w-]+)\}\}/g, (_, name) => icon(name))
    .replace(/\{\{t ([\w-]+)\}\}/g, (_, name) => pick(texts, name))
    .replace(/\{\{([\w-]+)\}\}/g, (_, name) => pick(parts, name))
    .replace(/ *<p><\/p>\n/g, "");

  const ids = [...page.matchAll(/ id="([\w-]+)"/g)].map(([, id]) => id);
  for (const id of ids) {
    if (ids.indexOf(id) !== ids.lastIndexOf(id)) throw new Error(`« ${id} » désigne deux éléments`);
  }
  for (const [, id] of page.matchAll(/href="#([\w-]+)"/g)) {
    if (!ids.includes(id)) throw new Error(`Aucun élément « ${id} » dans la page`);
  }

  // Coche les réglages de départ.
  const { mode, easing } = start.palette;
  const chosen = { mode, path: mode, easing, format: start.format, export: start.export };
  for (const [name, value] of Object.entries(chosen)) {
    page = page.replace(`name="${name}" value="${value}"`, "$& checked");
  }
  return page;
}

rmSync(site("dist"), { recursive: true, force: true });
for (const language of [en, fr]) {
  mkdirSync(site(`dist/${language.path}`), { recursive: true });
  writeFileSync(site(`dist/${language.path}index.html`), render(language));
}
for (const file of ["style.css", "main.js", "engine.js", "views.js", "fonts", "images"]) {
  cpSync(site(file), site(`dist/${file}`), { recursive: true });
}
cpSync(wasm, site("dist/engine.wasm"));
cpSync(site("../assets/icon.svg"), site("dist/icon.svg"));
cpSync(site("../assets/icons/128x128@2x.png"), site("dist/icon.png"));
