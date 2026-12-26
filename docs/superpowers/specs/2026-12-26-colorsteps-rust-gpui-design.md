# ColorSteps — Conversion en Rust + GPUI

- **Date** : 2026-12-26
- **Statut** : approuvé
- **Point de départ** : `chore/migrate-electron-vite-vue3` (novembre 2026), pas `main` (ancienne V3).

## Intention

Remplacer l'application Electron + Vue par une application native Rust + GPUI,
et en profiter pour corriger ce qui gêne à l'usage et améliorer le rendu.
Lecture retenue de l'usage : produire des rampes de couleurs à coller dans du code web.

## Objectifs

- Toutes les fonctions actuelles restent disponibles : deux couleurs, 3 à 17
  étapes, interpolation OKLab/HSL/RVB, courbes, harmonies, édition et
  verrouillage d'étape, formats hex/rgb/hsl, copie au clic, exports CSS /
  variables / JSON / Tailwind / PNG, raccourcis clavier, aide, panneau repliable.
- L'application se compile pour **Windows, macOS et Linux**.
- Identité conservée : thème sombre, Archivo + Inter, réglages à gauche.

### Visuel

- Bandes en **lignes horizontales**, code en grand (GPUI ne pivote pas le texte).
- Texte noir ou blanc choisi au **meilleur contraste WCAG** ; ratio affiché.
  L'ancien seuil de luminosité donnait un contraste sous 4,5:1 sur ~30 % des couleurs.
- Transition douce quand les couleurs changent, désactivée si le système
  demande moins d'animations.
- Boutons directs à la place des listes déroulantes ; aperçu de la courbe.

### Fonctionnel

- Une étape verrouillée devient un **point de passage** : les voisines se
  recalculent, et le verrou survit au changement du nombre d'étapes.
- Annuler / rétablir ; inversion des deux couleurs ; reprise de la dernière session.
- OKLCH en interpolation et en format ; exports Tailwind v4, SCSS, SVG ; choix
  de l'emplacement du PNG.
- Pipette écran sur les trois systèmes.

## Hors portée

Bibliothèque de palettes, thème clair, traduction, mise à jour automatique,
signature des binaires.

## Contraintes

- `gpui` 0.3 et `gpui-component` 1.1 (crates.io). Licence MIT du projet inchangée.
- La logique couleur est pure et testée, séparée de l'interface.
- Seul Linux peut être exécuté pendant le développement ; Windows et macOS sont
  compilés et testés unitairement par GitHub Actions. La pipette y reste à
  essayer à la main.

## Approches

| Approche | Pour | Contre |
|---|---|---|
| **GPUI + `gpui-component`** (retenue) | champs, curseurs, sélecteurs de couleur et accessibilité déjà faits | dépendance plus lourde |
| GPUI seul | peu de dépendances | champ de saisie, curseur et sélecteur à écrire |

La pipette n'existe dans aucune des deux : macOS (`NSColorSampler`) et Linux
(portail XDG) en fournissent une ; sous Windows elle est écrite avec Win32.

## Dépôt

Rust remplace Electron sur la branche de travail. L'ancien code reste sur
`chore/migrate-electron-vite-vue3`. Les workflows CI, installateurs et release
sont réécrits pour Cargo.
