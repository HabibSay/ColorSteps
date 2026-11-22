<script setup>
import ColorInput from './ColorInput.vue'
import StepsSlider from './StepsSlider.vue'
defineProps({
  color1: String, color2: String, steps: Number, min: Number, max: Number,
  mode: String, easing: String, format: String,
  harmony: String, suggestions: { type: Array, default: () => [] }
})
const emit = defineEmits([
  'update:color1', 'update:color2', 'update:steps',
  'update:mode', 'update:easing', 'update:format',
  'update:harmony', 'apply-harmony', 'use-suggestion', 'random', 'open-export'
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

    <div class="options">
      <label class="field">
        <span class="label">Harmonie</span>
        <select class="sel" :value="harmony" @change="emit('update:harmony', $event.target.value)">
          <option value="complementary">Complémentaire</option>
          <option value="analogous">Analogue</option>
          <option value="triadic">Triadique</option>
          <option value="monochrome">Monochrome</option>
        </select>
      </label>
      <div class="harmony-actions">
        <button class="apply" @click="emit('apply-harmony')">Appliquer</button>
        <div class="swatches">
          <button v-for="s in suggestions" :key="s" class="chip" :style="{ background: s }"
                  :title="s" :aria-label="'Utiliser ' + s" @click="emit('use-suggestion', s)"></button>
        </div>
      </div>
    </div>

    <button class="export-btn" @click="emit('open-export')">Exporter…</button>
  </section>
</template>

<style scoped>
.controls { display: flex; flex-direction: column; gap: 24px; padding: 32px 24px; min-width: 0; }
.options { display: flex; flex-direction: column; gap: 14px; padding-top: 8px;
  border-top: 1px solid var(--border); }
.field { display: flex; flex-direction: column; gap: 6px; }
.harmony-actions { display: flex; align-items: center; gap: 12px; }
.apply { height: 40px; padding: 0 16px; border: none; border-radius: var(--r-md);
  background: var(--accent); color: #fff; font: 600 15px 'Inter Variable', sans-serif; cursor: pointer; }
.apply:hover { opacity: .9; }
.swatches { display: flex; gap: 8px; }
.chip { width: 32px; height: 32px; border-radius: var(--r-sm); border: 1px solid var(--border);
  cursor: pointer; padding: 0; }
.chip:hover { outline: 2px solid var(--accent); outline-offset: 1px; }
.export-btn { margin-top: auto; height: 44px; border: 1px solid var(--border); border-radius: var(--r-md);
  background: var(--bg-elev); color: var(--fg); font: 700 15px 'Inter Variable', sans-serif; cursor: pointer; }
.export-btn:hover { border-color: var(--accent); background: var(--accent); color: #fff; }
.sel { height: 40px; padding: 0 12px; border-radius: var(--r-md); border: 1px solid var(--border);
  background: var(--bg); color: var(--fg); font: 600 15px 'Inter Variable', sans-serif; cursor: pointer; }
.sel:focus-visible { border-color: var(--accent); box-shadow: 0 0 0 3px rgba(76,141,221,.35); outline: none; }
</style>
