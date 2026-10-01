<script setup>
import ColorInput from './ColorInput.vue'
import StepsSlider from './StepsSlider.vue'
defineProps({
  color1: String, color2: String, steps: Number, min: Number, max: Number,
  mode: String, easing: String, format: String
})
const emit = defineEmits([
  'update:color1', 'update:color2', 'update:steps',
  'update:mode', 'update:easing', 'update:format', 'random'
])
</script>

<template>
  <section class="controls">
    <ColorInput label="De" :modelValue="color1"
                @update:modelValue="emit('update:color1', $event)" @random="emit('random', 'color1')" />
    <StepsSlider :modelValue="steps" :min="min" :max="max"
                 @update:modelValue="emit('update:steps', $event)" />
    <ColorInput label="Vers" :modelValue="color2"
                @update:modelValue="emit('update:color2', $event)" @random="emit('random', 'color2')" />

    <div class="options">
      <label class="field">
        <span class="label">Interpolation</span>
        <select class="sel" :value="mode" @change="emit('update:mode', $event.target.value)">
          <option value="oklab">OKLab</option>
          <option value="hsl">HSL</option>
          <option value="rgb">RVB</option>
        </select>
      </label>
      <label class="field">
        <span class="label">Courbe</span>
        <select class="sel" :value="easing" @change="emit('update:easing', $event.target.value)">
          <option value="linear">Linéaire</option>
          <option value="ease-in">Ease-in</option>
          <option value="ease-out">Ease-out</option>
          <option value="ease-in-out">Ease-in-out</option>
        </select>
      </label>
      <label class="field">
        <span class="label">Format</span>
        <select class="sel" :value="format" @change="emit('update:format', $event.target.value)">
          <option value="hex">Hex</option>
          <option value="rgb">RGB</option>
          <option value="hsl">HSL</option>
        </select>
      </label>
    </div>
  </section>
</template>

<style scoped>
.controls { display: flex; flex-direction: column; gap: 24px; padding: 32px 24px; height: 100%;
  min-width: 0; overflow-x: hidden; overflow-y: auto; background: var(--bg);
  scrollbar-width: thin; scrollbar-color: var(--border) transparent; }
.controls::-webkit-scrollbar { width: 10px; }
.controls::-webkit-scrollbar-track { background: transparent; }
.controls::-webkit-scrollbar-thumb { background: var(--border); border-radius: 999px;
  border: 3px solid transparent; background-clip: content-box; }
.controls::-webkit-scrollbar-thumb:hover { background: #3a3f4d; background-clip: content-box; }
.options { display: flex; flex-direction: column; gap: 14px; padding-top: 8px;
  border-top: 1px solid var(--border); }
.field { display: flex; flex-direction: column; gap: 6px; }
.sel { height: 40px; padding: 0 12px; border-radius: var(--r-md); border: 1px solid var(--border);
  background: var(--bg); color: var(--fg); font: 600 15px 'Inter Variable', sans-serif; cursor: pointer; }
.sel:focus-visible { border-color: var(--accent); box-shadow: 0 0 0 3px rgba(76,141,221,.35); outline: none; }
</style>
