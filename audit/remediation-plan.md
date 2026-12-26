# Plan de remédiation priorisé — ColorSteps

Priorisation par **blast radius**, impact métier, réversibilité et effort.
Chaque action a un gate de validation (critère d'acceptation).

## Vague 1 — Critique / bloquant (sécurité + build)

| # | Action | Findings | Effort | Réversible | Gate de validation |
|---|--------|----------|--------|------------|--------------------|
| R1 | Désactiver `nodeIntegration`, activer `contextIsolation`, ajouter un `preload.js` exposant `window.api` (close/minimize/reload/copyText) et handlers `ipcMain` | S1, O2(remote) | M | Oui | grep `require('electron')`/`remote` = 0 dans src ; app lance ; boutons fenêtre OK |
| R2 | Déclarer `v-hotkey` dans dependencies (ou retirer l'import s'il est inutile) | O1 | XS | Oui | `npm install && npm run electron:build` exit 0 |
| R3 | Retirer le lien CDN Font Awesome (non utilisé) + CSP `default-src 'self'` appliquée en production via `onHeadersReceived` | S2 | S | Oui | 0 requête externe au boot ; app offline OK |

## Vague 2 — Fiabilité UX

| # | Action | Findings | Effort | Gate |
|---|--------|----------|--------|------|
| R4 | Réécrire les interactions All.vue en pilotage par état Vue (`shownIndex`, `closingIndex`, `copiedIndex`) au lieu de `addEventListener` dans `updated/mounted/watch` | O4 | M | Après 20 chgts de steps : 1 overlay ferme = 1 handler ; pas de doubling |
| R5 | Supprimer `clipboard.clear()` et le cycle `execCommand(copy/paste)` ; `randomHexCode` écrit directement `color1/color2` avec `#RRGGBB` (padStart) | S4, O4 | S | presse-papiers utilisateur préservé ; hex toujours 6 chiffres |

## Vague 3 — Maintenabilité / hygiène (non bloquant)

| # | Action | Findings | Effort | Gate |
|---|--------|----------|--------|------|
| R6 | Retirer dépendances mortes (`vue-qr`, `base64-img`, `vue-router`+plugin) et renommer `package.json.name` (`qrcode` → `colorsteps`) | O2, dette identité | S | build OK après purge |
| R7 | Extraire la logique couleur (hex/rgb/hsl/interpolate) en module pur `src/utils/color.js` + tests unitaires | O4, QMaint | M | tests passent ; All.vue importe le module |
| R8 | Ajouter CI (`npm ci`, `lint`, `audit --audit-level=high`, build Electron) + `.gitignore` du `dist_electron/` | O3 | M | pipeline vert ; dist non versionné |
| R9 | Plan d'upgrade Electron LTS + remplacement `vuesax` alpha (spike séparé) | S3 | L | Partiel (spike) — vérifier matrice de compat |

## Séquence conseillée

R2 → R1 → R3 (vague 1 ensemble : mêmes fichiers, refactor IPC cohérent) puis
R4 → R5 (All.vue), puis R6 → R8 → R7 → R9.

## Notes d'exécution

- Les vagues 1 et 2 touchent `background.js`, `vue.config.js`, `index.html`,
  `App.vue`, `Option.vue`, `All.vue`, `package.json` → regrouper en une passe
  pour éviter un état intermédiaire non fonctionnel.
- R9 (upgrade Electron) est volontairement **différé** : changement majeur à
  valider par un run réel ; non tenté automatiquement ici.
