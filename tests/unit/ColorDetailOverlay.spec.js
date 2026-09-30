/**
 * @vitest-environment happy-dom
 */
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'
import ColorDetailOverlay from '@/components/ColorDetailOverlay.vue'

beforeEach(() => { window.api = { copyText: vi.fn().mockResolvedValue(undefined) } })

describe('ColorDetailOverlay', () => {
  it('copies the hex and emits copied on click', async () => {
    const w = mount(ColorDetailOverlay, { props: { open: true, color: [255, 66, 179] } })
    await w.find('.copy-btn').trigger('click')
    expect(window.api.copyText).toHaveBeenCalledWith('#FF42B3')
    expect(w.emitted('copied')[0]).toEqual(['#FF42B3'])
  })
  it('emits close on Escape', async () => {
    const w = mount(ColorDetailOverlay, { props: { open: true, color: [0, 0, 0] } })
    w.find('.overlay').element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    await w.vm.$nextTick()
    expect(w.emitted('close')).toBeTruthy()
  })
  it('emits close on backdrop click', async () => {
    const w = mount(ColorDetailOverlay, { props: { open: true, color: [0, 0, 0] } })
    await w.find('.overlay').trigger('click')
    expect(w.emitted('close')).toBeTruthy()
  })
})
