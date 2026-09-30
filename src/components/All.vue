<script setup>
import { ref, computed, watch } from 'vue'
import ControlsPanel from './ControlsPanel.vue'
import GradientPoster from './GradientPoster.vue'
import ColorDetailOverlay from './ColorDetailOverlay.vue'
import { interpolateColors, randomHex } from '../utils/color'

const min = 3
const max = 17
const steps = ref(10)
const color1 = ref('#0EBEFF')
const color2 = ref('#FF42B3')
const shownIndex = ref(null)

const colors = computed(() => interpolateColors(color1.value, color2.value, steps.value))
const activeColor = computed(() => (shownIndex.value != null ? colors.value[shownIndex.value] : null))

function onRandom() { color1.value = randomHex(); color2.value = randomHex() }
function openColor(i) { shownIndex.value = i }
function closeDetail() { shownIndex.value = null }
function onCopied() { /* toast wired in Task 6 */ }

watch(colors, () => { shownIndex.value = null })
</script>

<template>
  <div class="app-grid">
    <ControlsPanel
      v-model:color1="color1" v-model:color2="color2" v-model:steps="steps"
      :min="min" :max="max" @random="onRandom" />

    <GradientPoster :colors="colors" :active-index="shownIndex" @select="openColor" />

    <ColorDetailOverlay :open="activeColor != null" :color="activeColor"
                        @close="closeDetail" @copied="onCopied" />
  </div>
</template>

<style scoped>
.app-grid { flex: 1; display: grid; grid-template-columns: minmax(260px, 32%) 1fr; min-height: 0; }
</style>
