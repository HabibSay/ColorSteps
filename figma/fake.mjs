// Un faux Figma, d'après sa documentation : assez pour exécuter `code.js` hors du logiciel.

import { readFileSync } from "node:fs";
import vm from "node:vm";

const CODE = readFileSync(new URL("src/code.js", import.meta.url), "utf8");

class Item {
  #shared = new Map();
  constructor(fields) { Object.assign(this, fields); }
  setSharedPluginData(namespace, key, value) { this.#shared.set(`${namespace}/${key}`, value); }
  getSharedPluginData(namespace, key) { return this.#shared.get(`${namespace}/${key}`) ?? ""; }
}

export function fakeFigma({ settings, refuse } = {}) {
  let id = 0;
  const file = { collections: [], variables: [], styles: [], page: [], undo: 0, sent: [], settings };
  const node = (type) => {
    const node = new Item({
      type, children: [], fills: [],
      resize(width, height) { Object.assign(node, { width, height }); },
      appendChild(child) { node.children.push(child); },
    });
    file.page.push(node);
    return node;
  };
  const figma = {
    showUI() {},
    on(event, listener) { figma.listeners[event] = listener; },
    listeners: {},
    ui: { postMessage: (message) => file.sent.push(structuredClone(message)) },
    clientStorage: {
      getAsync: async () => file.settings,
      setAsync: async (_, value) => { file.settings = structuredClone(value); },
    },
    currentPage: { selection: [] },
    viewport: { center: { x: 500, y: 300 }, scrollAndZoomIntoView() {} },
    commitUndo() { file.undo++; },
    createFrame: () => node("FRAME"),
    createRectangle: () => node("RECTANGLE"),
    getLocalPaintStylesAsync: async () => [...file.styles],
    createPaintStyle() {
      const style = new Item({ name: "", paints: [] });
      file.styles.push(style);
      return style;
    },
    variables: {
      getLocalVariableCollectionsAsync: async () => [...file.collections],
      getLocalVariablesAsync: async () => [...file.variables],
      createVariableCollection(name) {
        const modes = [{ modeId: `m${++id}`, name: "Mode 1" }];
        const collection = new Item({ id: `c${++id}`, name, modes, defaultModeId: modes[0].modeId });
        file.collections.push(collection);
        return collection;
      },
      createVariable(name, collection, resolvedType) {
        if (refuse) throw new Error(refuse);
        const twin = file.variables.some((v) => v.variableCollectionId === collection.id && v.name === name);
        if (twin) throw new Error(`duplicate variable name ${name}`);
        const variable = new Item({
          id: `v${++id}`, name, resolvedType, variableCollectionId: collection.id, valuesByMode: {},
          setValueForMode(mode, value) {
            if (!collection.modes.some(({ modeId }) => modeId === mode)) throw new Error("unknown mode");
            variable.valuesByMode[mode] = { ...value, a: 1 };
          },
        });
        for (const { modeId } of collection.modes) variable.valuesByMode[modeId] = { r: 1, g: 1, b: 1, a: 1 };
        file.variables.push(variable);
        return variable;
      },
    },
  };
  // Les tableaux du plugin viendraient sinon d'un autre monde que ceux du test.
  vm.runInNewContext(CODE, { figma, __html__: "", console: { error() {} }, Array, Object, Set });
  return {
    figma,
    file,
    send: (message) => figma.ui.onmessage(message),
    last: () => file.sent.at(-1),
  };
}
