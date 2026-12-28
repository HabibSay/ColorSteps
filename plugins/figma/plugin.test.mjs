import assert from "node:assert/strict";
import { test } from "node:test";
import { fakeFigma } from "./fake.mjs";

const THREE = ["#FF0000", "#00FF00", "#0000FF"];
const create = (as, fields = {}) =>
  ({ type: "create", as, group: "ocean", named: true, title: "ColorSteps - Océan", colors: THREE, ...fields });
const names = (items) => items.map(({ name }) => name);

for (const [as, list] of [["variables", "variables"], ["styles", "styles"]]) {
  test(`${as} : un groupe par dégradé, dans l'ordre`, async () => {
    const { file, send, last } = fakeFigma();
    await send(create(as));
    assert.deepEqual(names(file[list]), ["ocean/1", "ocean/2", "ocean/3"]);
    assert.deepEqual(last(), { type: "created", as, name: "ocean", updated: false, left: 0 });
    assert.equal(file.undo, 1);
  });

  test(`${as} : un dégradé nommé est mis à jour, sans rien supprimer`, async () => {
    const { file, send, last } = fakeFigma();
    await send(create(as));
    const before = [...file[list]];
    await send(create(as, { colors: ["#000000", "#FFFFFF"] }));
    assert.deepEqual(file[list], before);
    assert.deepEqual(last(), { type: "created", as, name: "ocean", updated: true, left: 1 });
    await send(create(as, { colors: [...THREE, "#123456"] }));
    assert.equal(file[list].length, 4);
    assert.equal(last().left, 0);
  });

  test(`${as} : sans nom, chaque envoi a son groupe`, async () => {
    const { file, send } = fakeFigma();
    const unnamed = create(as, { group: "gradient", named: false, colors: THREE.slice(1) });
    for (let n = 0; n < 3; n++) await send(unnamed);
    assert.deepEqual(names(file[list]),
      ["gradient/1", "gradient/2", "gradient-2/1", "gradient-2/2", "gradient-3/1", "gradient-3/2"]);
  });
}

test("les couleurs de la personne ne sont jamais modifiées", async () => {
  const { figma, file, send, last } = fakeFigma();
  // Une collection du même nom qui n'est pas la nôtre reste à part.
  const other = figma.variables.createVariableCollection("ColorSteps");
  figma.variables.createVariable("ocean/1", other, "COLOR");
  await send(create("variables"));
  assert.equal(file.collections.length, 2);
  assert.equal(last().name, "ocean");
  assert.deepEqual(file.variables[0].valuesByMode[other.defaultModeId], { r: 1, g: 1, b: 1, a: 1 });

  const mine = figma.createPaintStyle();
  mine.name = "ocean/2";
  mine.paints = ["intact"];
  await send(create("styles"));
  await send(create("styles"));
  assert.deepEqual(names(file.styles), ["ocean/2", "ocean-2/1", "ocean-2/2", "ocean-2/3"]);
  assert.deepEqual(mine.paints, ["intact"]);
  assert.equal(last().updated, true);
});

test("un mode réglé à la main garde ses couleurs", async () => {
  const { file, send } = fakeFigma();
  await send(create("variables"));
  const [collection] = file.collections;
  const { defaultModeId } = collection;
  collection.modes.push({ modeId: "dark", name: "Dark" });
  // Figma remplit un nouveau mode avec les valeurs du premier.
  for (const v of file.variables) v.valuesByMode.dark = { ...v.valuesByMode[defaultModeId] };
  file.variables[0].setValueForMode("dark", { r: 0.5, g: 0.5, b: 0.5 });
  await send(create("variables", { colors: ["#000000", "#000000", "#000000", "#0000FF"] }));
  const red = (variable, mode) => variable.valuesByMode[mode].r;
  assert.equal(red(file.variables[0], defaultModeId), 0);
  assert.equal(red(file.variables[0], "dark"), 0.5);
  assert.equal(file.variables[1].valuesByMode.dark.g, 0);
  assert.equal(file.variables[3].valuesByMode.dark.b, 1);
});

test("les calques forment une rangée au milieu de l'écran", async () => {
  const { figma, file, send } = fakeFigma();
  await send(create("layers"));
  const [frame] = figma.currentPage.selection;
  assert.equal(frame.name, "ColorSteps - Océan");
  assert.equal(frame.children.length, 3);
  assert.deepEqual([frame.x, frame.y], [380, 260]);
  // Copié : cet objet vient du monde à part où le plugin s'exécute.
  assert.deepEqual(structuredClone(frame.children[0].fills), [{ type: "SOLID", color: { r: 1, g: 0, b: 0 } }]);
  assert.equal(file.variables.length + file.styles.length, 0);
});

test("un refus de Figma est dit à la personne", async () => {
  const { send, last } = fakeFigma({ refuse: "no access" });
  await send(create("variables"));
  assert.deepEqual(last(), { type: "failed", reason: "no access" });
});

test("les couleurs de la sélection se lisent de gauche à droite", async () => {
  const { figma, send, last } = fakeFigma();
  const at = (x, fills) => ({ fills, absoluteTransform: [[1, 0, x], [0, 1, 0]] });
  const solid = (r, g, b, visible = true) => ({ type: "SOLID", visible, color: { r, g, b } });
  figma.currentPage.selection = [
    at(200, [{ type: "GRADIENT_LINEAR", gradientStops: [
      { color: { r: 0, g: 0, b: 1, a: 1 } }, { color: { r: 0, g: 1, b: 0, a: 1 } }, { color: { r: 1, g: 1, b: 1, a: 1 } },
    ] }]),
    at(0, [solid(1, 0, 0), solid(0.5, 0, 0, false)]),
    at(300, Symbol("mixed")),
    { type: "SLICE" },
  ];
  figma.listeners.selectionchange();
  assert.deepEqual(last(), { type: "selection", colors: ["#FF0000", "#0000FF", "#FFFFFF"] });
  figma.currentPage.selection = [];
  await send({ type: "ready" });
  assert.deepEqual(last(), { type: "selection", colors: [] });
});

test("les réglages reviennent à l'ouverture suivante", async () => {
  const { file, send } = fakeFigma();
  await send({ type: "settings", settings: { name: "Océan" } });
  await send({ type: "ready" });
  assert.deepEqual(file.sent[0], { type: "settings", settings: { name: "Océan" } });
});
