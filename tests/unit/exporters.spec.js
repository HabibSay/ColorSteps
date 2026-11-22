/**
 * @vitest-environment node
 */
import { describe, it, expect } from 'vitest'
import { toCss, toCssVars, toJson, toTailwind } from '@/utils/exporters'

const colors = [[0, 0, 0], [255, 255, 255]]

describe('exporters', () => {
  it('toCss builds a linear-gradient with all stops', () => {
    const css = toCss(colors)
    expect(css).toContain('linear-gradient(90deg')
    expect(css).toContain('#000000')
    expect(css).toContain('#FFFFFF')
  })
  it('toCssVars lists numbered steps', () => {
    const v = toCssVars(colors)
    expect(v).toContain('--step-1: #000000;')
    expect(v).toContain('--step-2: #FFFFFF;')
  })
  it('toJson is valid and carries meta', () => {
    const j = JSON.parse(toJson(colors, { from: '#000000', to: '#FFFFFF', mode: 'oklab', easing: 'linear' }))
    expect(j.steps).toBe(2)
    expect(j.colors).toEqual(['#000000', '#FFFFFF'])
    expect(j.mode).toBe('oklab')
  })
  it('toTailwind exposes a gradient color map', () => {
    const t = toTailwind(colors)
    expect(t).toContain('gradient: {')
    expect(t).toContain("'1': '#000000'")
  })
})
