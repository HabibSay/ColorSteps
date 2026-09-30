# Revue d'architecture factuelle — ColorSteps

> Revue risque/qualité adossée aux preuves (code, config, git). Chaque constat
> cite son origine ; les éléments non vérifiés à l'exécution sont marqués
> **hypothèse** avec leur étape de validation.

## 1. Objectif & parties prenantes

- **But de l'architecture** : application desktop Electron légère générant un
  dégradé d'étapes de couleur entre deux codes hex, avec copie presse-papiers.
- **Parties prenantes** : mainteneur unique (projet perso), utilisateurs finaux
  desktop.
- **Tolérance au risque** : non déclarée ; en l'absence de données
  utilisateur/sensibles, le risque dominant est l'exécution de code arbitraire
  via le renderer (surface OS) et la reproductibilité du build.
- **Attributs qualité prioritaires** : sécurité, maintenabilité,
  portabilité/reproductibilité, fiabilité (UX).

## 2. Vue d'ensemble (conteneurs)

| Élément | Rôle | Evidence |
|--------|------|----------|
| `background.js` (main Electron) | Cycle de vie app, fenêtre, schéma `app://` | src/background.js |
| `index.html` + bundle renderer | UI Vue 2 (Option, All, Notification) | public/index.html, src/components/* |
| Renderer ↔ Node | Accès direct `require('electron')` / `remote` / `clipboard` | App.vue L13, Option.vue L12, All.vue L47 |
| CDN externe | Font Awesome distant | index.html L8 |

**Boundary violée** : le renderer a un accès Node complet (nodeIntegration), il
n'existe aucune frontière preload/IPC.

## 3. Constat principal de contexte (dette d'identité)

Le projet porte les traces d'un fork d'une app QR non nettoyée : `package.json`
`"name": "qrcode"`, dépendances `vue-qr` et `base64-img` inutilisées,
`vue-router`/`@vue/cli-plugin-router` déclarés sans routes. **Confidence élevée**
(aucun usage dans `src/`). Impact : surface de dépendances et bundle inutiles.

## 4. Constats (findings)

### S1 — nodeIntegration + remote dans le renderer — 🔴 Critique
- **Evidence** : vue.config.js L4 ; background.js L23 ; App.vue L13
  (`window.require('electron')`, `remote.getCurrentWindow()`) ; Option.vue L12 ;
  All.vue L47 (`import {clipboard} from "electron"`).
- **Attribut affecté** : sécurité (RCE potentielle si chaîne injectée).
- **Détail** : Electron 8 ⇒ `contextIsolation` désactivé par défaut ; `remote`
  supprimé depuis Electron 14 ⇒ blocage à l'upgrade.
- **Confidence** : élevée (statique). **Valider** : inspection `webPreferences`.

### S2 — Absence de CSP + ressource distante — 🟠 Moyen
- **Evidence** : index.html L8 (`pro.fontawesome.com`) ; aucune balise/en-tête CSP.
- **Attribut** : sécurité, portabilité offline.

### S3 — Dépendances EOL / alpha — 🟠 Moyen
- **Evidence** : package.json — Electron `^8`, `vuesax ^4.0.1-alpha.25`,
  `eslint ^6`, `@vue/cli-service ~4.5`. Aucun `npm audit`/CI.
- **Attribut** : sécurité, maintenabilité.
- **Hypothèse** : nombre exact de CVEs non vérifié. **Valider** : `npm audit`.

### S4 — Manipulation destructrice du presse-papiers — 🟡 Faible
- **Evidence** : All.vue L84/L95 `clipboard.clear('Text')` ; L79-93
  `document.execCommand('copy'/'paste')` ; L291 `writeText`.

### O1 — Dépendance fantôme `v-hotkey` — 🔴 Haute
- **Evidence** : main.js L3 `import VueHotkey from 'v-hotkey'` ; absent des
  `dependencies` de package.json (grep = 0), présent seulement dans yarn.lock.
- **Attribut** : reproductibilité/CI. **Impact** : `npm install && build` échoue.
- **Hypothèse** : comportement `npm` exact non exécuté. **Valider** : install propre.

### O2 — Divergence README/scripts + dépendances mortes — 🟡 Faible
- **Evidence** : README.md (`serve`/`build`) vs package.json (`electron:serve`/
  `electron:build`) ; deps inutilisées (vue-qr, base64-img, router).

### O3 — Aucun test / CI ; artefacts versionnés — 🟠 Moyen
- **Evidence** : pas de `tests/`, pas de `.github/workflows` ; `dist_electron/`
  commité ; `electron-builder` sans bloc `build:` de ciblage.

### O4 — Rendu DOM impératif & fuites de listeners — 🟡 Faible
- **Evidence** : All.vue `updated()` L54-58 rappelle `seeColor/closeColor/
  copyColor` qui ajoutent des `addEventListener` à chaque MAJ ; conditions `for`
  avec opérateur virgule (L270, L288) ; génération hex fragile (L77, L88).

## 5. Séparation courant vs cible

Les findings ci-dessus sont des **défauts du courant** prouvés en code/config, à
l'exception du comptage de CVEs (S3, hypothèse) et de l'échec d'install `npm`
(O1, hypothèse). Aucun constat ne repose sur une vue cible non atteinte.

## 6. Artefacts associés

- `risk-quality.dot` — heatmap attributs × éléments × risques.
- `risk-map.dot` — réseau de risques et chemins d'impact.
- `quality-scenarios.md` — scénarios qualité (stimulus/réponse/mesure).
- `remediation-plan.md` — remédiation priorisée (blast radius, effort, gates).

## 7. Caveats

- Audit statique : l'application n'a pas été lancée ; les constats d'exécution
  (O1, O4, S3-CVEs) nécessitent `npm install && npm run electron:serve` et
  `npm audit` pour être confirmés.
