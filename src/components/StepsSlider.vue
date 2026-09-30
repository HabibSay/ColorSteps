<script setup>
const props = defineProps({ modelValue: Number, min: Number, max: Number })
const emit = defineEmits(['update:modelValue'])
</script>

<template>
  <div class="steps">
    <div class="top">
      <span class="label">Étapes</span>
      <span class="display value">{{ modelValue }}</span>
    </div>
    <input class="range" type="range" :min="min" :max="max" :value="modelValue"
           aria-label="Nombre d'étapes"
           @input="emit('update:modelValue', Number($event.target.value))">
  </div>
</template>

<style scoped>
.steps { display: flex; flex-direction: column; gap: 12px; margin: 8px 0; }
.top { display: flex; align-items: baseline; justify-content: space-between; }
.value { font-size: 44px; line-height: 1; }
.range { -webkit-appearance: none; appearance: none; height: 6px; border-radius: 999px;
  background: var(--border); outline: none; }
.range::-webkit-slider-thumb { -webkit-appearance: none; width: 20px; height: 20px;
  border-radius: 50%; background: var(--accent); border: 3px solid var(--bg); cursor: pointer; }
.range::-moz-range-thumb { width: 20px; height: 20px; border-radius: 50%;
  background: var(--accent); border: 3px solid var(--bg); cursor: pointer; }
.range:focus-visible::-webkit-slider-thumb { box-shadow: 0 0 0 3px rgba(76,141,221,.35); }
</style>
