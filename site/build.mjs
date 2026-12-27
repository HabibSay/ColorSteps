// Écrit le site dans site/dist, en anglais et en français, et dans site/moved ce qui y renvoie depuis son
// ancienne adresse. La dernière version publiée arrive par l'entrée standard, pour que les liens de
// téléchargement soient toujours les bons :
//
//   gh api repos/HabibSay/ColorSteps/releases/latest | node site/build.mjs

import { cpSync, mkdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { ask, load } from "./engine.js";
import { en, fr } from "./texts.mjs";
import { announced, bands, code, downloads, fit, icon, strip } from "./views.js";

const site = (path) => new URL(path, import.meta.url);
const read = (path) => readFileSync(site(path), "utf8");

const start = {
  palette: { from: "#FFC247", to: "#C2185B", steps: 5, mode: "oklab", easing: "linear" },
  format: "hex",
  export: "Variables",
};

const wasm = site("engine/target/wasm32-unknown-unknown/release/colorsteps_site.wasm");
await load(readFileSync(wasm));
const release = JSON.parse(readFileSync(0, "utf8"));
const reply = ask(start);

const home = "https://colorsteps.pages.dev/";

/** Le nom du site dans les résultats de recherche. */
const named = { "@context": "https://schema.org", "@type": "WebSite", name: "ColorSteps", url: home };

/** L'application, décrite pour les moteurs de recherche. Une note n'y a sa place que si elle est vraie. */
const about = ({ path, live, page }, version) => ({
  "@context": "https://schema.org",
  "@type": "SoftwareApplication",
  name: "ColorSteps",
  description: page.description,
  url: home + path,
  image: `${home}images/share-${live.lang}.png`,
  screenshot: `${home}images/application-${live.lang}.png`,
  applicationCategory: "DesignApplication",
  operatingSystem: "Windows, macOS, Linux",
  softwareVersion: version,
  downloadUrl: `${home}${path}#download`,
  offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
  license: "https://github.com/HabibSay/ColorSteps/blob/main/LICENSE",
  author: { "@type": "Person", name: "HabibSay", url: "https://github.com/HabibSay" },
  sameAs: "https://github.com/HabibSay/ColorSteps",
});

/** Le plan du site : chaque page, avec ses traductions. */
const sitemap = (languages) => {
  const links = languages.map(({ path, live }) =>
    `    <xhtml:link rel="alternate" hreflang="${live.lang}" href="${home}${path}"/>`);
  const pages = languages.map(({ path }) =>
    `  <url>\n    <loc>${home}${path}</loc>\n${links.join("\n")}\n  </url>`);
  return `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${pages.join("\n")}
</urlset>
`;
};

/** Une page dans une langue. `root` mène de son adresse à la racine du site. */
function render(file, { live, page: texts, ...language }, root = language.path && "../") {
  const version = release.tag_name.replace(/^v/, "");
  const parts = {
    ...language,
    otherLocale: { en, fr }[language.other].locale,
    about: JSON.stringify([named, about({ ...language, live, page: texts }, version)]),
    lang: live.lang,
    home,
    root,
    icons: read("icons.svg"),
    from: reply.palette.from,
    to: reply.palette.to,
    steps: String(reply.steps.length),
    fit: fit(reply.steps),
    bands: bands(reply.steps, live),
    code: code(reply.exports, start.export),
    state: JSON.stringify({ ...start, palette: reply.palette, live }),
    version,
  };
  for (const [mode, colors] of Object.entries(reply.modes)) parts[`strip-${mode}`] = strip(colors);
  for (const system of ["windows", "mac", "linux"]) {
    parts[system] = downloads(release, system, { page: texts, live });
  }
  const pick = (from, name) => {
    if (!(name in from)) throw new Error(`${file} demande « ${name} », inconnu`);
    return from[name];
  };

  let page = announced(read(file), parts.version)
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
  const chosen = { mode: start.palette.mode, format: start.format, export: start.export };
  for (const [name, value] of Object.entries(chosen)) {
    page = page.replace(`name="${name}" value="${value}"`, "$& checked");
  }
  return page;
}

for (const folder of ["dist", "moved"]) rmSync(site(folder), { recursive: true, force: true });
for (const language of [en, fr]) {
  for (const folder of ["dist", "moved"]) mkdirSync(site(`${folder}/${language.path}`), { recursive: true });
  writeFileSync(site(`dist/${language.path}index.html`), render("index.html", language));
  // Cette page répond à n'importe quelle adresse : ses liens partent de la racine.
  writeFileSync(site(`dist/${language.path}404.html`), render("404.html", language, "/"));
  writeFileSync(site(`moved/${language.path}index.html`), render("moved.html", language));
}
writeFileSync(site("dist/sitemap.xml"), sitemap([en, fr]));
writeFileSync(site("dist/robots.txt"), `User-agent: *\nAllow: /\n\nSitemap: ${home}sitemap.xml\n`);
for (const file of ["style.css", "main.js", "engine.js", "views.js", "fonts", "images"]) {
  cpSync(site(file), site(`dist/${file}`), { recursive: true });
}
cpSync(wasm, site("dist/engine.wasm"));
cpSync(site("../assets/icon.svg"), site("dist/icon.svg"));
cpSync(site("../assets/icon.ico"), site("dist/favicon.ico"));
cpSync(site("../assets/icons/128x128@2x.png"), site("dist/icon.png"));
