// Écrit le plugin dans figma/dist, prêt à être importé dans Figma. La fenêtre
// tient en un seul fichier, moteur compris : Figma n'en accepte pas d'autre.
//
//   cargo build --release --locked --features full --target wasm32-unknown-unknown \
//     --manifest-path site/engine/Cargo.toml --target-dir figma/target
//   node figma/build.mjs

import { copyFileSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";

const at = (path) => new URL(path, import.meta.url);
const read = (path) => readFileSync(at(path), "utf8");
// Tout se retrouve dans une même page : il n'y a plus rien à exporter.
const inline = (path) => read(path).replace(/^export /gm, "");

const engine = readFileSync(at("target/wasm32-unknown-unknown/release/colorsteps_site.wasm"));
const script = [
  `const ENGINE = "${engine.toString("base64")}";`,
  inline("../site/engine.js"),
  inline("src/texts.js"),
  inline("src/ui.js"),
].join("\n");
const parts = { css: read("src/ui.css"), script };

mkdirSync(at("dist"), { recursive: true });
writeFileSync(at("dist/ui.html"), read("src/ui.html").replace(/\{\{(\w+)\}\}/g, (_, name) => parts[name]));
copyFileSync(at("src/code.js"), at("dist/code.js"));
copyFileSync(at("manifest.json"), at("dist/manifest.json"));
