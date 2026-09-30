/**
 * Module couleur pur (sans dépendance à Vue ni DOM).
 * Fonctions de conversion hex/rgb/hsl et d'interpolation de dégradé.
 * Testable unitairement (voir tests/unit/color.spec.js).
 */

export function hexArray(hex) {
  return /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex)
}

export function rgbObjectFromHex(hex) {
  const result = hexArray(hex)
  return result
    ? {
        r: parseInt(result[1], 16),
        g: parseInt(result[2], 16),
        b: parseInt(result[3], 16)
      }
    : null
}

export function rgbArrayFromHex(hex) {
  const rgb = rgbObjectFromHex(hex)
  return [rgb.r, rgb.g, rgb.b]
}

export function hslObjectFromHex(hex) {
  const hsl = {}
  const rgb = rgbObjectFromHex(hex)

  rgb.r /= 255
  rgb.g /= 255
  rgb.b /= 255
  const max = Math.max(rgb.r, rgb.g, rgb.b)
  const min = Math.min(rgb.r, rgb.g, rgb.b)

  hsl.l = (max + min) / 2

  if (max === min) {
    hsl.h = hsl.s = 0 // achromatic
  } else {
    const d = max - min
    hsl.s = hsl.l > 0.5 ? d / (2 - max - min) : d / (max + min)

    switch (max) {
      case rgb.r:
        hsl.h = (rgb.g - rgb.b) / d + (rgb.g < rgb.b ? 6 : 0)
        break
      case rgb.g:
        hsl.h = (rgb.b - rgb.r) / d + 2
        break
      case rgb.b:
        hsl.h = (rgb.r - rgb.g) / d + 4
        break
    }

    hsl.h /= 6
  }

  return {
    h: Math.round(hsl.h * 360),
    s: Math.round(hsl.s * 100),
    l: Math.round(hsl.l * 100)
  }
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
    r = g = b = l // achromatic
  } else {
    const hue2rgb = function hue2rgb(p, q, t) {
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

  return {
    r: Math.round(r * 255),
    g: Math.round(g * 255),
    b: Math.round(b * 255)
  }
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

export function interpolateColor(color1, color2, factor) {
  if (arguments.length < 3) {
    factor = 0.5
  }
  const result = color1.slice()

  for (let i = 0; i < 3; i++) {
    result[i] = Math.round(result[i] + factor * (color2[i] - color1[i]))
  }
  return result
}

/**
 * Retourne une tableau de `steps` couleurs [r,g,b] interpolées entre les
 * deux couleurs hex en paramètre.
 */
export function interpolateColors(color1, color2, steps) {
  const stepFactor = 1 / (steps - 1)
  const interpolatedColorArray = []

  const start = rgbArrayFromHex(color1).map(Number)
  const end = rgbArrayFromHex(color2).map(Number)

  for (let i = 0; i < steps; i++) {
    interpolatedColorArray.push(interpolateColor(start, end, stepFactor * i))
  }

  return interpolatedColorArray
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
