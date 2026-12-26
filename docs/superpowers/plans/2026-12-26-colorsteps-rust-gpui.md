# ColorSteps Rust + GPUI Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the Electron + Vue app with a native Rust + GPUI app that keeps every current feature and adds the approved visual and functional improvements.

**Architecture:** One crate with a library and a thin `main.rs`. Pure modules (`color`, `palette`, `history`, `export`, `session`) hold all logic and never import GPUI. `ui` renders them. `picker` hides three OS implementations behind one async function.

**Tech Stack:** Rust 2024, `gpui-kit` 1.1 (re-exports `gpui` 0.3, `gpui-component` 1.1 and icons), `csscolorparser`, `serde`/`serde_json`, `image` (PNG), `dirs`; `ashpd` (Linux), `objc2-app-kit` (macOS), `windows` (Windows).

**Spec:** `docs/superpowers/specs/2026-12-26-colorsteps-rust-gpui-design.md`

## Global Constraints

- Steps: 3 to 17, default 10. Default colours `#0EBEFF` and `#FF42B3`, default mode OKLab, linear easing, hex format.
- Tokens: bg `#16181F`, elevated `#1F222C`, fg `#F4F5F7`, muted `#9AA0AE`, border `#2A2E3A`, accent `#4C8DDD`, success `#2ECC71`, danger `#C91F37`; radii 6 / 12 / 20.
- Window 1000×720, minimum 760×500. Fonts Archivo (display) and Inter (UI), embedded.
- UI text is French. No network access at runtime.
- Pure modules do not import `gpui_kit`.
- Must compile for Windows, macOS and Linux; `cargo clippy --all-targets -- -D warnings` clean.

## Review Focus

- Typing a half-finished or invalid colour: the ramp keeps its last valid value, the field shows an error, nothing panics. (Task 6)
- Dropping from 17 to 3 steps with several locks, then going back: every lock returns. (Task 2)
- A corrupt, truncated or hand-edited session file: the app opens with defaults or clamped values. (Task 4)
- Typing `c` or `x` in a colour field must type a letter, not fire a shortcut. (Task 6)
- Grey endpoints (no hue) in HSL/OKLCH: no unexpected rainbow hue in between. (Task 1)

---

### Task 1: Colour engine

**Files:** Create `Cargo.toml`, `src/lib.rs`, `src/color/{mod,space,mix,harmony}.rs`. Remove the Electron sources and configs.

**Produces:**
- `struct Rgb { r: u8, g: u8, b: u8 }` with `hex() -> String` (`#RRGGBB`), `random() -> Rgb`
- `parse(&str) -> Option<Rgb>`; `enum Format { Hex, Rgb, Hsl, Oklch }` with `Format::write(self, Rgb) -> String`
- `contrast(Rgb, Rgb) -> f32`; `ink(Rgb) -> Rgb` (black or white, best contrast); `enum Grade { Fail, Large, Aa, Aaa }`
- `enum Mode { Oklab, Oklch, Hsl, Rgb }`, `mix(Mode, Rgb, Rgb, f64) -> Rgb`
- `enum Easing { Linear, EaseIn, EaseOut, EaseInOut }`, `Easing::at(self, f64) -> f64` (cubic)
- `enum Harmony { Complementary, Analogous, Triadic, Monochrome }`, `Harmony::of(self, Rgb) -> Vec<Rgb>`

- [ ] Port every assertion of `tests/unit/color.spec.js` as Rust tests, and add: `ink` reaches 4.5:1 on a grid of all colours; `ink(#0EBEFF)` is black; `parse(Format::Oklch.write(c)) == c` on a grid; `parse` accepts `red`, `0ebeff`, `rgb(14 190 255)`, rejects `transparent` and `""`; mixing grey with red in HSL and OKLCH keeps red's hue; every `mix` at 0 and 1 returns the endpoints exactly.
- [ ] Run `cargo test color` → fails to compile. Implement. Run again → passes. Commit.

### Task 2: Palette, locks and history

**Files:** Create `src/palette.rs`, `src/history.rs`.

**Consumes:** Task 1. **Produces:**
- `struct Palette { from, to: Rgb, steps: usize, mode: Mode, easing: Easing, anchors: Vec<Anchor> }`, `struct Anchor { index: usize, of: usize, color: Rgb }`
- `Palette::ramp(&self) -> Vec<Step>`, `struct Step { color: Rgb, kind: StepKind }`, `enum StepKind { End, Locked, Free }`
- `set_steps(usize)` (clamped), `set_step_color(index, Rgb)`, `toggle_lock(index)`, `swap()`
- `History<T, K: PartialEq>`: `record(before: T, key: Option<K>, now: Instant)`, `undo(current: T) -> Option<T>`, `redo(current: T) -> Option<T>`, `can_undo()`, `can_redo()`

Rules: editing the first or last step changes `from` / `to`. A lock stores its position as the exact fraction `index / of`, so it maps to `round(index × (steps − 1) / of)` kept inside the ends; when two locks map to one step, the nearest wins and the other stays dormant. Inside a segment the parameter is `(e(t) − e(a)) / (e(b) − e(a))` with `e` the global easing, so a palette without locks matches the old output. `swap` mirrors lock positions. Edits with the same key within 800 ms merge into one undo entry; 200 entries at most.

- [ ] Tests: no-lock ramp equals `mix` at each eased step; a locked red midpoint pulls both neighbours toward red; lock survives 10 → 9 → 10 at the same index; three locks survive 17 → 3 → 17; locking then unlocking restores the ramp; swap twice is identity; undo/redo round trip; merged slider edits undo in one step; a new edit clears redo.
- [ ] Fail, implement, pass, commit.

### Task 3: Exports

**Files:** Create `src/export.rs`.

**Produces:** `enum Export { Css, Variables, Tailwind4, Tailwind3, Scss, Json, Svg }`, `Export::write(self, &Palette, Format) -> String`, `png(&[Rgb], u32, u32) -> image::ImageResult<Vec<u8>>` (1200×630 bands).

- [ ] Port `tests/unit/exporters.spec.js`; add: Tailwind 4 is an `@theme` block with `--color-gradient-1`; SCSS has `$step-1`; SVG has one `rect` per step covering the width; JSON parses and keeps the keys `from,to,mode,easing,steps,colors`; the PNG decodes to 1200×630 with the right first and last pixels.
- [ ] Fail, implement, pass, commit.

### Task 4: Session

**Files:** Create `src/session.rs`.

**Produces:** `struct Session { palette, format, panel_open }`, `Session::load(&Path) -> Session`, `Session::save(&self, &Path) -> io::Result<()>` (temporary file then rename), `Session::default_path() -> Option<PathBuf>`.

- [ ] Tests: round trip; missing, empty, truncated and non-JSON files give defaults; `steps: 900` clamps to 17; locks on or outside the ends are dropped; unknown fields are ignored.
- [ ] Fail, implement, pass, commit.

### Task 5: Screen picker

**Files:** Create `src/picker/{mod,linux,macos,windows}.rs`.

**Produces:** `async fn pick() -> anyhow::Result<Option<Rgb>>` (`None` = cancelled), called from GPUI's foreground executor.

- Linux: `ashpd` colour picker portal. macOS: `NSColorSampler`. Windows: own thread, screenshot of the virtual screen in a topmost borderless window with a magnifier; click picks, Escape or right click cancels.
- [ ] Pure helpers tested everywhere: float to 8-bit conversion with clamping, `COLORREF` decoding, magnifier placement kept on screen.
- [ ] Compile-check the Windows module from Linux; macOS is checked by CI. Commit.

### Task 6: Interface

**Files:** Create `src/main.rs`, `src/ui/{mod,workspace,theme,assets,title_bar,controls,color_field,curve,ramp,export_dialog,help_dialog,toast}.rs`, `assets/`, `tests/ui.rs`.

- `Workspace` owns the `Palette`, `Format`, `History` and session saving; children emit events and never edit state directly.
- Title bar: panel toggle, name, undo, redo, help, window buttons. Panel (300 px): two colour fields (swatch picker, text, random, screen picker), swap, step slider, mode / format buttons, easing tiles with a drawn curve, one harmony row per scheme with clickable swatches, export button pinned at the bottom. It stays beside the ramp at every size: overlaid, it would hide the codes.
- Ramp: one row per step with number, code, contrast ratio and grade, lock state; hover shows edit and lock. Click selects and copies. Colours ease over 220 ms unless reduced motion is on.
- Keys: arrows select, Enter or `C` copy, `L` lock, `X` swap, `?` help, Escape closes or deselects, Ctrl/Cmd+Z undo, Ctrl/Cmd+Shift+Z and Ctrl+Y redo.
- [ ] Headless tests in `tests/ui.rs`: clicking a row copies its code; `#zz` leaves the ramp unchanged and flags the field; typing `c` and `x` in a field types them; step slider keys change the row count; lock and undo work from the keyboard; export copy writes the shown text; panel toggles; clicking a harmony swatch sets the second colour.
- [ ] Implement, pass, run under a virtual display, look at screenshots at 1000×720, 760×500 and 1400×900, and with 3 and 17 steps. Commit.

### Task 7: Build, packages and docs

**Files:** Modify `.github/workflows/{ci,package,release}.yml`, `README.md`, `CHANGELOG.md`, `.gitignore`. Create `build.rs`, packaging config, app icons.

- CI: format, clippy, tests and build on the three systems. Packages: Windows installer and portable `.exe`, macOS `.dmg`, Linux `.deb` and AppImage. Release on `v*` tags, as today.
- [ ] Build the Linux packages here, push, and get CI green on the three systems. Commit.
