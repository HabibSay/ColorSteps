# Contribuer à ColorSteps

[English](CONTRIBUTING.md) · Français

ColorSteps est gratuit et libre, et on peut l'aider de bien des façons, avec ou sans
code. Écrivez en français ou en anglais, comme vous préférez : dans les tickets, les
propositions de changement et le code.

## Sans écrire de code

- **Quelque chose ne marche pas** :
  [signalez le problème](https://github.com/HabibSay/ColorSteps/issues/new?template=bug.yml).
- **Il manque quelque chose** :
  [proposez une idée](https://github.com/HabibSay/ColorSteps/issues/new?template=idea.yml).
  Commencez par ce que vous cherchez à faire ; la manière peut venir après.
- **Vous utilisez Photoshop, Illustrator, InDesign, Figma ou Sketch** : ouvrez-y un
  fichier exporté par ColorSteps et dites ce que ça donne, même si tout va bien. Les
  fichiers respectent les règles de chaque format, mais n'ont pas été essayés dans
  tous ces logiciels.
- **Un texte est mal tourné** : corrigez-le depuis votre navigateur, avec le bouton
  crayon de GitHub. Les textes de l'application sont dans
  [`src/ui/texts.rs`](src/ui/texts.rs), ceux du site dans
  [`site/texts.mjs`](site/texts.mjs).

Un problème de sécurité ne devrait pas être public avant d'être corrigé : écrivez à
l'adresse donnée à la [fin du README](README.fr.md#licence) plutôt que d'ouvrir un
ticket.

## Avant d'écrire du code

Une petite correction s'envoie directement. Pour un changement plus gros, ouvrez
d'abord un ticket et attendez une réponse, pour ne pas travailler sur quelque chose
qui ne serait pas accepté. [HabibSay](https://github.com/HabibSay) s'occupe du projet
et décide de ce qui y entre.

Quelques règles valent pour tous les changements :

- les mêmes fonctions sous Windows, macOS et Linux ;
- chaque texte en français et en anglais, avec des mots simples ;
- une interface calme, pour que les couleurs ressortent.

## Installer le projet

ColorSteps est écrit en [Rust](https://rustup.rs) avec
[GPUI](https://crates.io/crates/gpui). Il faut une version récente de Rust et,
selon le système :

- **Windows** : les outils de compilation C++ de Visual Studio ;
- **macOS** : les outils en ligne de commande, `xcode-select --install` ;
- **Debian et Ubuntu** :

  ```sh
  sudo apt install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libfontconfig-dev
  ```

[Copiez le dépôt sur votre compte](https://github.com/HabibSay/ColorSteps/fork)
(« fork »), clonez cette copie, puis :

```sh
cargo run                                  # lancer l'application
cargo test                                 # moteur et interface, sans écran
cargo clippy --all-targets -- -D warnings  # analyse
cargo fmt                                  # mise en forme
```

La première compilation prend plusieurs minutes, les suivantes quelques secondes.

## S'y retrouver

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

La plupart des commentaires du code sont en français. Les vôtres peuvent être en
anglais.

La démo du site reprend `color/`, `palette.rs` et `export.rs` tels quels : ils ne
peuvent donc pas s'appuyer sur le reste de l'application.

### Ajouter une langue

1. Dans `src/ui/texts.rs`, ajoutez la langue à `Language` et reconnaissez-la dans
   `from_locale`.
2. Copiez `ENGLISH` sous un nouveau nom et traduisez-le. Le compilateur signale ce
   qui manque.
3. Dans `Cargo.toml`, ajoutez-la à `languages`, pour l'installateur Windows.

Le site ne gère que l'anglais et le français pour l'instant : ouvrez un ticket avant
d'y ajouter une autre langue.

### Ajouter un export

- **Du code** : ajoutez-le à `Export` et à sa liste `ALL` dans `src/export.rs`, avec
  son nom et ce qu'il écrit. L'application le montre alors d'elle-même.
- **Un fichier pour un logiciel de dessin** : ajoutez-le à `File` et à sa liste `ALL`
  dans `src/files.rs`, et son nom dans le menu « Enregistrer sous » à
  `src/ui/texts.rs`. Mettez un lien vers la documentation du format dans votre
  proposition.

## Tester

Un changement de comportement vient avec un test, et un bug corrigé avec le test qui
l'aurait révélé. Les calculs et les exports sont testés à la fin de leur propre
fichier. L'interface est testée dans `tests/ui.rs`, qui ouvre l'application sans
écran et s'en sert comme une personne, en français :

```rust
#[gpui_kit::test]
fn a_click_copies_the_code(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let codes = bench.codes(cx);
    bench.click_band(4, cx);
    assert_eq!(clipboard(cx), codes[4]);
}
```

Si le changement se voit à l'écran, regardez-le aussi, y compris dans une petite
fenêtre.

## Envoyer votre changement

1. Créez une branche depuis `main`, avec un seul sujet par branche.
2. Lancez `cargo fmt`, `cargo clippy --all-targets -- -D warnings` et `cargo test`.
3. Si le changement se remarque à l'usage, ajoutez une ligne sous « Unreleased » dans
   le journal, [en anglais](CHANGELOG.md) et [en français](CHANGELOG.fr.md) :
   l'application affiche les deux. Laissez le numéro de version tel quel.
4. Ouvrez la proposition (« pull request »). Dites ce qui change et comment vous
   l'avez vérifié, avec une capture si cela se voit à l'écran.

GitHub vérifie alors le changement sous les trois systèmes. Pour une première
contribution, ces contrôles attendent que HabibSay les lance.

Votre contribution est publiée sous la [licence MIT](LICENSE) du projet.

## Respect

On discute des idées et du code, jamais de la personne. Les messages insultants ou
le harcèlement sont supprimés.

## Paquets

```sh
cargo install cargo-packager --locked
cargo packager --release    # résultat dans dist/
```

Sur GitHub, « CI » teste chaque changement sous les trois systèmes. « Package
installers » construit tous les paquets : à la main, ou quand un changement
touche à leur fabrication.

## Site

La démo du [site](https://colorsteps.pages.dev/) utilise le moteur de
l'application, compilé en WebAssembly : `site/engine` reprend les fichiers de
`src/` sans les copier. La page est en anglais et, sous `/fr/`, en français : les
textes sont dans `site/texts.mjs`. Avec [Node.js](https://nodejs.org), pour le
tester et l'écrire dans `site/dist` :

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --manifest-path site/engine/Cargo.toml
node --test site/site.test.mjs
curl -s https://api.github.com/repos/HabibSay/ColorSteps/releases/latest | node site/build.mjs
python3 -m http.server --directory site/dist
```

La démo donne un aperçu de l'application, pas l'application entière : cinq étapes au
plus, et quelques réglages et exports. Une nouvelle fonction de l'application n'y va
pas ; elle peut être présentée sous « Ce que l'application ajoute ».

Sur GitHub, « Site » vérifie chaque changement et met le site en ligne, chez
Cloudflare Pages, une fois fusionné dans `main`. L'ancienne adresse,
habibsay.github.io/ColorSteps, doit toujours renvoyer vers la nouvelle
(`site/moved.html`) : les applications installées y mènent.

Ce qui arrive avec une version pas encore sortie porte
`data-since="1.3.0"` dans `site/index.html` : cette ligne reste cachée tant que cette
version n'est pas la dernière, ni en brouillon ni en pré-version. La capture de
l'application vient aussi de la dernière version.

## Plugin Figma

[`plugins/figma`](plugins/figma) contient un plugin qui crée les couleurs dans le
fichier Figma ouvert, en variables, en styles ou en calques. Il utilise le même moteur
que le site, avec 15 étapes au plus. Avec Node.js, pour le tester et refaire sa fenêtre,
`ui.html`, après un changement dans `src` ou dans le moteur :

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --features full --target wasm32-unknown-unknown --manifest-path site/engine/Cargo.toml --target-dir plugins/figma/target
node --test plugins/figma/plugin.test.mjs
node plugins/figma/build.mjs
```

Ensuite, dans l'application de bureau de Figma : Plugins, Development, « Import plugin
from manifest… », puis choisir `plugins/figma/manifest.json`. Enregistrez
le nouveau `ui.html` avec vos changements : on installe le plugin directement depuis
ce dossier, et GitHub vérifie qu'il suit `src`.

Le plugin ne supprime jamais rien et ne modifie que ce qu'il a créé. Ses textes sont
dans `plugins/figma/src/texts.js`, en anglais et en français.

## Publier une version

Cette partie est pour la personne qui s'occupe du projet.

1. Changer `version` dans `Cargo.toml`, compléter le journal dans les deux langues et
   fusionner dans `main`.
2. Sur GitHub, onglet Actions, lancer « Release » : elle prépare un brouillon
   avec tous les paquets et la page du journal. La case du formulaire décide si
   c'est une pré-version.
3. Relire le brouillon et le publier, ce qui crée l'étiquette. Les copies
   installées proposent alors la mise à jour : elles cherchent leur fichier à la
   fin de son nom (`_x64-setup.exe`, `_aarch64.dmg`…), à ne pas changer.

Un brouillon peut attendre aussi longtemps qu'on veut, invisible du public, et
plusieurs versions peuvent attendre côte à côte. Lancer « Release » après la fusion
de chaque nouvelle version, avant de fusionner la suivante, et publier les
brouillons dans l'ordre.

Une version publiée en pré-version n'est proposée ni aux copies installées, ni sur le
site. Pour la proposer à tous, la modifier, décocher « Set as a pre-release » et cocher
« Set as the latest release ».

« Release » refuse de démarrer si un brouillon de la même version attend déjà. Sur
une version publiée, elle ajoute seulement les fichiers qui lui manquent. Si un
paquet macOS échoue parce que GitHub n'a pas trouvé de machine, ouvrir l'exécution
et choisir « Re-run failed jobs » : les autres paquets sont gardés.
