<script setup>
import { ref, computed, watch } from 'vue'
import ControlsPanel from './ControlsPanel.vue'
import GradientPoster from './GradientPoster.vue'
import Notification from './Notification.vue'
import { interpolateColors, colorName as toHex, adjust as fgFor, randomHex } from '../utils/color'

const min = 3
const max = 17
const steps = ref(10)
const color1 = ref('#0EBEFF')
const color2 = ref('#FF42B3')
const shownIndex = ref(null)
const closingIndex = ref(null)
const copiedIndex = ref(null)
let _closeTimer = null
let _copyTimer = null

const colors = computed(() => interpolateColors(color1.value, color2.value, steps.value))

function onRandom() { color1.value = randomHex(); color2.value = randomHex() }
function colorName(c) { return toHex(c) }
function setStyles(c) { return `background: rgb(${c}); color: ${fgFor(c)}` }
function openColor(i) { shownIndex.value = i; closingIndex.value = null }
function closeColor() {
  shownIndex.value = null
  copiedIndex.value = null
}
function copyColor(c, i) {
  window.api.copyText(toHex(c))
  copiedIndex.value = i
  clearTimeout(_copyTimer)
  _copyTimer = setTimeout(() => { copiedIndex.value = null }, 2000)
}

watch(colors, () => { shownIndex.value = null; closingIndex.value = null; copiedIndex.value = null })
</script>

<template>
  <div class="app-grid">
    <ControlsPanel
      v-model:color1="color1" v-model:color2="color2" v-model:steps="steps"
      :min="min" :max="max" @random="onRandom" />

    <GradientPoster :colors="colors" :active-index="shownIndex" @select="openColor" />

    <div v-if="shownIndex !== null && colors[shownIndex]" class="detail"
         :style="setStyles(colors[shownIndex])">
      <Notification :hide="copiedIndex !== shownIndex" :titleCode="colorName(colors[shownIndex])"
                    :iconColor="colorName(colors[shownIndex])" />
      <button class="detail-close" title="Fermer" @click="closeColor">✕</button>
      <p class="detail-hex display">{{ colorName(colors[shownIndex]) }}</p>
      <button class="detail-copy" @click="copyColor(colors[shownIndex], shownIndex)">Copier</button>
    </div>
  </div>
</template>

<style scoped>
.app-grid { flex: 1; display: grid; grid-template-columns: minmax(260px, 32%) 1fr; min-height: 0; }
.detail { position: fixed; inset: 0; z-index: 10; display: flex; flex-direction: column;
  align-items: center; justify-content: center; }
.detail-close { position: absolute; top: 20px; right: 24px; border: none; background: transparent;
  color: inherit; font-size: 32px; cursor: pointer; }
.detail-hex { font-size: clamp(64px, 12vw, 160px); line-height: 1; user-select: all; }
.detail-copy { margin-top: 32px; padding: 12px 24px; border: none; border-radius: var(--r-lg);
  background: rgba(0,0,0,.15); color: inherit; font: 600 18px 'Inter Variable', sans-serif; cursor: pointer; }
.detail-copy:hover { opacity: .88; }
</style>
