<script setup>
import GradientBand from './GradientBand.vue'
defineProps({ colors: { type: Array, required: true }, activeIndex: { type: Number, default: null }, format: { type: String, default: 'hex' }, locked: { type: Object, default: () => ({}) } })
const emit = defineEmits(['select', 'edit', 'toggle-lock'])
</script>

<template>
  <main class="poster">
    <GradientBand v-for="(c, i) in colors" :key="i" :color="c" :index="i"
                  :active="activeIndex === i" :format="format" :locked="!!locked[i]"
                  @select="emit('select', $event)" @edit="(idx, hex) => emit('edit', idx, hex)"
                  @toggle-lock="(idx) => emit('toggle-lock', idx)" />
  </main>
</template>

<style scoped>
.poster { display: flex; flex-direction: row; height: 100%; min-width: 0; min-height: 0;
  gap: 2px; background: var(--bg); }
</style>
