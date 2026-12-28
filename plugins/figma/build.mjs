// Écrit `ui.html`, la fenêtre du plugin, à refaire après tout changement dans `src`
// ou dans le moteur. Elle tient en un seul fichier, moteur compris : Figma n'en
// accepte pas d'autre.
//
//   cargo build --release --locked --features full --target wasm32-unknown-unknown \
//     --manifest-path site/engine/Cargo.toml --target-dir plugins/figma/target
//   node plugins/figma/build.mjs

import { readFileSync, writeFileSync } from "node:fs";

const at = (path) => new URL(path, import.meta.url);
const read = (path) => readFileSync(at(path), "utf8");
// Tout se retrouve dans une même page : il n'y a plus rien à exporter.
const inline = (path) => read(path).replace(/^export /gm, "");

const engine = readFileSync(at("target/wasm32-unknown-unknown/release/colorsteps_site.wasm"));
const script = [
  `const ENGINE = "${engine.toString("base64")}";`,
  inline("../../site/engine.js"),
  inline("src/texts.js"),
  inline("src/ui.js"),
].join("\n");
const parts = { css: read("src/ui.css"), script };

const page = read("src/ui.html").replace(/\{\{(\w+)\}\}/g, (_, name) => parts[name]);
writeFileSync(at("ui.html"), page.replace("<html>", "<html>\n<!-- Fabriqué par build.mjs : changez plutôt les fichiers de src. -->"));
