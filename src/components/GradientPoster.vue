<script setup>
import GradientBand from './GradientBand.vue'
defineProps({ colors: { type: Array, required: true }, activeIndex: { type: Number, default: null } })
const emit = defineEmits(['select'])
</script>

<template>
  <main class="poster">
    <GradientBand v-for="(c, i) in colors" :key="i" :color="c" :index="i"
                  :active="activeIndex === i" @select="emit('select', $event)" />
  </main>
</template>

<style scoped>
.poster { display: flex; flex-direction: row; height: 100%; min-width: 0;
  gap: 2px; background: var(--bg); }
</style>
