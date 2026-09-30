# ColorSteps

Application desktop (Electron + Vue 3) générant un dégradé d'étapes de couleur
entre deux codes hexadécimaux, avec copie dans le presse-papiers.

Stack : **electron-vite** (Vite/esbuild/rollup), **Vue 3**, **electron-builder**,
**Vitest**. Aucune dépendance à Vue CLI / webpack (donc aucun contournement
OpenSSL requis).

## Structure

```
src/
  main/index.js        # process principal Electron (fenêtre, IPC, CSP)
  preload/index.js     # pont contextBridge -> window.api
  index.html           # entrée du renderer
  main.js              # bootstrap Vue 3 (createApp)
  App.vue
  components/          # Option.vue, All.vue, Notification.vue
  utils/color.js       # logique couleur pure (testée)
  assets/              # icônes SVG
tests/unit/            # tests Vitest
electron.vite.config.mjs
```

## Commandes

```
npm install        # installer les dépendances
npm run dev        # développement (electron-vite dev, rechargement à chaud)
npm run build      # bundling main + preload + renderer dans out/
npm run dist       # build + packaging electron-builder (release/)
npm run test:unit  # tests unitaires (Vitest)
npm run lint       # ESLint (plugin-vue Vue 3)
```

### Note — binaire Electron sous `allow-scripts`
Si ton projet utilise `@lavamoat/allow-scripts`, les scripts `postinstall` de
`electron` (et `esbuild`) peuvent être bloqués, empêchant le téléchargement du
binaire Electron. Pour le développement/`dist`, autorise puis installe :
```
npm install-scripts approve electron esbuild   # ou: npx allow-scripts approve electron
node node_modules/electron/install.js
```
(`npm run build` n'a **pas** besoin du binaire : il ne fait que compiler.)

## Direction visuelle

UI repensée en **« éditorial / bold »** : la couleur est le héro. Grille 32/68
(panneau de contrôles + poster de bandes full-height), typographie display
Archivo + Inter, contraste texte/couleur automatique, overlay de détail plein
écran, raccourcis clavier (R, ←/→, Entrée, C, Échap), accessibility ARIA.
Détails : `docs/superpowers/specs/2026-09-30-colorsteps-ui-redesign-design.md`.
