<script setup>
import ColorInput from './ColorInput.vue'
import StepsSlider from './StepsSlider.vue'
defineProps({ color1: String, color2: String, steps: Number, min: Number, max: Number })
const emit = defineEmits(['update:color1', 'update:color2', 'update:steps', 'random'])
</script>

<template>
  <section class="controls">
    <ColorInput label="De" :modelValue="color1"
                @update:modelValue="emit('update:color1', $event)" @random="emit('random', 'color1')" />
    <StepsSlider :modelValue="steps" :min="min" :max="max"
                 @update:modelValue="emit('update:steps', $event)" />
    <ColorInput label="Vers" :modelValue="color2"
                @update:modelValue="emit('update:color2', $event)" @random="emit('random', 'color2')" />
  </section>
</template>

<style scoped>
.controls { display: flex; flex-direction: column; gap: 24px; padding: 32px 24px; height: 100%;
  min-width: 0; overflow: hidden; background: var(--bg); }
</style>
