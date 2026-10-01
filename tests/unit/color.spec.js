import { describe, it, expect } from 'vitest'
import {
  rgbObjectFromHex,
  rgbArrayFromHex,
  colorName,
  interpolateColors,
  brightness,
  adjust,
  randomHex,
  parseColor,
  formatColor,
  harmonize,
  applyOverrides,
  hslObjectFromHex,
  EASINGS
} from '../../src/utils/color'

describe('utils/color — basics', () => {
  it('rgbObjectFromHex parses valid hex', () => {
    expect(rgbObjectFromHex('#0EBEFF')).toEqual({ r: 14, g: 190, b: 255 })
  })
  it('rgbObjectFromHex returns null on invalid hex', () => {
    expect(rgbObjectFromHex('nope')).toBeNull()
  })
  it('colorName produces uppercase #RRGGBB', () => {
    expect(colorName([14, 190, 255])).toBe('#0EBEFF')
  })
  it('round-trip hex -> rgb -> hex', () => {
    const hex = '#1A2B3C'
    expect(colorName(rgbArrayFromHex(hex))).toBe(hex)
  })
  it('brightness extremes', () => {
    expect(brightness('#FFFFFF')).toBe(255)
    expect(brightness('#000000')).toBe(0)
  })
  it('adjust picks readable foreground', () => {
    expect(adjust([255, 255, 255])).toBe('#000')
    expect(adjust([0, 0, 0])).toBe('#fff')
  })
  it('randomHex returns valid #RRGGBB', () => {
    for (let i = 0; i < 200; i++) expect(randomHex()).toMatch(/^#[0-9A-F]{6}$/)
  })
})

describe('utils/color — parseColor', () => {
  it('accepts 3- and 6-digit hex', () => {
    expect(parseColor('#0be')).toBe('#00BBEE')
    expect(parseColor('#0EBEFF')).toBe('#0EBEFF')
  })
  it('accepts rgb() and hsl()', () => {
    expect(parseColor('rgb(14, 190, 255)')).toBe('#0EBEFF')
    expect(parseColor('hsl(0, 100%, 50%)')).toBe('#FF0000')
    expect(parseColor('hsl(120, 100%, 50%)')).toBe('#00FF00')
  })
  it('rejects garbage', () => {
    expect(parseColor('not-a-color')).toBeNull()
  })
})

describe('utils/color — interpolateColors', () => {
  it('produces exact endpoints in every mode', () => {
    for (const mode of ['rgb', 'hsl', 'oklab']) {
      const out = interpolateColors('#000000', '#FFFFFF', 5, { mode })
      expect(out[0]).toEqual([0, 0, 0])
      expect(out[4]).toEqual([255, 255, 255])
    }
  })
  it('rgb midpoint is linear', () => {
    const out = interpolateColors('#000000', '#FFFFFF', 3, { mode: 'rgb' })
    expect(out[1]).toEqual([128, 128, 128])
  })
  it('oklab midpoint differs from rgb (perceptual)', () => {
    const ok = interpolateColors('#000000', '#FFFFFF', 3, { mode: 'oklab' })[1]
    const rgb = interpolateColors('#000000', '#FFFFFF', 3, { mode: 'rgb' })[1]
    expect(ok[0]).not.toEqual(rgb[0])
  })
  it('default mode is oklab', () => {
    const d = interpolateColors('#000000', '#FFFFFF', 3)[1]
    const ok = interpolateColors('#000000', '#FFFFFF', 3, { mode: 'oklab' })[1]
    expect(d).toEqual(ok)
  })
})

describe('utils/color — easing', () => {
  it('all curves keep 0 and 1 fixed', () => {
    for (const fn of Object.values(EASINGS)) {
      expect(fn(0)).toBeCloseTo(0)
      expect(fn(1)).toBeCloseTo(1)
    }
  })
  it('ease-in is below linear mid, ease-out above', () => {
    expect(EASINGS['ease-in'](0.5)).toBeLessThan(0.5)
    expect(EASINGS['ease-out'](0.5)).toBeGreaterThan(0.5)
  })
})

describe('utils/color — formatColor', () => {
  it('formats hex/rgb/hsl', () => {
    const c = [14, 190, 255]
    expect(formatColor(c, 'hex')).toBe('#0EBEFF')
    expect(formatColor(c, 'rgb')).toBe('rgb(14, 190, 255)')
    expect(formatColor(c, 'hsl')).toMatch(/^hsl\(\d+, \d+%, \d+%\)$/)
  })
})

describe('utils/color — harmonize', () => {
  it('complementary of red is cyan', () => {
    expect(harmonize('#FF0000', 'complementary')).toEqual(['#00FFFF'])
  })
  it('triadic of red gives green and blue', () => {
    expect(harmonize('#FF0000', 'triadic')).toEqual(['#00FF00', '#0000FF'])
  })
  it('analogous returns 2 valid hexes', () => {
    const out = harmonize('#FF0000', 'analogous')
    expect(out).toHaveLength(2)
    out.forEach((h) => expect(h).toMatch(/^#[0-9A-F]{6}$/))
  })
  it('monochrome keeps the hue', () => {
    harmonize('#FF0000', 'monochrome').forEach((h) => expect(hslObjectFromHex(h).h).toBe(0))
  })
  it('invalid hex returns empty', () => {
    expect(harmonize('nope', 'complementary')).toEqual([])
  })
})

describe('utils/color — applyOverrides', () => {
  const base = [[0, 0, 0], [128, 128, 128], [255, 255, 255]]
  it('keeps base when nothing locked', () => {
    expect(applyOverrides(base, {}, {})).toEqual(base)
  })
  it('replaces a locked index that has an override', () => {
    const out = applyOverrides(base, { 1: '#FF0000' }, { 1: true })
    expect(out[1]).toEqual([255, 0, 0])
    expect(out[0]).toEqual([0, 0, 0])
  })
  it('ignores an override that is not locked', () => {
    expect(applyOverrides(base, { 1: '#FF0000' }, {})[1]).toEqual([128, 128, 128])
  })
  it('ignores a lock without a valid override', () => {
    expect(applyOverrides(base, { 1: 'nope' }, { 1: true })[1]).toEqual([128, 128, 128])
  })
})
