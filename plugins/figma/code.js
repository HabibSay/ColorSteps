// La partie du plugin qui lit et modifie le fichier Figma. Elle n'a pas de page :
// la fenêtre (`ui.html`) lui envoie des messages et reçoit ses réponses.
//
// Figma l'exécute dans son propre interprète : pas de `?.`, `??` ni `{ ...objet }`.
//
// Le plugin ne supprime jamais rien, et ne modifie que ce qu'il a créé.

// Partagé plutôt que privé : une marque privée se perdrait si l'identifiant du
// plugin changeait.
const MARK = ["colorsteps", "made-here"];
const mark = (item) => item.setSharedPluginData(MARK[0], MARK[1], "1");
const isOurs = (item) => item.getSharedPluginData(MARK[0], MARK[1]) === "1";

const SETTINGS = "settings";

/** `#RRGGBB` dans l'écriture de Figma. */
function paint(hex) {
  const channel = (start) => parseInt(hex.slice(start, start + 2), 16) / 255;
  return { r: channel(1), g: channel(3), b: channel(5) };
}

const same = (a, b) =>
  Boolean(a && b) && ["r", "g", "b"].every((c) => Math.abs(a[c] - b[c]) < 1e-4);

/**
 * Le groupe à remplir parmi les éléments déjà là. Un dégradé nommé retrouve le
 * sien. Sans nom, ou si un autre élément occupe la place, on prend `ocean-2`.
 */
function place(group, named, count, items) {
  for (let n = 1; ; n++) {
    const name = n === 1 ? group : `${group}-${n}`;
    const members = items.filter((item) => item.name.startsWith(`${name}/`));
    const wanted = new Set(Array.from({ length: count }, (_, i) => `${name}/${i + 1}`));
    const taken = members.some((item) => wanted.has(item.name) && !isOurs(item));
    if (members.length && (!named || taken)) continue;
    const ours = members.filter(isOurs);
    return {
      name,
      find: (step) => ours.find((item) => item.name === `${name}/${step}`),
      updated: ours.length > 0,
      // Les étapes d'un envoi précédent, plus long.
      left: ours.filter((item) => /\/\d+$/.test(item.name) && !wanted.has(item.name)).length,
    };
  }
}

async function createVariables(request) {
  const collections = await figma.variables.getLocalVariableCollectionsAsync();
  let collection = collections.find(isOurs);
  if (!collection) {
    collection = figma.variables.createVariableCollection("ColorSteps");
    mark(collection);
  }
  const variables = await figma.variables.getLocalVariablesAsync();
  const inside = variables.filter((variable) => variable.variableCollectionId === collection.id);
  const group = place(request.group, request.named, request.colors.length, inside);
  request.colors.forEach((hex, index) => {
    const color = paint(hex);
    let variable = group.find(index + 1);
    const before = variable && variable.valuesByMode[collection.defaultModeId];
    if (!variable) {
      variable = figma.variables.createVariable(`${group.name}/${index + 1}`, collection, "COLOR");
      mark(variable);
    }
    for (const mode of collection.modes) {
      // Un mode réglé à la main, sombre par exemple, garde ses couleurs.
      const follows = !before || mode.modeId === collection.defaultModeId
        || same(before, variable.valuesByMode[mode.modeId]);
      if (follows) variable.setValueForMode(mode.modeId, color);
    }
  });
  return group;
}

async function createStyles(request) {
  const styles = await figma.getLocalPaintStylesAsync();
  const group = place(request.group, request.named, request.colors.length, styles);
  request.colors.forEach((hex, index) => {
    let style = group.find(index + 1);
    if (!style) {
      style = figma.createPaintStyle();
      style.name = `${group.name}/${index + 1}`;
      mark(style);
    }
    style.paints = [{ type: "SOLID", color: paint(hex) }];
  });
  return group;
}

/** Une rangée de rectangles au milieu de l'écran, toujours nouvelle. */
async function createLayers(request) {
  const size = 80;
  const frame = figma.createFrame();
  frame.name = request.title;
  frame.layoutMode = "HORIZONTAL";
  frame.primaryAxisSizingMode = "AUTO";
  frame.counterAxisSizingMode = "AUTO";
  frame.fills = [];
  for (const hex of request.colors) {
    const rectangle = figma.createRectangle();
    rectangle.name = hex;
    rectangle.resize(size, size);
    rectangle.fills = [{ type: "SOLID", color: paint(hex) }];
    frame.appendChild(rectangle);
  }
  frame.x = Math.round(figma.viewport.center.x - (size * request.colors.length) / 2);
  frame.y = Math.round(figma.viewport.center.y - size / 2);
  figma.currentPage.selection = [frame];
  figma.viewport.scrollAndZoomIntoView([frame]);
  return { name: request.title, updated: false, left: 0 };
}

const CREATE = { variables: createVariables, styles: createStyles, layers: createLayers };

/** Les couleurs visibles des objets sélectionnés, de gauche à droite. */
function selectedColors() {
  const hex = ({ r, g, b }) =>
    `#${[r, g, b].map((c) => Math.round(c * 255).toString(16).padStart(2, "0")).join("")}`.toUpperCase();
  const edge = (node) => node.absoluteTransform || [[0, 0, 0], [0, 0, 0]];
  const nodes = Array.from(figma.currentPage.selection)
    .sort((a, b) => edge(a)[0][2] - edge(b)[0][2] || edge(a)[1][2] - edge(b)[1][2]);
  const colors = [];
  for (const node of nodes) {
    // Des remplissages différents dans un même texte donnent `figma.mixed`.
    if (!("fills" in node) || !Array.isArray(node.fills)) continue;
    for (const fill of node.fills) {
      if (fill.visible === false) continue;
      if (fill.type === "SOLID") colors.push(hex(fill.color));
      if (fill.gradientStops) {
        const stops = fill.gradientStops;
        colors.push(hex(stops[0].color), hex(stops[stops.length - 1].color));
      }
    }
  }
  return Array.from(new Set(colors));
}

const tellSelection = () => figma.ui.postMessage({ type: "selection", colors: selectedColors() });

figma.showUI(__html__, { width: 320, height: 632, themeColors: true });
figma.on("selectionchange", tellSelection);

figma.ui.onmessage = async (message) => {
  if (message.type === "ready") {
    let settings = null;
    try {
      settings = await figma.clientStorage.getAsync(SETTINGS);
    } catch (error) {
      console.error(error);
    }
    figma.ui.postMessage({ type: "settings", settings });
    tellSelection();
  }
  if (message.type === "settings") {
    figma.clientStorage.setAsync(SETTINGS, message.settings).catch(console.error);
  }
  if (message.type === "create") {
    try {
      const { name, updated, left } = await CREATE[message.as](message);
      figma.ui.postMessage({ type: "created", as: message.as, name, updated, left });
    } catch (error) {
      console.error(error);
      figma.ui.postMessage({ type: "failed", reason: String((error && error.message) || error) });
    }
    // Un seul « Annuler » retire tout l'envoi.
    figma.commitUndo();
  }
};
