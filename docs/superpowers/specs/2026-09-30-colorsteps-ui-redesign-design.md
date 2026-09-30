# ColorSteps — Refonte UI (direction « Éditorial / Bold »)

- **Date** : 2026-09-30
- **Statut** : spec soumis à relecture (pré-implémentation)
- **Portée** : refonte visuelle complète de l'app ColorSteps, en conservant la
  logique métier existante (`src/utils/color.js`, IPC/presse-papiers, Electron).
- **Hors portée** : nouvelle fonctionnalité métier, backend, i18n.

## 1. Objectif & principes

Transformer ColorSteps (générateur de dégradé d'étapes entre deux couleurs) en
une interface **éditoriale et audacieuse** où **la couleur est le protagoniste** :
grands contrastes, hiérarchie typographique marquée, grille asymétrique assumée,
thème sombre conservé.

Principés directeurs :
- La couleur prime sur l'UI ; les chromes restent sobres.
- Aucune teinte de dégradé en dur : tout découle de `color1`/`color2` au runtime.
- Réutiliser la logique couleur déjà extraite et testée (`utils/color.js`).
- Accessibilité non négociable (contraste auto, clavier, `prefers-reduced-motion`).
- Migration incrémentale : chaque composant livré indépendamment, build toujours vert.

## 2. Structure & layout (piste « A — Poster éditorial »)

Fenêtre Electron frameless, titlebar custom.

- **Grille** : `grid-template-columns: minmax(260px, 32%) 1fr`
  - Colonne gauche ≈ 32 % : panneau de contrôles (sobre, labels condensés UPPERCASE).
  - Colonne droite ≈ 68 % : **bandes de dégradé full-height** juxtaposées (gap 0),
    chaque bande affichant un **numéro d'étape en display XXL** + son **hex**.
- **Overlay détail** (clic sur une bande) : plein écran typographique, hex géant
  dans la teinte de la couleur, actions Copier / Fermer.
- **Toast** de confirmation de copie (réutilise l'animation existante).
- Taille mini de fenêtre portée à **900×560** (le poster respire).

## 3. Design tokens

### Typographie
- Display : *Archivo Expanded* (fallback *Space Grotesk*) 700/800 — titre, numéros
  d'étape, hex de l'overlay.
- UI : *Inter* 500/600 — labels (UPPERCASE, letter-spacing), valeurs, inputs.
- Échelle (base 16) : `--text-xs:12 / --text-sm:14 / --text-base:16 /
  --text-lg:20 / --text-xl:28 / --text-2xl:44 / --text-display:clamp(48px,8vw,72px)`.
- Polices servies **en local** (self-host, aucun CDN) → cohérent avec la CSP
  `default-src 'self'` déjà appliquée en production.

### Couleurs (chromes)
```
--bg         #16181F
--bg-elev    #1F222C
--fg         #F4F5F7
--fg-muted   #9AA0AE
--border     #2A2E3A
--accent     #4C8DDD
```
- Teintes de dégradé = runtime uniquement (jamais en dur).
- Couleur de texte posée sur une bande = `adjust(color)` (contraste noir/blanc
  automatique, déjà implémenté et testé).

### Spacing / grid / formes
- Échelle 4 px : `4 8 12 16 24 32 48 64`.
- Rayons : `--r-sm:6 / --r-md:12 / --r-lg:20`.
- Ombres douces pour overlays ; pas d'effets décoratifs superflus (YAGNI).

### Motion
- Transitions `180ms cubic-bezier(.165,.84,.44,1)` ; animations unfold/zoom
  conservées pour l'overlay. `prefers-reduced-motion` → animations neutralisées.

## 4. Composants (responsabilité unique, testables)

| Composant | Rôle | Dépendances |
|---|---|---|
| `TitleBar.vue` | zone drag + fermer/réduire (Hugeicons) | `window.api` |
| `ControlsPanel.vue` | orchestre inputs + slider + random | `utils/color` |
| `ColorInput.vue` | swatch + champ hex + libellé (1 couleur) | `props:modelValue` |
| `StepsSlider.vue` | slider steps + valeur display | `props:min,max` |
| `GradientPoster.vue` | rendu des bandes full-height | `props:colors[]` |
| `GradientBand.vue` | 1 bande (n°, hex, couleur, clic) | `props:color,index`, `utils/color` |
| `ColorDetailOverlay.vue` | détail plein écran + Copier | `props:color`, `window.api` |
| `CopyToast.vue` | confirmation copie | `props:titleCode` |

`All.vue` devient un conteneur léger qui compose ces éléments ; la logique
couleur n'est **jamais** dans un composant (elle est dans `utils/color.js`).

## 5. États & comportements

- **ColorInput** : focus (ring `--accent`) ; saisie hex **invalide** → bordure
  d'alerte, swatch et dégradé **inchangés** (pas de crash) ; valide → normal.
- **StepsSlider** : bornes 3–17 ; re-rendu live du poster ; réinitialise les
  overlays ouverts quand `colors` change (comportement existant conservé).
- **GradientBand** : hover = léger lift ; clic = ouvre l'overlay ; texte via
  contraste automatique.
- **ColorDetailOverlay** : ouvert/fermé animé ; Copier → `window.api.copyText`
  + toast ; fermeture par Échap et clic hors modal.
- **Échec/vide** : sur hex invalide, conservation du dernier dégradé valide
  (aucun écran vide possible).

## 6. Accessibilité & clavier

- Bandes = `role="button"` + `tabindex` ; navigation `←/→` ; `aria-label` = hex.
- Focus visible partout ; contrastes texte/couleur ≥ AA dans la mesure du possible.
- Raccourcis : `R` aléatoire · `←/→` naviguer · `Entrée` ouvrir détail ·
  `C` copier · `Échap` fermer.

## 7. Stratégie de migration (incrémentale)

1. Introduire un fichier de tokens CSS (`src/renderer` styles) + self-host des
   polices ; appliquer aux écrans actuels sans changer la structure.
2. Extraire les composants un par un (`ColorInput`, `StepsSlider`,
   `GradientBand`, `GradientPoster`, `ColorDetailOverlay`, `CopyToast`,
   `TitleBar`), `All.vue` restant fonctionnel entre chaque étape.
3. Basculer le layout sur la grille poster 32/68 une fois les composants en place.
4. Ajouter raccourcis clavier + ARIA.

Chaque étape : `npm run build` + `npm run test:unit` + `npm run lint` au vert.

## 8. Tests & critères d'acceptation

- **Unitaires** : `utils/color.js` (déjà 10 tests) inchangé/fonctionnel ; nouveaux
  cas si helper de style/contraste ajouté.
- **Composants** (si on ajoute @vue/test-utils + Vitest) : `ColorInput` invalide
  → n'émet pas de valeur cassée ; `GradientBand` → `aria-label` = hex attendu.
- **Acceptation visuelle** : la couleur domine la composition ; l'UI reste lisible
  sur tous les dégradés (contraste auto) ; aucune teinte en dur dans le code.
- **A11y** : navigation clavier complète + focus visible ; overlay fermable par
  Échap ; `prefers-reduced-motion` respecté.
- **Perf/bundle** : pas de régression notable (Hugeicons tree-shaké, polices
  locales subset).

## 9. Risques & points ouverts

- Polices display self-host = poids ; mitiger par subset (glyphes utilisés) et
  `font-display: swap`.
- Le `right: -94px` de l'actuelle `.option` (chrome) sera nettoyé au profit de la
  flexbox de la nouvelle `TitleBar`.
- Décision à confirmer à la relecture : mode de migration (incrémental retenu ici).
