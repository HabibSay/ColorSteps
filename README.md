<p align="center">
  <img src="assets/icon.svg" width="112" alt="">
</p>

<h1 align="center">ColorSteps</h1>

<p align="center">
  A gradient in steps between two colors, ready to paste into your code.<br>
  Free and open-source desktop app for Windows, macOS and Linux.
</p>

<p align="center">English · <a href="README.fr.md">Français</a></p>

<p align="center">
  <a href="https://colorsteps.pages.dev/">Try it online</a> ·
  <a href="#install">Install</a> ·
  <a href="#use">Use</a> ·
  <a href="#contribute">Contribute</a> ·
  <a href="#support-the-project">Support the project</a>
</p>

![A ten-step gradient from blue to pink, each band with its code and contrast](docs/captures/en/gradient.png)

- **3 to 17 steps**, in large bands with their code and contrast (WCAG level).
  One click copies the code.
- **Four ways to mix**: OKLab, OKLCH, HSL or RGB, each with four easing curves.
- **Locked steps**: the gradient goes through the color you set, and its
  neighbors follow.
- **Colors from anywhere**: color picker, eyedropper for the whole screen,
  random, harmonies, or CSS input (`#0EBEFF`, `rgb()`, `hsl()`, `oklch()`,
  names).
- **Palettes**: gather colors from several gradients, name each one, reuse them
  in a new gradient.
- **Everything by name**: save your gradients and palettes, find them again with a
  preview, reopen them as they were.
- **Seven code exports**, and files for Photoshop, Illustrator, Figma and Sketch.
- **Nothing gets lost**: undo, redo, and your last session when you come back.
- **Always up to date**: new versions install from within the app.

The app speaks English and French, following your computer's language. It needs
no account and works offline.

## Install

Packages are on the
[Releases](https://github.com/HabibSay/ColorSteps/releases) page. This README
follows the code, which can be ahead of them: the [changelog](CHANGELOG.md) says
what each version brings.

| System | File |
| --- | --- |
| Windows | `…-setup.exe`, or `ColorSteps-portable.exe` to run without installing |
| macOS, Apple chip (M1 and later) | `…_aarch64.dmg` |
| macOS, Intel processor | `…_x64.dmg` |
| Ubuntu 22.04, Debian 12 and later | `….deb`, with `sudo apt install ./colorsteps_*.deb` |
| Other Linux distributions | `….AppImage`, made executable with `chmod +x` |

The packages aren't signed, so the first launch shows a warning:

- **Windows**: “More info”, then “Run anyway”.
- **macOS**: System Settings, “Privacy & Security”, then “Open Anyway”. If macOS
  says the app is damaged, run `xattr -cr /Applications/ColorSteps.app` in
  Terminal.

### Update

When it opens, ColorSteps checks whether a newer version is out. If there is
one, a button appears in the title bar: one click downloads it, a second one
installs it and reopens the app. Nothing is installed without those two clicks,
and your gradient is kept.

- The app only contacts GitHub, which sees your computer's IP address as any
  website would. It sends nothing else.
- It checks that the file it received is the published one, using its SHA-256
  digest.
- The `.deb` package asks for the administrator password.
- Version 1.0.0 doesn't have this button: install the next one by hand.

## Use

Pick the two colors and the number of steps on the left, then click a band to
copy its code.

### Set a color in the middle

A band's pencil changes its color, and its padlock keeps it. The gradient then
goes through that color. The lock keeps its place when the number of steps
changes.

![The same gradient, locked on a yellow at the fifth step](docs/captures/en/lock.png)

### Keep your gradients

`Ctrl+S` saves the gradient; the first time, it asks for a name. “My colors”, at
the top or with `Ctrl+O`, lists them all: one click reopens a gradient with its
settings and locked steps. You can also rename, duplicate or delete it there, and
undo.

![The list of saved gradients, each with its preview and its name](docs/captures/en/library.png)

### Build a palette

A band's `+` adds its color to your palette, below the gradient. The palette stays
there when you change the gradient or open another one, so its colors can come from
several gradients.

Click a color in the palette to name it (“background”, “button”…), copy its code,
move it, remove it, or use it as the first or second color of the gradient. The
palette has its own save and export buttons, and its own tab in “My colors”.

![A palette of five colors under the gradient, with the settings of one of them](docs/captures/en/palette.png)

### Export

CSS, CSS variables, Tailwind 4, Tailwind 3, SCSS, JSON and SVG, ready to copy.
For example, five steps for Tailwind 4:

```css
@theme {
  --color-gradient-1: #0EBEFF;
  --color-gradient-2: #8AA9EC;
  --color-gradient-3: #BC91D9;
  --color-gradient-4: #E172C6;
  --color-gradient-5: #FF42B3;
}
```

If the gradient has a name, the exports use it: “Ocean” gives `--color-ocean-1`,
`--color-ocean-2`… and the same goes for the files below. Several gradients can
then live in the same project.

A palette exports in the same formats, except the CSS gradient, and with the names
of its colors: “button” in the palette “My website” gives `--my-website-button`. A
color without a name keeps its number.

![The export window and its formats](docs/captures/en/export.png)

If Illustrator or Photoshop is on your computer, “Open in” sends it the colors: the
app opens with the swatches in place, and there is nothing to import. In Illustrator
they join the open document as global colors. Send a named gradient again after
changing it, and its colors are updated along with the artwork that uses them. macOS
asks for your permission the first time.

“Save as” writes a file for your design app, with no plugin to install:

| File | How to use it |
| --- | --- |
| Adobe swatches (`.ase`) | Load it from the menu of the Swatches panel in Photoshop, Illustrator or InDesign. |
| Figma variables (`.json`) | Create a collection in the Variables view and drop the file on it. To change the gradient later, right-click the mode, then “Import mode”. Figma doesn't offer this import on its free plan: use the Sketch document there. |
| Sketch document (`.sketch`) | Open it in Sketch, or import it into Figma. The bands are on the page, and in Sketch the colors are Color Variables. |
| Image (`.png`) | The bands at 1200 × 630. |

### Shortcuts

| Key | Action |
| --- | --- |
| `↑` `↓` | Change band |
| `Enter` or `C` | Copy the code |
| `A` | Add to the palette, or remove |
| `L` | Lock the step |
| `X` | Swap colors |
| `Ctrl+S` | Save the gradient |
| `Ctrl+O` | My colors |
| `Ctrl+Z`, `Ctrl+Shift+Z` | Undo, redo |
| `Esc` | Deselect or close |
| `?` or `F1` | Help |

On macOS, use `⌘` instead of `Ctrl`.

### Good to know

- Your gradients are saved in `gradients.json`, your palettes in `palettes.json` and
  the session in `session.json`, in the `ColorSteps` folder of the user's
  configuration folder: `%APPDATA%`, `~/Library/Application Support` or
  `~/.config`. To take your colors to another computer, copy the first two files.
- On Linux, the eyedropper and the save window go through XDG portals
  (`xdg-desktop-portal`), which common desktops provide.

<!-- L'application 1.0.0 ouvre cette ancre. -->
<a name="soutenir-le-projet"></a>

## Support the project

ColorSteps is free, open source and has no ads. If it is useful to you, you can:

- [donate](https://github.com/sponsors/HabibSay), once or every month;
- star the repository, which helps other people find it;
- [report a problem or suggest an idea](https://github.com/HabibSay/ColorSteps/issues).

## Contribute

Reporting a problem, trying an exported file in your design app, translating,
writing code: it all helps, in English or in French. The
[contributing guide](CONTRIBUTING.md) says how, from setting up the project to
sending your change.

## License

[MIT](LICENSE), © 2024–2026 [HabibSay](https://github.com/HabibSay)
([LinkedIn](https://linkedin.com/in/habib-sayegh), <habibsayegh7@gmail.com>). The Inter and Archivo fonts are under the
[OFL license](assets/fonts), the [Lucide](https://lucide.dev) icons under the ISC
license.
