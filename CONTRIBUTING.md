# Contributing to ColorSteps

English · [Français](CONTRIBUTING.fr.md)

ColorSteps is free and open source, and there are many ways to help, with or
without code. Write in English or in French, as you prefer: in issues, in pull
requests and in the code.

## Without writing code

- **Something doesn't work**:
  [report the problem](https://github.com/HabibSay/ColorSteps/issues/new?template=bug.yml).
- **Something is missing**:
  [suggest an idea](https://github.com/HabibSay/ColorSteps/issues/new?template=idea.yml).
  Start with what you are trying to do; the way to do it can come later.
- **You use Photoshop, Illustrator, InDesign, Figma or Sketch**: open a file
  exported by ColorSteps there, and say how it went, even if all is well. The files
  follow the rules of each format, but haven't been tried in all these apps.
- **A text reads badly**: fix it from your browser, with the pencil button on
  GitHub. The texts of the app are in [`src/ui/texts.rs`](src/ui/texts.rs), those of
  the website in [`site/texts.mjs`](site/texts.mjs).

A security problem shouldn't be public before it is fixed: write to the address at
the [end of the README](README.md#license) rather than opening an issue.

## Before writing code

For a small fix, send it directly. For anything bigger, open an issue first and wait
for an answer, so that you don't work on something that won't be merged.
[HabibSay](https://github.com/HabibSay) maintains the project and decides what goes
in.

A few things hold for every change:

- the same features on Windows, macOS and Linux;
- every text in English and in French, in plain words;
- a calm interface, so that the colors are what stands out.

## Set up the project

ColorSteps is written in [Rust](https://rustup.rs) with
[GPUI](https://crates.io/crates/gpui). You need a recent version of Rust and,
depending on the system:

- **Windows**: the Visual Studio C++ build tools;
- **macOS**: the command line tools, `xcode-select --install`;
- **Debian and Ubuntu**:

  ```sh
  sudo apt install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libxcb1-dev libfontconfig-dev
  ```

[Fork the repository](https://github.com/HabibSay/ColorSteps/fork), clone your copy,
then:

```sh
cargo run                                  # start the app
cargo test                                 # engine and interface, no screen needed
cargo clippy --all-targets -- -D warnings  # lints
cargo fmt                                  # formatting
```

The first build takes several minutes, the next ones a few seconds.

## Find your way

```
src/
  color/      colors, interpolation, harmonies
  palette.rs  steps and locks
  history.rs  undo and redo
  swatches.rs a palette of chosen colors
  library.rs  saved gradients and palettes
  export.rs   code exports and the image
  files.rs    files for design apps
  session.rs  last session
  picker/     eyedropper: one implementation per system
  update/     updates from the published versions
  ui/         GPUI interface, with its texts in texts.rs
tests/        the interface driven by keyboard and mouse, and the updates
site/         the website and its demo
```

Most comments in the code are in French. Yours can be in English.

The website demo uses `color/`, `palette.rs` and `export.rs` as they are, so these
can't rely on the rest of the app.

### Add a language

1. In `src/ui/texts.rs`, add the language to `Language` and recognize it in
   `from_locale`.
2. Copy `ENGLISH` under a new name and translate it. The compiler points out what
   is missing.
3. In `Cargo.toml`, add it to `languages`, for the Windows installer.

The website only handles English and French for now: open an issue before adding
another language there.

### Add an export

- **Code**: add it to `Export` and its `ALL` list in `src/export.rs`, with its name
  and what it writes. The app then shows it by itself.
- **File for a design app**: add it to `File` and its `ALL` list in `src/files.rs`,
  and its name in the “Save as” menu to `src/ui/texts.rs`. Put a link to the
  documentation of the format in your pull request.

## Test

A change in behavior comes with a test, and a fixed bug with the test that would have
caught it. Calculations and exports are tested at the end of their own file. The
interface is tested in `tests/ui.rs`, which opens the app without a screen and uses
it as a person would, in French:

```rust
#[gpui_kit::test]
fn a_click_copies_the_code(cx: &mut TestAppContext) {
    let bench = Bench::new(cx);
    let codes = bench.codes(cx);
    bench.click_band(4, cx);
    assert_eq!(clipboard(cx), codes[4]);
}
```

If it shows on screen, look at it too, in a small window as well.

## Send your change

1. Create a branch from `main`, with one subject per branch.
2. Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings` and `cargo test`.
3. If people will notice the change, add a line under “Unreleased” in the
   [changelog](CHANGELOG.md), in English, and in [its French version](CHANGELOG.fr.md).
   The app shows both. Leave the version number as it is.
4. Open the pull request. Say what changes and how you checked it, with a screenshot
   if it shows on screen.

GitHub then checks the change on the three systems. For a first contribution, these
checks wait until HabibSay starts them.

Your contribution is published under the project's [MIT license](LICENSE).

## Respect

Discuss ideas and code, never the person. Insulting or harassing messages are
removed.

## Packages

```sh
cargo install cargo-packager --locked
cargo packager --release    # result in dist/
```

On GitHub, “CI” tests every change on the three systems. “Package installers”
builds all the packages: by hand, or when a change touches how they are made.

## Website

The [website](https://colorsteps.pages.dev/) demo runs the app's own
engine, compiled to WebAssembly: `site/engine` uses the files in `src/` without
copying them. The page is in English and, under `/fr/`, in French: its texts are
in `site/texts.mjs`. With [Node.js](https://nodejs.org), to test it and write it to
`site/dist`:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown --manifest-path site/engine/Cargo.toml
node --test site/site.test.mjs
curl -s https://api.github.com/repos/HabibSay/ColorSteps/releases/latest | node site/build.mjs
python3 -m http.server --directory site/dist
```

The demo gives a taste of the app, not all of it: five steps at most, and a few
settings and exports. A new feature of the app doesn't go there; it can be presented
under “What the app adds”.

On GitHub, “Site” checks each change and puts the site online, on Cloudflare Pages,
once it is merged into `main`. The former address, habibsay.github.io/ColorSteps, must
keep sending to the new one (`site/moved.html`): installed copies link to it.

What comes with a version not out yet carries `data-since="1.3.0"` in
`site/index.html`: that line stays hidden until this version is the latest one, not a
draft or a pre-release. The capture of the app also comes from the latest version.

## Figma plugin

[`plugins/figma`](plugins/figma) holds a plugin that creates the colors in the open Figma
file, as variables, styles or layers. It uses the same engine as the website, with up to
15 steps. With Node.js, to test it and rebuild its window, `ui.html`, after a change in
`src` or in the engine:

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --features full --target wasm32-unknown-unknown --manifest-path site/engine/Cargo.toml --target-dir plugins/figma/target
node --test plugins/figma/plugin.test.mjs
node plugins/figma/build.mjs
```

Then, in the Figma desktop app: Plugins, Development, “Import plugin from manifest…”,
and choose `plugins/figma/manifest.json`. Commit the new `ui.html`: people install the
plugin straight from this folder, and GitHub checks that it follows `src`.

The plugin never deletes anything and only changes what it created. Its texts are in
`plugins/figma/src/texts.js`, in English and French.

## Publish a version

This part is for the maintainer.

1. Change `version` in `Cargo.toml`, complete the [changelog](CHANGELOG.md) in both languages and
   merge into `main`.
2. On GitHub, in the Actions tab, run “Release”: it prepares a draft with all the
   packages and the changelog entry. The box in the form decides if it is a
   pre-release.
3. Review the draft and publish it, which creates the tag. Installed copies then
   offer the update: they find their file by the end of its name
   (`_x64-setup.exe`, `_aarch64.dmg`…), so keep those.

A draft can wait as long as needed, invisible to users, and several versions can
wait side by side. Run “Release” after each new version is merged, before merging
the next one, and publish the drafts in order.

A version published as a pre-release isn't offered to installed copies nor on the
website. To offer it to everyone, edit it, untick “Set as a pre-release” and tick “Set
as the latest release”.

“Release” refuses to run if a draft of the same version is waiting. On a published
version, it only adds the files it lacks. If a macOS package fails because GitHub
found no machine for it, open the run and choose “Re-run failed jobs”: the other
packages are kept.
