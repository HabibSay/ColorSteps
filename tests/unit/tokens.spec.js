/**
 * @vitest-environment node
 */
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'

describe('tokens.css', () => {
  it('exposes the editorial palette tokens', () => {
    const css = readFileSync(new URL('../../src/styles/tokens.css', import.meta.url), 'utf8')
    for (const t of ['--bg', '--bg-elev', '--fg', '--fg-muted', '--border', '--accent']) {
      expect(css).toContain(t)
    }
  })
})
