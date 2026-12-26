# ColorSteps

Application de bureau qui génère un dégradé par étapes entre deux couleurs.
Native, écrite en Rust avec [GPUI](https://crates.io/crates/gpui), pour Windows,
macOS et Linux.

- **3 à 17 étapes**, affichées en grandes bandes avec leur code et leur
  contraste. Un clic copie le code.
- **Interpolation** OKLab, OKLCH, HSL ou RVB, avec quatre courbes de progression.
- **Étapes verrouillées** : le dégradé passe par la couleur fixée et recalcule
  ses voisines. Un verrou garde sa place quand le nombre d'étapes change.
- **Couleurs** par nuancier, saisie CSS (`#0EBEFF`, `rgb()`, `hsl()`,
  `oklch()`, noms), hasard, harmonies ou pipette sur tout l'écran.
- **Export** en CSS, variables CSS, Tailwind 3 et 4, SCSS, JSON, SVG et PNG.
- Annuler et rétablir, et la dernière session revient à l'ouverture.

## Raccourcis

| Touche | Action |
| --- | --- |
| `↑` `↓` | Changer de bande |
| `Entrée` ou `C` | Copier le code |
| `L` | Verrouiller l'étape |
| `X` | Inverser les couleurs |
| `Ctrl+Z`, `Ctrl+Maj+Z` | Annuler, rétablir (`⌘` sous macOS) |
| `Échap` | Désélectionner ou fermer |
| `?` ou `F1` | Aide |

## Développement

Il faut une version récente de [Rust](https://rustup.rs). Sous Debian et Ubuntu,
il faut aussi :

```
sudo apt install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libfontconfig-dev
```

```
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
  export.rs   formats d'export
  session.rs  dernière session
  picker/     pipette : une implémentation par système
  ui/         interface GPUI
tests/ui.rs   l'interface pilotée au clavier et à la souris
```

La session est enregistrée dans `ColorSteps/session.json`, sous le dossier de
configuration de l'utilisateur (`%APPDATA%`, `~/Library/Application Support` ou
`~/.config`). L'application n'accède jamais au réseau.

Sous Linux, la pipette et l'enregistrement du PNG passent par les portails
XDG (`xdg-desktop-portal`), présents sur les bureaux courants.

## Paquets et publication

```
cargo install cargo-packager --locked
cargo packager --release    # résultat dans dist/
```

Le workflow « Package installers », lancé à la main, dépose les installateurs en
artefacts : `.exe` (installateur et portable), `.dmg` (puces Apple seulement),
`.deb` et `.AppImage`. Il consomme beaucoup de minutes GitHub Actions, surtout
pour Windows et macOS. « CI » teste sous Linux à chaque pull request, et sous
les trois systèmes quand on la lance à la main.
Pour publier, changer `version` dans `Cargo.toml`, puis pousser l'étiquette :

```
git tag v1.0.0 && git push origin v1.0.0
```

L'étiquette crée un brouillon de version GitHub avec les installateurs, à relire
puis publier. Les paquets ne sont pas signés : Windows et macOS affichent un
avertissement au premier lancement.

## Licence

[MIT](LICENSE). Les polices Inter et Archivo sont sous
[licence OFL](assets/fonts), les icônes [Lucide](https://lucide.dev) sous
licence ISC.
