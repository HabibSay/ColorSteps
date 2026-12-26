// Morceaux de page. `build.mjs` les écrit dans le HTML, `main.js` les met à jour :
// la page est donc complète avant que la démo démarre, et même sans JavaScript.

const escape = (text) =>
  text.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);
const decimal = (value, digits = 1) =>
  value.toLocaleString("fr-FR", { minimumFractionDigits: digits, maximumFractionDigits: digits });
const paint = ({ color, ink }) => `--bg:${color};--ink:${ink}`;
const icon = (name) => `<svg aria-hidden="true"><use href="#${name}"/></svg>`;

/** Rapport de contraste, arrondi vers le bas pour ne jamais surestimer. */
export const ratio = (value) =>
  `<span>${decimal(Math.floor(value * 10) / 10)}:1</span> <b>${value >= 7 ? "AAA" : "AA"}</b>`;

/** Couleurs des sections : la palette en sept étapes. */
export const theme = (page) =>
  page.map(({ color, ink }, n) => `--c${n}:${color};--i${n}:${ink}`).join(";");

/** Nombre d'étapes et longueur du plus long code, dont dépend la taille du texte. */
export const fit = (steps) =>
  `--n:${steps.length};--len:${Math.max(...steps.map((step) => step.code.length))}`;

export const bands = (steps) =>
  steps
    .map((step, n) => {
      const tools = step.end
        ? ""
        : `<button type="button" data-key="edit-${n}" data-edit="${n}" aria-label="Changer l’étape ${n + 1}">${icon("pencil")}</button>
      <button type="button" data-key="lock-${n}" data-lock="${n}" aria-label="Verrouiller l’étape ${n + 1}" aria-pressed="${step.locked}">${icon(step.locked ? "lock" : "unlock")}</button>`;
      return `<li style="${paint(step)}">
      <button type="button" class="copy" data-key="copy-${n}" data-copy="${step.code}" aria-label="Copier ${step.code}"><span>${n + 1}</span>${step.code}</button>
      ${tools}
      <span class="ratio">${ratio(step.contrast)}</span>
    </li>`;
    })
    .join("\n");

export const strip = (swatches) =>
  swatches.map(({ color }) => `<i style="background:${color}"></i>`).join("");

export const code = (exports, label) =>
  escape(exports.find(([name]) => name === label)[1]);

const FILES = {
  windows: [
    [/-setup\.exe$/, "Installateur", "Windows 10 et 11, 64 bits"],
    [/portable\.exe$/, "Version portable", "Se lance sans installation"],
  ],
  mac: [[/\.dmg$/, "Image disque", "Mac avec puce Apple (M1 et suivantes)"]],
  linux: [
    [/\.deb$/, "Paquet .deb", "Ubuntu 22.04, Debian 12 et plus récents"],
    [/\.AppImage$/, "AppImage", "Autres distributions, à rendre exécutable"],
  ],
};

/** Liens d'un système, tirés de la dernière version publiée. */
export const downloads = (release, system) =>
  FILES[system]
    .map(([pattern, label, detail]) => {
      const file = release.assets.find(({ name }) => pattern.test(name));
      if (!file) throw new Error(`La version ${release.tag_name} n'a aucun fichier ${pattern}`);
      return `<li><a class="button" href="${file.browser_download_url}">${label}<small>${decimal(file.size / 1e6)} Mo</small></a><p>${detail}</p></li>`;
    })
    .join("\n");

/** Système du visiteur, ou `null` s'il ne peut pas lancer l'application. */
export function systemOf({ userAgent, maxTouchPoints = 0 }) {
  if (/Android|iPhone|iPad|CrOS/.test(userAgent)) return null;
  if (/Windows/.test(userAgent)) return "windows";
  // Un iPad se présente comme un Mac, mais avec un écran tactile.
  if (/Macintosh/.test(userAgent)) return maxTouchPoints > 1 ? null : "mac";
  return /Linux/.test(userAgent) ? "linux" : null;
}
