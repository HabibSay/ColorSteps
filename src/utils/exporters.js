import { formatColor } from './color'

/** CSS `linear-gradient` (90deg) à partir des couleurs [r,g,b]. */
export function toCss(colors, fmt = 'hex') {
  const stops = colors.map((c) => formatColor(c, fmt)).join(', ')
  return `background: linear-gradient(90deg, ${stops});`
}

/** Bloc de variables CSS `:root { --step-N: ... }`. */
export function toCssVars(colors, fmt = 'hex') {
  const lines = colors.map((c, i) => `  --step-${i + 1}: ${formatColor(c, fmt)};`)
  return `:root {\n${lines.join('\n')}\n}`
}

/** JSON : méta (from/to/mode/easing) + liste de couleurs hex. */
export function toJson(colors, meta = {}) {
  return JSON.stringify({
    from: meta.from || null,
    to: meta.to || null,
    mode: meta.mode || null,
    easing: meta.easing || null,
    steps: colors.length,
    colors: colors.map((c) => formatColor(c, 'hex'))
  }, null, 2)
}

/** Objet de couleurs pour `tailwind.config.js`. */
export function toTailwind(colors) {
  const entries = colors.map((c, i) => `        '${i + 1}': '${formatColor(c, 'hex')}'`)
  return `// tailwind.config.js\nmodule.exports = {\n  theme: {\n    extend: {\n      colors: {\n        gradient: {\n${entries.join(',\n')}\n        }\n      }\n    }\n  }\n}`
}
