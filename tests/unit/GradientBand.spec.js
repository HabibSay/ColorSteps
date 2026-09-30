/**
 * @vitest-environment happy-dom
 */
import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import GradientBand from '@/components/GradientBand.vue'

describe('GradientBand', () => {
  it('exposes the hex as aria-label and uppercase display', () => {
    const w = mount(GradientBand, { props: { color: [14, 190, 255], index: 0 } })
    expect(w.attributes('aria-label')).toBe('Copier #0EBEFF')
    expect(w.find('.band-hex').text()).toBe('#0EBEFF')
  })
  it('emits select with its index on click', async () => {
    const w = mount(GradientBand, { props: { color: [14, 190, 255], index: 3 } })
    await w.trigger('click')
    expect(w.emitted('select')[0]).toEqual([3])
  })
})
