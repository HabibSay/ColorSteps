// Morceaux de page. `build.mjs` les écrit dans le HTML, `main.js` les met à jour :
// la page est donc complète avant que la démo démarre, et même sans JavaScript.

const escape = (text) =>
  text.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const decimal = (value, lang) =>
  value.toLocaleString(lang, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const paint = ({ color, ink }) => `--bg:${color};--ink:${ink}`;

/** Met une valeur à la place de `{}` dans un texte. */
export const fill = (text, value) => text.replace("{}", () => value);

export const icon = (name) =>
  `<svg class="icon" aria-hidden="true"><use href="#icon-${name}"/></svg>`;

/** Rapport de contraste, arrondi vers le bas pour ne jamais surestimer. */
export const ratio = (value, lang) =>
  `<span>${decimal(Math.floor(value * 10) / 10, lang)}:1</span> <b>${value >= 7 ? "AAA" : "AA"}</b>`;

/** Nombre d'étapes et longueur du plus long code, dont dépend la taille du texte. */
export const fit = (steps) =>
  `--n:${steps.length};--len:${Math.max(...steps.map((step) => step.code.length))}`;

export const bands = (steps, live) =>
  steps
    .map((step, n) => {
      const tools = step.end
        ? ""
        : `<button type="button" data-key="edit-${n}" data-edit="${n}" aria-label="${fill(live.edit, n + 1)}">${icon("pencil")}</button>
      <button type="button" data-key="lock-${n}" data-lock="${n}" aria-label="${fill(live.lock, n + 1)}" aria-pressed="${step.locked}">${icon(step.locked ? "lock" : "lock-open")}</button>`;
      return `<li style="${paint(step)}">
      <button type="button" class="copy" data-key="copy-${n}" data-copy="${step.code}" aria-label="${fill(live.copy, step.code)}"><span>${n + 1}</span>${step.code}</button>
      ${tools}
      <span class="ratio">${ratio(step.contrast, live.lang)}</span>
    </li>`;
    })
    .join("\n");

export const strip = (colors) =>
  colors.map((color) => `<i style="background:${color}"></i>`).join("");

export const code = (exports, label) =>
  escape(exports.find(([name]) => name === label)[1]);

// Le nom des textes suit celui des fichiers : `linux-deb`, `linux-deb-text`…
const FILES = {
  windows: [
    ["windows-setup", /-setup\.exe$/],
    ["windows-portable", /portable\.exe$/],
  ],
  mac: [
    ["mac-arm", /_aarch64\.dmg$/, "arm"],
    ["mac-intel", /_x64\.dmg$/, "x86"],
  ],
  linux: [
    ["linux-deb", /\.deb$/],
    ["linux-appimage", /\.AppImage$/],
  ],
};

/** Liens d'un système, tirés de la dernière version publiée. */
export function downloads(release, system, { page, live }) {
  const links = FILES[system].flatMap(([name, pattern, processor = ""]) => {
    const file = release.assets.find((asset) => pattern.test(asset.name));
    if (!file) return [];
    const size = fill(live.megabytes, decimal(file.size / 1e6, live.lang));
    return `<li><a class="button" data-processor="${processor}" href="${file.browser_download_url}">${icon("download")}<span>${page[name]}</span><small>${size}</small></a><p>${page[`${name}-text`]}</p></li>`;
  });
  if (!links.length) throw new Error(`La version ${release.tag_name} n'a rien pour ${system}`);
  return links.join("\n");
}

/** Système du visiteur, ou `null` s'il ne peut pas lancer l'application. */
export function systemOf({ userAgent, maxTouchPoints = 0 }) {
  if (/Android|iPhone|iPad|CrOS/.test(userAgent)) return null;
  if (/Windows/.test(userAgent)) return "windows";
  // Un iPad se présente comme un Mac, mais avec un écran tactile.
  if (/Macintosh/.test(userAgent)) return maxTouchPoints > 1 ? null : "mac";
  return /Linux/.test(userAgent) ? "linux" : null;
}
