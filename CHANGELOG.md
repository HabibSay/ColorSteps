# Changelog

All notable changes to this project are documented here.
The format follows [Keep a Changelog](https://keepachangelog.com/) and this
project adheres to [Semantic Versioning](https://semver.org/).

## [Unreleased]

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
