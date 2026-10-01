/**
 * Module couleur pur (sans dépendance à Vue ni DOM).
 * Conversions hex/rgb/hsl, interpolation (RGB / HSL / OKLab), courbes de
 * répartition et formatage. Testable unitairement (tests/unit/color.spec.js).
 */

export function hexArray(hex) {
  return /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex)
}

export function rgbObjectFromHex(hex) {
  const result = hexArray(hex)
  return result
    ? { r: parseInt(result[1], 16), g: parseInt(result[2], 16), b: parseInt(result[3], 16) }
    : null
}

export function rgbArrayFromHex(hex) {
  const rgb = rgbObjectFromHex(hex)
  return [rgb.r, rgb.g, rgb.b]
}

export function hslObjectFromHex(hex) {
  const hsl = {}
  const rgb = rgbObjectFromHex(hex)
  rgb.r /= 255; rgb.g /= 255; rgb.b /= 255
  const max = Math.max(rgb.r, rgb.g, rgb.b)
  const min = Math.min(rgb.r, rgb.g, rgb.b)
  hsl.l = (max + min) / 2
  if (max === min) {
    hsl.h = hsl.s = 0
  } else {
    const d = max - min
    hsl.s = hsl.l > 0.5 ? d / (2 - max - min) : d / (max + min)
    switch (max) {
      case rgb.r: hsl.h = (rgb.g - rgb.b) / d + (rgb.g < rgb.b ? 6 : 0); break
      case rgb.g: hsl.h = (rgb.b - rgb.r) / d + 2; break
      case rgb.b: hsl.h = (rgb.r - rgb.g) / d + 4; break
    }
    hsl.h /= 6
  }
  return { h: Math.round(hsl.h * 360), s: Math.round(hsl.s * 100), l: Math.round(hsl.l * 100) }
}

export function hslArrayFromHex(hex) {
  const hsl = hslObjectFromHex(hex)
  return [hsl.h, hsl.s, hsl.l]
}

export function hexToRgb(hex) {
  const rgb = rgbObjectFromHex(hex)
  return `rgb(${rgb.r},${rgb.g},${rgb.b})`
}

export function hexToHsl(hex) {
  const hsl = hslObjectFromHex(hex)
  return `hsl(${hsl.h},${hsl.s}%,${hsl.l}%)`
}

export function rgbChannelToHex(channel) {
  const hex = channel.toString(16)
  return hex.length === 1 ? `0${hex}` : hex
}

export function rgbToHex(r, g, b) {
  return `#${rgbChannelToHex(r)}${rgbChannelToHex(g)}${rgbChannelToHex(b)}`
}

export function rgbArrayToHex(color) {
  return rgbToHex(color[0], color[1], color[2])
}

export function hslToRgbObject(h, s, l) {
  let r, g, b
  if (s === 0) {
    r = g = b = l
  } else {
    const hue2rgb = (p, q, t) => {
      if (t < 0) t += 1
      if (t > 1) t -= 1
      if (t < 1 / 6) return p + (q - p) * 6 * t
      if (t < 1 / 2) return q
      if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6
      return p
    }
    const q = l < 0.5 ? l * (1 + s) : l + s - l * s
    const p = 2 * l - q
    r = hue2rgb(p, q, h + 1 / 3)
    g = hue2rgb(p, q, h)
    b = hue2rgb(p, q, h - 1 / 3)
  }
  return { r: Math.round(r * 255), g: Math.round(g * 255), b: Math.round(b * 255) }
}

export function hslToRgb(h, s, l) {
  const rgb = hslToRgbObject(h, s, l)
  return `rgb(${rgb.r}, ${rgb.g}, ${rgb.b})`
}

export function hslToHex(h, s, l) {
  const rgb = hslToRgbObject(h, s, l)
  return rgbToHex(rgb.r, rgb.g, rgb.b)
}

export function brightness(hex) {
  const rgb = rgbObjectFromHex(hex)
  return (rgb.r * 299 + rgb.g * 587 + rgb.b * 114) / 1000
}

export function foregroundAdjust(hex, test, lightHex, darkHex) {
  test = test || 154
  lightHex = lightHex || '#fff'
  darkHex = darkHex || '#000'
  return brightness(hex) < test ? lightHex : darkHex
}

/* ---- Parsing d'entrée (hex / rgb() / hsl()) ---- */

function clamp255(n) { return Math.min(255, Math.max(0, Math.round(n))) }

/** Retourne '#RRGGBB' majuscule, ou null si non parsable en mode pur. */
export function parseColor(input) {
  if (typeof input !== 'string') return null
  const s = input.trim().toLowerCase()
  let m
  if ((m = /^#([0-9a-f]{3})$/.exec(s))) {
    return ('#' + m[1].split('').map((c) => c + c).join('')).toUpperCase()
  }
  if ((m = /^#([0-9a-f]{6})$/.exec(s))) {
    return '#' + m[1].toUpperCase()
  }
  if ((m = /^rgba?\(\s*(\d+)[\s,]+(\d+)[\s,]+(\d+)\s*(?:,[\s\d.]+\s*)?\)$/.exec(s))) {
    return rgbToHex(clamp255(+m[1]), clamp255(+m[2]), clamp255(+m[3])).toUpperCase()
  }
  if ((m = /^hsla?\(\s*(\d+)[\s,]+(\d+)%[\s,]+(\d+)%\s*(?:,[\s\d.%]+\s*)?\)$/.exec(s))) {
    const rgb = hslToRgbObject((+m[1]) % 360 / 360, (+m[2]) / 100, (+m[3]) / 100)
    return rgbToHex(rgb.r, rgb.g, rgb.b).toUpperCase()
  }
  return null
}

/* ---- OKLab (perceptuel) ---- */

function srgbToLinear(c) {
  c /= 255
  return c <= 0.04045 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4)
}
function linearToSrgb(c) {
  const v = c <= 0.0031308 ? c * 12.92 : 1.055 * Math.pow(c, 1 / 2.4) - 0.055
  return clamp255(v * 255)
}
function rgbToOklab([r, g, b]) {
  const lr = srgbToLinear(r), lg = srgbToLinear(g), lb = srgbToLinear(b)
  const l = Math.cbrt(0.4122214708 * lr + 0.5363325363 * lg + 0.0514459929 * lb)
  const m = Math.cbrt(0.2119034982 * lr + 0.6806995451 * lg + 0.1073969566 * lb)
  const s = Math.cbrt(0.0883024619 * lr + 0.2817188376 * lg + 0.6299787005 * lb)
  return [
    0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
    1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
    0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s
  ]
}
function oklabToRgb([L, a, b]) {
  const l_ = L + 0.3963377774 * a + 0.2158037573 * b
  const m_ = L - 0.1055613458 * a - 0.0638541728 * b
  const s_ = L - 0.0894841775 * a - 1.2914855480 * b
  const l = l_ ** 3, m = m_ ** 3, s = s_ ** 3
  return [
    linearToSrgb(4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s),
    linearToSrgb(-1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s),
    linearToSrgb(-0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s)
  ]
}

/* ---- Modes d'interpolation ---- */

function mixRgb(hex1, hex2, t) {
  return interpolateColor(rgbArrayFromHex(hex1), rgbArrayFromHex(hex2), t)
}
function mixOklab(hex1, hex2, t) {
  const A = rgbToOklab(rgbArrayFromHex(hex1))
  const B = rgbToOklab(rgbArrayFromHex(hex2))
  return oklabToRgb([A[0] + (B[0] - A[0]) * t, A[1] + (B[1] - A[1]) * t, A[2] + (B[2] - A[2]) * t])
}
function mixHsl(hex1, hex2, t) {
  const A = hslObjectFromHex(hex1)
  const B = hslObjectFromHex(hex2)
  let dh = B.h - A.h
  if (dh > 180) dh -= 360
  if (dh < -180) dh += 360
  const h = (((A.h + dh * t) % 360) + 360) % 360 / 360
  const s = (A.s + (B.s - A.s) * t) / 100
  const l = (A.l + (B.l - A.l) * t) / 100
  const rgb = hslToRgbObject(h, s, l)
  return [rgb.r, rgb.g, rgb.b]
}

export const EASINGS = {
  'linear': (t) => t,
  'ease-in': (t) => t * t * t,
  'ease-out': (t) => 1 - Math.pow(1 - t, 3),
  'ease-in-out': (t) => (t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2)
}

/**
 * Retourne `steps` couleurs [r,g,b] interpolées entre deux hex.
 * @param {string} hex1
 * @param {string} hex2
 * @param {number} steps
 * @param {{mode?:'rgb'|'hsl'|'oklab', easing?:string}} [opts]
 */
export function interpolateColors(hex1, hex2, steps, opts = {}) {
  const { mode = 'oklab', easing = 'linear' } = opts
  const ease = EASINGS[easing] || EASINGS.linear
  const mix = mode === 'rgb' ? mixRgb : mode === 'hsl' ? mixHsl : mixOklab
  const out = []
  const denom = steps > 1 ? steps - 1 : 1
  const start = rgbArrayFromHex(hex1)
  const end = rgbArrayFromHex(hex2)
  for (let i = 0; i < steps; i++) {
    if (i === 0) { out.push(start.slice()); continue }
    if (i === steps - 1) { out.push(end.slice()); continue }
    out.push(mix(hex1, hex2, ease(i / denom)))
  }
  return out
}

/** @deprecated signature historique (factor direct). Conservé pour compat. */
export function interpolateColor(color1, color2, factor) {
  if (arguments.length < 3) factor = 0.5
  const result = color1.slice()
  for (let i = 0; i < 3; i++) result[i] = Math.round(result[i] + factor * (color2[i] - color1[i]))
  return result
}

/** Formate une couleur [r,g,b] dans le format demandé. */
export function formatColor(color, fmt = 'hex') {
  if (fmt === 'rgb') return `rgb(${color[0]}, ${color[1]}, ${color[2]})`
  if (fmt === 'hsl') {
    const hsl = hslObjectFromHex(rgbArrayToHex(color))
    return `hsl(${hsl.h}, ${hsl.s}%, ${hsl.l}%)`
  }
  return colorName(color)
}

/**
 * Applique les ancres verrouillées sur une rampe calculée.
 * @param {number[][]} base - [[r,g,b], ...]
 * @param {Object} overrides - { [index]: '#RRGGBB' }
 * @param {Object} locked - { [index]: true }
 * Seules les étapes verrouillées avec un hex valide remplacent la base.
 */
export function applyOverrides(base, overrides = {}, locked = {}) {
  return base.map((rgb, i) => {
    const hex = overrides[i]
    if (locked[i] && hex && rgbObjectFromHex(hex)) return rgbArrayFromHex(hex)
    return rgb
  })
}

export const HARMONY_SCHEMES = ['complementary', 'analogous', 'triadic', 'monochrome']

function hslHex(h, s, l) {
  const hh = ((h % 360) + 360) % 360 / 360
  const ss = Math.min(100, Math.max(0, s)) / 100
  const ll = Math.min(100, Math.max(0, l)) / 100
  const rgb = hslToRgbObject(hh, ss, ll)
  return rgbToHex(rgb.r, rgb.g, rgb.b).toUpperCase()
}

/** Partenaires d'harmonie (d'après la teinte de `hex`), en '#RRGGBB'. */
export function harmonize(hex, scheme = 'complementary') {
  if (!hexArray(hex)) return []
  const { h, s, l } = hslObjectFromHex(hex)
  switch (scheme) {
    case 'complementary': return [hslHex(h + 180, s, l)]
    case 'analogous': return [hslHex(h - 30, s, l), hslHex(h + 30, s, l)]
    case 'triadic': return [hslHex(h + 120, s, l), hslHex(h + 240, s, l)]
    case 'monochrome': return [hslHex(h, s, l - 20), hslHex(h, s, l + 20)]
    default: return []
  }
}

/** Couleur de premier plan (#fff/#000) adaptée à une couleur [r,g,b]. */
export function adjust(color) {
  const hex = rgbToHex(color[0], color[1], color[2])
  return foregroundAdjust(hex)
}

/** Nom hexadécimal (#RRGGBB majuscules) d'une couleur [r,g,b]. */
export function colorName(color) {
  return rgbArrayToHex(color).toUpperCase()
}

/** Couleur hex aléatoire valide (#RRGGBB). */
export function randomHex() {
  return (
    '#' +
    Math.floor(Math.random() * 0xffffff)
      .toString(16)
      .padStart(6, '0')
      .toUpperCase()
  )
}
