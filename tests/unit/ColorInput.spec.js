/**
 * @vitest-environment happy-dom
 */
import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import ColorInput from '@/components/ColorInput.vue'

describe('ColorInput', () => {
  it('emits update only on a valid hex', async () => {
    const w = mount(ColorInput, { props: { modelValue: '#0EBEFF', label: 'De' } })
    await w.find('input.hex').setValue('#FF42B3')
    expect(w.emitted('update:modelValue').at(-1)).toEqual(['#FF42B3'])
  })
  it('does not emit on an invalid hex and marks invalid', async () => {
    const w = mount(ColorInput, { props: { modelValue: '#0EBEFF', label: 'De' } })
    await w.find('input.hex').setValue('nope')
    const last = w.emitted('update:modelValue')?.at(-1)
    expect(last).not.toEqual(['nope'])
    expect(w.find('input.hex').classes()).toContain('invalid')
  })
})
