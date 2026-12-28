# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/) and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added
- What's new, in the app: it shows while an update downloads, or the first time a
  version installed by hand is opened. “About” lets you read it again.

## [1.4.0] - not published yet

### Added
- “Open in” sends the colors straight to Illustrator or Photoshop, on Windows and
  macOS: the app opens with the swatches in place, and there is nothing to import. In
  Illustrator, sending a named gradient again updates its colors in the document.

### Changed
- Adobe swatches carry the name of the gradient or the palette: “Ocean” gives the
  group “ColorSteps - Ocean”, in a file of the same name.

## [1.3.0] - 2026-12-26 (pre-release)

### Added
- “My colors” (`Ctrl+O`): save a gradient under a name (`Ctrl+S`), reopen it
  with its settings and locked steps, rename, duplicate or delete it. Every
  change in the list can be undone.
- Palettes: the `+` on a band (or `A`) gathers colors from several gradients in a
  bar below. Each color can be named, moved, copied, removed, or used in a new
  gradient. Palettes are saved in “My colors” and export in the same formats as
  gradients, with the names of their colors.
- A saved gradient's name is used in every export: “Ocean” gives `--ocean-1`,
  `bg-ocean-1` in Tailwind, and the same names in the Adobe, Figma and Sketch
  files. Several gradients can then live in the same project. Without a name,
  exports don't change.

### Changed
- The message after a copy is easy to notice: larger, light on the dark window,
  centered at the bottom, with the copied color and a check mark. It also appears
  over the export window.

## [1.2.0] - 2026-12-26

### Added
- Files for design apps, under “Save as” in the export window: Adobe swatches
  (`.ase`) for Photoshop, Illustrator and InDesign, Figma variables (`.json`) and
  a Sketch document (`.sketch`), next to the PNG image.

## [1.1.0] - 2026-12-26

### Added
- English. The app follows the computer's language: French if it is in French,
  English otherwise. The Windows installer does the same.
- Updates from within the app: when a newer version is out, a button in the title
  bar downloads it, checks it, installs it and reopens ColorSteps. Version 1.0.0
  doesn't have it, so this version is the last one to install by hand.
- A package for Macs with an Intel processor.
- An “About” window with the version, the author and how to reach them.

## [1.0.0] - 2026-12-26

The application is rewritten in Rust with GPUI. Electron, Vue and Node are gone.

### Added
- OKLCH, as an interpolation mode and as a code format.
- Undo and redo, colour swap, and the last session restored at startup.
- Exports for Tailwind 4, SCSS and SVG. The PNG export asks where to save.
- Saturation and hue picker for the two colours and for each step.
- Contrast ratio and WCAG level on every band.
- Screen picker on the whole screen, through the system on macOS and Linux and
  with a built-in magnifier on Windows.
- A new application icon.
- A heart in the title bar that opens the ways to support the project.

### Changed
- Bands are horizontal rows with large codes, and ease from one gradient to the
  next unless the system asks for reduced motion.
- Interpolation, easing and format are visible buttons instead of dropdowns, and
  each easing shows its curve.
- A locked step is a point the gradient passes through: its neighbours follow,
  and it keeps its place when the number of steps changes.
- Text on a band is black or white, whichever contrasts most. It was below 4.5:1
  on many colours before.

## [0.1.0] - 2026-10-01

### Added
- Color engine (`src/utils/color.js`): OKLab / HSL / RGB interpolation, easing
  curves (linear, ease-in, ease-out, ease-in-out), input parsing (hex, `rgb()`,
  `hsl()`, CSS names), and output formatting (hex / rgb / hsl).
- Harmony generation: complementary, analogous, triadic, monochrome — with
  clickable suggestions and one-click apply.
- In-app eyedropper (`EyeDropper` API) per color field.
- Shortcuts help overlay (toggle with `?`) and a responsive collapsible
  controls drawer.
- Keyboard navigation: `←/→` change band, `Enter`/`C` copy, `Esc` deselect.
- Per-band click-to-copy with a custom thin scrollbar on the controls panel.
- CI: PR checks (lint/test/build), `release.yml` (multi-OS packaging published
  to GitHub Releases on `v*` tags), `package.yml` (on-demand installer artifacts).

### Changed
- Migrated the build toolchain from Vue CLI 4 / webpack 4 to **electron-vite +
  Vue 3** (no more OpenSSL/webpack workarounds).
- Redesigned the UI to an editorial/bold "poster" layout; icons via Hugeicons.
- Electron security: `contextIsolation` + preload IPC bridge, renderer sandbox,
  production Content-Security-Policy, self-hosted fonts (no CDN).
- Minimum window size raised to 900×560 for the poster layout.

### Removed
- Dead vendored assets (jQuery, minified Vue, legacy `code.js`), unused
  dependencies, and legacy Vue CLI / webpack configuration.
