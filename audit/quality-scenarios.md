# Scénarios qualité — ColorSteps

Chaque scénario = Stimulus → Réponse → Mesure → Preuves requises. État
attendu après correctifs.

## Sécurité

### QS-1 Isolation du renderer (S1)
- **Stimulus** : une chaîne malveillante est injectée via une entrée du
  renderer (v-model hex, contenu distant).
- **Réponse** : le renderer n'a aucun accès Node ; `window.require` est
  indéfini ; seules les API exposées par `preload` (`window.api.*`) sont
  accessibles via IPC validé côté main.
- **Mesure** : `nodeIntegration=false`, `contextIsolation=true`, 0 `require`
  Electron dans les composants.
- **Preuves** : background.js webPreferences, src/preload.js, absence de
  `window.require`/`remote` dans App/Option/All.

### QS-2 politique CSP & offline (S2)
- **Stimulus** : l'app démarre sans réseau.
- **Réponse** : aucune ressource externe n'est requise (Font Awesome retiré) ;
  un en-tête CSP restrictif est appliqué en production.
- **Mesure** : 0 requête CDN ; CSP = `default-src 'self'`, `script-src 'self'`,
  `style-src 'self' 'unsafe-inline'`, `img-src 'self' data:`.
- **Preuves** : index.html sans lien externe ; onHeadersReceived (prod only).

### QS-3 dépendances à jour (S3)
- **Stimulus** : `npm audit` / `npm outdated`.
- **Réponse** : Electron LTS courant, aucune lib `alpha` en prod.
- **Mesure** : vulnérabilités critiques/hautes = 0.
- **Preuves** : package.json + sortie `npm audit` (hypothèse à valider).

## Reproductibilité / Opérations

### QO-1 build reproductible (O1)
- **Stimulus** : `npm install` propre puis `npm run electron:build`.
- **Réponse** : build réussit sans module manquant (`v-hotkey` déclaré).
- **Mesure** : exit code 0.
- **Preuves** : package.json dependencies.

### QO-2 portage sans `remote`
- **Stimulus** : upgrade Electron ≥ 14.
- **Réponse** : aucun usage de `remote` (supprimé) ; fenêtre/clipboard via IPC.
- **Mesure** : grep `remote` = 0 dans src.

## Fiabilité / UX

### QU-1 copie fiable (S4, O4)
- **Stimulus** : clic "Copier" puis clic "aléatoire".
- **Réponse** : le texte copié atteint le presse-papiers ; le presse-papiers
  utilisateur n'est jamais effacé (pas de `clipboard.clear`) ; les
  notifications/overlays ne s'empilent pas.
- **Mesure** : 1 seul gestionnaire par interaction ; pas d'accumulation de
  listeners après N modifications de `steps`.
- **Preuves** : All.vue piloté par état Vue (`shownIndex`, `copiedIndex`).

### QU-2 génération hex valide (O4)
- **Stimulus** : clic "Aléatoire".
- **Réponse** : le code produit est toujours `#RRGGBB` (6 chiffres, padding).
- **Mesure** : 0 cas d'hex court rendant l'interpolation `null`.
- **Preuves** : `randomHex()` avec `padStart(6,'0')`.
