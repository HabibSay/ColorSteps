import { describe, it, expect } from 'vitest'
import {
  rgbObjectFromHex,
  rgbArrayFromHex,
  colorName,
  interpolateColors,
  brightness,
  adjust,
  randomHex
} from '../../src/utils/color'

describe('utils/color', () => {
  it('rgbObjectFromHex parse un hex valide', () => {
    expect(rgbObjectFromHex('#0EBEFF')).toEqual({ r: 14, g: 190, b: 255 })
  })

  it('rgbObjectFromHex retourne null sur hex invalide', () => {
    expect(rgbObjectFromHex('not-a-color')).toBeNull()
  })

  it('rgbArrayFromHex renvoie [r,g,b]', () => {
    expect(rgbArrayFromHex('#FF42B3')).toEqual([255, 66, 179])
  })

  it('colorName produit un hex majuscule #RRGGBB', () => {
    expect(colorName([14, 190, 255])).toBe('#0EBEFF')
  })

  it('round-trip hex -> rgb -> hex', () => {
    const hex = '#1A2B3C'
    expect(colorName(rgbArrayFromHex(hex))).toBe(hex)
  })

  it('interpolateColors génère le bon nombre de pas', () => {
    const out = interpolateColors('#000000', '#FFFFFF', 5)
    expect(out).toHaveLength(5)
    expect(out[0]).toEqual([0, 0, 0])
    expect(out[4]).toEqual([255, 255, 255])
  })

  it('interpolateColors milieu = valeur interpolée', () => {
    const out = interpolateColors('#000000', '#FFFFFF', 3)
    expect(out[1]).toEqual([128, 128, 128])
  })

  it('brightness extrêmes', () => {
    expect(brightness('#FFFFFF')).toBe(255)
    expect(brightness('#000000')).toBe(0)
  })

  it('adjust choisit le premier plan lisible', () => {
    expect(adjust([255, 255, 255])).toBe('#000')
    expect(adjust([0, 0, 0])).toBe('#fff')
  })

  it('randomHex retourne un format #RRGGBB valide', () => {
    for (let i = 0; i < 200; i++) {
      expect(randomHex()).toMatch(/^#[0-9A-F]{6}$/)
    }
  })
})
