/**
 * @vitest-environment node
 */
import { describe, it, expect } from 'vitest'
import { resolveShortcut } from '@/composables/shortcuts'

describe('shortcuts', () => {
  it('maps keys to actions', () => {
    expect(resolveShortcut('r')).toBe('random')
    expect(resolveShortcut('c')).toBe('copy')
    expect(resolveShortcut('ArrowRight')).toBe('next')
    expect(resolveShortcut('ArrowLeft')).toBe('prev')
    expect(resolveShortcut('Enter')).toBe('open')
    expect(resolveShortcut('Escape')).toBe('close')
    expect(resolveShortcut('?')).toBe('help')
    expect(resolveShortcut('x')).toBe(null)
  })
})
