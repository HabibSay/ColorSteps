<p align="center">
  <img src="assets/icon.svg" width="112" alt="">
</p>

<h1 align="center">ColorSteps</h1>

<p align="center">
  Un dégradé par étapes entre deux couleurs, prêt à coller dans le code.<br>
  Application de bureau gratuite et libre pour Windows, macOS et Linux.
</p>

<p align="center"><a href="README.md">English</a> · Français</p>

<p align="center">
  <a href="https://habibsay.github.io/ColorSteps/fr/">Essayer en ligne</a> ·
  <a href="#installer">Installer</a> ·
  <a href="#utiliser">Utiliser</a> ·
  <a href="#développer">Développer</a> ·
  <a href="#soutenir-le-projet">Soutenir le projet</a>
</p>

![Un dégradé de dix étapes du bleu au rose, chaque bande avec son code et son contraste](docs/captures/fr/gradient.png)

- **De 3 à 17 étapes**, en grandes bandes avec leur code et leur contraste
  (niveau WCAG). Un clic copie le code.
- **Mélange au choix** : OKLab, OKLCH, HSL ou RVB, avec quatre courbes de
  progression.
- **Étapes verrouillées** : le dégradé passe par la couleur fixée, et ses
  voisines suivent.
- **Couleurs de toutes parts** : nuancier, pipette sur tout l'écran, hasard,
  harmonies, ou saisie CSS (`#0EBEFF`, `rgb()`, `hsl()`, `oklch()`, noms).
- **Des palettes** : réunissez des couleurs de plusieurs dégradés, nommez-les,
  réutilisez-les dans un nouveau dégradé.
- **Tout par son nom** : enregistrez vos dégradés et vos palettes, retrouvez-les
  avec un aperçu, rouvrez-les tels quels.
- **Sept exports de code**, et des fichiers pour Photoshop, Illustrator, Figma
  et Sketch.
- **Rien ne se perd** : annuler, rétablir, et la dernière session à l'ouverture.
- **Toujours à jour** : une nouvelle version s'installe depuis l'application.

L'application est en français et en anglais, selon la langue de l'ordinateur.
Elle fonctionne sans compte et hors ligne.

## Installer

Les paquets sont sur la page
[Releases](https://github.com/HabibSay/ColorSteps/releases). Ce README suit le
code, qui peut avoir de l'avance : le [journal](CHANGELOG.md) dit ce qu'apporte
chaque version.

| Système | Fichier |
| --- | --- |
| Windows | `…-setup.exe`, ou `ColorSteps-portable.exe` sans installation |
| macOS, puce Apple (M1 et plus récentes) | `…_aarch64.dmg` |
| macOS, processeur Intel | `…_x64.dmg` |
| Ubuntu 22.04, Debian 12 et plus récents | `….deb`, avec `sudo apt install ./colorsteps_*.deb` |
| Autres Linux | `….AppImage`, à rendre exécutable avec `chmod +x` |

Les paquets ne sont pas signés, ce qui déclenche un avertissement au premier
lancement :

- **Windows** : « Informations complémentaires », puis « Exécuter quand même ».
- **macOS** : Réglages Système, « Confidentialité et sécurité », puis « Ouvrir
  quand même ». Si macOS dit que l'application est endommagée, lancer
  `xattr -cr /Applications/ColorSteps.app` dans le Terminal.

### Mettre à jour

À l'ouverture, ColorSteps regarde si une version plus récente est sortie. Si
c'est le cas, un bouton apparaît dans la barre de titre : un clic la télécharge,
un second l'installe et rouvre l'application. Rien n'est installé sans ces deux
clics, et le dégradé en cours est gardé.

- L'application contacte seulement GitHub, qui voit alors l'adresse IP de
  l'ordinateur, comme pour toute page web. Elle n'envoie rien d'autre.
- Elle vérifie que le fichier reçu est bien celui publié, avec son empreinte
  SHA-256.
- Le paquet `.deb` demande le mot de passe d'administration.
- La version 1.0.0 n'a pas ce bouton : il faut installer la suivante à la main.

## Utiliser

Choisir les deux couleurs et le nombre d'étapes à gauche, puis cliquer sur une
bande pour copier son code.

### Imposer une couleur au milieu

Le crayon d'une bande change sa couleur, le cadenas la fixe. Le dégradé passe
alors par elle. Le verrou garde sa place quand le nombre d'étapes change.

![Le même dégradé, verrouillé sur un jaune à la cinquième étape](docs/captures/fr/lock.png)

### Garder ses dégradés

`Ctrl+S` enregistre le dégradé ; la première fois, il demande un nom. « Mes
couleurs », en haut ou avec `Ctrl+O`, les montre tous : un clic rouvre un dégradé
avec ses réglages et ses étapes verrouillées. On peut aussi l'y renommer, le
dupliquer ou le supprimer, et annuler.

![La liste des dégradés enregistrés, chacun avec son aperçu et son nom](docs/captures/fr/library.png)

### Composer une palette

Le `+` d'une bande ajoute sa couleur à la palette, sous le dégradé. Elle reste là
quand le dégradé change ou qu'un autre s'ouvre : ses couleurs peuvent venir de
plusieurs dégradés.

Un clic sur une couleur de la palette permet de la nommer (« fond », « bouton »…),
de copier son code, de la déplacer, de la retirer, ou de la prendre comme première
ou deuxième couleur du dégradé. La palette a ses propres boutons pour enregistrer
et exporter, et son onglet dans « Mes couleurs ».

![Une palette de cinq couleurs sous le dégradé, avec les réglages de l'une d'elles](docs/captures/fr/palette.png)

### Exporter

CSS, variables CSS, Tailwind 4, Tailwind 3, SCSS, JSON et SVG, prêts à copier.
Par exemple, cinq étapes pour Tailwind 4 :

```css
@theme {
  --color-gradient-1: #0EBEFF;
  --color-gradient-2: #8AA9EC;
  --color-gradient-3: #BC91D9;
  --color-gradient-4: #E172C6;
  --color-gradient-5: #FF42B3;
}
```

Si le dégradé a un nom, les exports s'en servent : « Océan » donne
`--color-ocean-1`, `--color-ocean-2`… et de même dans les fichiers ci-dessous.
Plusieurs dégradés tiennent alors dans le même projet.

Une palette s'exporte dans les mêmes formats, sauf le dégradé CSS, avec le nom de
ses couleurs : « bouton » dans la palette « Mon site » donne `--mon-site-bouton`.
Une couleur sans nom garde son numéro.

![La fenêtre d'export et ses formats](docs/captures/fr/export.png)

« Enregistrer sous » écrit un fichier pour votre logiciel de dessin, sans plugin à
installer :

| Fichier | Comment s'en servir |
| --- | --- |
| Nuancier Adobe (`.ase`) | Chargez-le depuis le menu du panneau Nuancier dans Photoshop, Illustrator ou InDesign. |
| Variables Figma (`.json`) | Créez une collection dans la vue des variables et déposez-y le fichier. Pour changer le dégradé plus tard : clic droit sur le mode, puis « Import mode ». Figma ne propose pas cet import dans son offre gratuite : prenez-y le document Sketch. |
| Document Sketch (`.sketch`) | Ouvrez-le dans Sketch, ou importez-le dans Figma. Les bandes sont sur la page et, dans Sketch, les couleurs sont des variables. |
| Image (`.png`) | Les bandes en 1200 × 630. |

### Raccourcis

| Touche | Action |
| --- | --- |
| `↑` `↓` | Changer de bande |
| `Entrée` ou `C` | Copier le code |
| `A` | Ajouter à la palette, ou retirer |
| `L` | Verrouiller l'étape |
| `X` | Inverser les couleurs |
| `Ctrl+S` | Enregistrer le dégradé |
| `Ctrl+O` | Mes couleurs |
| `Ctrl+Z`, `Ctrl+Maj+Z` | Annuler, rétablir |
| `Échap` | Désélectionner ou fermer |
| `?` ou `F1` | Aide |

Sous macOS, `⌘` remplace `Ctrl`.

### Bon à savoir

- Les dégradés sont enregistrés dans `gradients.json`, les palettes dans
  `palettes.json` et la session dans `session.json`, dans le dossier `ColorSteps`
  du dossier de configuration de l'utilisateur : `%APPDATA%`,
  `~/Library/Application Support` ou `~/.config`. Pour emporter ses couleurs sur un
  autre ordinateur, copier les deux premiers fichiers.
- Sous Linux, la pipette et la fenêtre d'enregistrement passent par les portails XDG
  (`xdg-desktop-portal`), présents sur les bureaux courants.

## Soutenir le projet

ColorSteps est gratuit, libre et sans publicité. S'il vous rend service, vous
pouvez :

- [faire un don](https://github.com/sponsors/HabibSay), une fois ou chaque
  mois ;
- mettre une étoile au dépôt, pour aider d'autres personnes à le trouver ;
- [signaler un problème ou proposer une idée](https://github.com/HabibSay/ColorSteps/issues).

## Développer

ColorSteps est écrit en [Rust](https://rustup.rs) avec
[GPUI](https://crates.io/crates/gpui). Il faut une version récente de Rust et,
selon le système :

- **Windows** : les outils de compilation C++ de Visual Studio ;
- **macOS** : les outils en ligne de commande, `xcode-select --install` ;
- **Debian et Ubuntu** :

  ```sh
  sudo apt install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libfontconfig-dev
  ```

```sh
cargo run                                  # lancer l'application
cargo test                                 # moteur et interface, sans écran
cargo clippy --all-targets -- -D warnings  # analyse
cargo fmt                                  # mise en forme
```

```
src/
  color/      couleurs, interpolation, harmonies
  palette.rs  étapes et verrous
  history.rs  annuler et rétablir
  swatches.rs palette de couleurs choisies
  library.rs  dégradés et palettes enregistrés
  export.rs   exports de code et image
  files.rs    fichiers pour les logiciels de dessin
  session.rs  dernière session
  picker/     pipette : une implémentation par système
  update/     mise à jour depuis les versions publiées
  ui/         interface GPUI, ses textes dans texts.rs
tests/        l'interface pilotée au clavier et à la souris, la mise à jour
site/         le site et sa démo
```

Pour traduire l'application, ajouter une langue dans `src/ui/texts.rs` : le
compilateur signale chaque texte manquant.

### Paquets

```sh
cargo install cargo-packager --locked
cargo packager --release    # résultat dans dist/
```

Sur GitHub, « CI » teste chaque changement sous les trois systèmes. « Package
installers » construit tous les paquets : à la main, ou quand un changement
touche à leur fabrication.

### Site

La démo du [site](https://habibsay.github.io/ColorSteps/) utilise le moteur de
l'application, compilé en WebAssembly : `site/engine` reprend les fichiers de
`src/` sans les copier. La page est en anglais et, sous `/fr/`, en français : les
textes sont dans `site/texts.mjs`. Pour l'écrire dans `site/dist` :

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --manifest-path site/engine/Cargo.toml
curl -s https://api.github.com/repos/HabibSay/ColorSteps/releases/latest | node site/build.mjs
python3 -m http.server --directory site/dist
```

Le site en ligne est celui de la dernière version publiée : il n'annonce donc
jamais ce qui n'est pas encore sorti. Sur GitHub, « Site » le met en ligne à la
publication d'une version. Pour montrer un changement plus tôt, lancer « Site »
dans l'onglet Actions et taper `main`.

### Publier une version

1. Changer `version` dans `Cargo.toml`, compléter le [journal](CHANGELOG.md) et
   fusionner dans `main`.
2. Sur GitHub, onglet Actions, lancer « Release » : elle prépare un brouillon
   avec tous les paquets et la page du journal.
3. Relire le brouillon et le publier, ce qui crée l'étiquette. Les copies
   installées proposent alors la mise à jour : elles cherchent leur fichier à la
   fin de son nom (`_x64-setup.exe`, `_aarch64.dmg`…), à ne pas changer.

Un brouillon peut attendre aussi longtemps qu'on veut, invisible du public, et
plusieurs versions peuvent attendre côte à côte. Lancer « Release » après chaque
fusion, avant de fusionner la version suivante, et publier les brouillons dans
l'ordre.

« Release » refuse de démarrer si un brouillon de la même version attend déjà. Sur
une version publiée, elle ajoute seulement les fichiers qui lui manquent.

## Licence

[MIT](LICENSE), © 2024–2026 [HabibSay](https://github.com/HabibSay)
([LinkedIn](https://linkedin.com/in/habib-sayegh), <habibsayegh7@gmail.com>). Les polices Inter et Archivo sont sous
[licence OFL](assets/fonts), les icônes [Lucide](https://lucide.dev) sous
licence ISC.
