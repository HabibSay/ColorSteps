// node --test site/site.test.mjs

import assert from "node:assert/strict";
import { test } from "node:test";
import { en, fr } from "./texts.mjs";
import { announced, downloads, ratio, systemOf } from "./views.js";

test("le bouton suit l'ordinateur du visiteur", () => {
  const cases = [
    ["windows", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) Chrome/143.0.0.0 Safari/537.36"],
    ["mac", "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Version/26.0 Safari/605.1.15"],
    ["linux", "Mozilla/5.0 (X11; Ubuntu; Linux x86_64; rv:146.0) Gecko/20100101 Firefox/146.0"],
    [null, "Mozilla/5.0 (Linux; Android 10; K) Chrome/143.0.0.0 Mobile Safari/537.36"],
    [null, "Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X) Mobile/15E148 Safari/604.1"],
    [null, "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) Chrome/143.0.0.0 Safari/537.36"],
  ];
  for (const [system, userAgent] of cases) assert.equal(systemOf({ userAgent }), system, userAgent);
  const [, mac] = cases[1];
  assert.equal(systemOf({ userAgent: mac, maxTouchPoints: 5 }), null, "iPad");
});

test("les liens viennent de la version publiée", () => {
  const file = (name) => ({ name, size: 7_401_859, browser_download_url: `https://exemple.test/${name}` });
  const release = { tag_name: "v2.0.0", assets: [file("colorsteps_2.0.0_x64-setup.exe"), file("ColorSteps-portable.exe")] };
  const html = downloads(release, "windows", fr);
  assert.match(html, /exemple\.test\/colorsteps_2\.0\.0_x64-setup\.exe/);
  assert.match(html, /7,4 Mo/);
  assert.match(downloads(release, "windows", en), /Installer.*7\.4 MB/);
  assert.throws(() => downloads(release, "mac", en), /v2\.0\.0/);
});

test("une nouveauté attend que sa version soit celle à télécharger", () => {
  const page = '<dl>\n  <div data-since="1.10.0">Palettes</div>\n  <div>Pipette</div>\n</dl>\n';
  assert.equal(announced(page, "1.9.0"), "<dl>\n  <div>Pipette</div>\n</dl>\n");
  for (const version of ["1.10.0", "1.11.0", "2.0.0"]) assert.match(announced(page, version), /<div>Palettes/, version);
});

test("un contraste n'est jamais arrondi vers le haut", () => {
  assert.match(ratio(6.99, "fr"), /6,9:1.*AA</);
  assert.match(ratio(7, "en"), /7\.0:1.*AAA</);
});

test("le titre et la description tiennent dans un résultat de recherche", () => {
  for (const { page } of [en, fr]) {
    assert.ok(page.title.length <= 65, page.title);
    assert.ok(page.description.length <= 155, page.description);
  }
});

test("les deux langues disent la même chose", () => {
  for (const part of ["page", "live"]) {
    assert.deepEqual(Object.keys(en[part]), Object.keys(fr[part]));
    for (const [name, text] of Object.entries(en[part])) {
      assert.equal(text.includes("{}"), fr[part][name].includes("{}"), name);
    }
  }
});
