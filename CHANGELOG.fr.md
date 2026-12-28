# Journal des versions

La version française de [CHANGELOG.md](CHANGELOG.md), affichée dans l'application.
Les deux fichiers ont les mêmes versions et les mêmes rubriques.

## [Unreleased]

### Ajouts
- Les nouveautés dans l'application : elles s'affichent pendant le téléchargement
  d'une mise à jour, ou à la première ouverture d'une version installée à la main.
  « À propos » permet de les relire.

## [1.4.0] - pas encore publiée

### Ajouts
- « Ouvrir dans » envoie les couleurs directement à Illustrator ou Photoshop, sous
  Windows et macOS : le logiciel s'ouvre avec le nuancier en place, sans rien à
  importer. Dans Illustrator, renvoyer un dégradé nommé met à jour ses couleurs dans
  le document.

### Changements
- Le nuancier Adobe porte le nom du dégradé ou de la palette : « Océan » donne le
  groupe « ColorSteps - Océan », dans un fichier du même nom.

## [1.3.0] - 26 décembre 2026

### Ajouts
- « Mes couleurs » (`Ctrl+O`) : enregistrez un dégradé sous un nom (`Ctrl+S`),
  rouvrez-le avec ses réglages et ses étapes verrouillées, renommez-le, dupliquez-le
  ou supprimez-le. Tout changement dans la liste peut être annulé.
- Les palettes : le `+` d'une bande (ou `A`) réunit des couleurs de plusieurs dégradés
  dans une barre en bas. Chaque couleur peut être nommée, déplacée, copiée, retirée ou
  reprise dans un nouveau dégradé. Les palettes s'enregistrent dans « Mes couleurs »
  et s'exportent comme les dégradés, avec le nom de leurs couleurs.
- Le nom d'un dégradé enregistré sert dans tous les exports : « Océan » donne
  `--ocean-1`, `bg-ocean-1` dans Tailwind, et les mêmes noms dans les fichiers Adobe,
  Figma et Sketch. Plusieurs dégradés peuvent ainsi vivre dans le même projet. Sans
  nom, les exports ne changent pas.

### Changements
- Le message après une copie se remarque facilement : plus grand, clair sur la fenêtre
  sombre, centré en bas, avec la couleur copiée et une coche. Il apparaît aussi
  par-dessus la fenêtre d'export.

## [1.2.0] - 26 décembre 2026

### Ajouts
- Des fichiers pour les logiciels de dessin, sous « Enregistrer sous » dans la fenêtre
  d'export : un nuancier Adobe (`.ase`) pour Photoshop, Illustrator et InDesign, des
  variables Figma (`.json`) et un document Sketch (`.sketch`), à côté de l'image PNG.

## [1.1.0] - 26 décembre 2026

### Ajouts
- L'anglais. L'application suit la langue de l'ordinateur : le français s'il est en
  français, l'anglais sinon. L'installateur Windows fait de même.
- La mise à jour depuis l'application : quand une version plus récente est sortie, un
  bouton dans la barre de titre la télécharge, la vérifie, l'installe et rouvre
  ColorSteps. La version 1.0.0 ne l'a pas : la 1.1.0 est la dernière à installer à la
  main.
- Un paquet pour les Mac à processeur Intel.
- Une fenêtre « À propos » avec la version, l'auteur et de quoi le joindre.

## [1.0.0] - 26 décembre 2026

L'application est réécrite en Rust avec GPUI. Electron, Vue et Node ont disparu.

### Ajouts
- OKLCH, comme mode de mélange et comme format de code.
- Annuler et rétablir, échanger les couleurs, et retrouver la dernière session à
  l'ouverture.
- Des exports pour Tailwind 4, SCSS et SVG. L'export PNG demande où enregistrer.
- Un sélecteur de saturation et de teinte pour les deux couleurs et chaque étape.
- Le contraste et le niveau WCAG sur chaque bande.
- Une pipette pour tout l'écran, par le système sous macOS et Linux, et avec une loupe
  intégrée sous Windows.
- Une nouvelle icône.
- Un cœur dans la barre de titre, qui montre comment soutenir le projet.

### Changements
- Les bandes sont horizontales, avec de grands codes, et passent en douceur d'un
  dégradé au suivant, sauf si le système demande moins d'animations.
- Le mélange, la progression et le format sont des boutons visibles plutôt que des
  listes, et chaque progression montre sa courbe.
- Une étape verrouillée est un point par lequel passe le dégradé : ses voisines
  suivent, et elle garde sa place quand le nombre d'étapes change.
- Le texte d'une bande est noir ou blanc, selon ce qui se lit le mieux. Il était
  souvent sous 4,5:1 auparavant.
