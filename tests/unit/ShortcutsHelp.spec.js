/**
 * @vitest-environment happy-dom
 */
import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import ShortcutsHelp from '@/components/ShortcutsHelp.vue'

describe('ShortcutsHelp', () => {
  it('renders the shortcut rows when open', () => {
    const w = mount(ShortcutsHelp, { props: { open: true } })
    expect(w.findAll('li').length).toBeGreaterThanOrEqual(4)
    expect(w.find('[role="dialog"]').exists()).toBe(true)
  })
  it('does not render when closed', () => {
    const w = mount(ShortcutsHelp, { props: { open: false } })
    expect(w.find('[role="dialog"]').exists()).toBe(false)
  })
  it('emits close on Escape', async () => {
    const w = mount(ShortcutsHelp, { props: { open: true } })
    w.find('.card').element.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape' }))
    await w.vm.$nextTick()
    expect(w.emitted('close')).toBeTruthy()
  })
  it('emits close on backdrop click', async () => {
    const w = mount(ShortcutsHelp, { props: { open: true } })
    await w.find('.scrim').trigger('click')
    expect(w.emitted('close')).toBeTruthy()
  })
})
