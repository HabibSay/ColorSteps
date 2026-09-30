<script setup>
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import ControlsPanel from './ControlsPanel.vue'
import GradientPoster from './GradientPoster.vue'
import CopyToast from './CopyToast.vue'
import { interpolateColors, colorName as toHex, randomHex } from '../utils/color'
import { resolveShortcut } from '../composables/shortcuts'

const min = 3
const max = 17
const steps = ref(10)
const color1 = ref('#0EBEFF')
const color2 = ref('#FF42B3')
const active = ref(null)
const toastHex = ref('')
const toastVisible = ref(false)
let _toastTimer = null

const colors = computed(() => interpolateColors(color1.value, color2.value, steps.value))

function showToast(hex) {
  toastHex.value = hex
  toastVisible.value = true
  clearTimeout(_toastTimer)
  _toastTimer = setTimeout(() => { toastVisible.value = false }, 2000)
}
function copyIndex(i) {
  if (i == null || !colors.value[i]) return
  const hex = toHex(colors.value[i])
  window.api.copyText(hex)
  showToast(hex)
}
function onRandom(field) {
  const v = randomHex()
  if (field === 'color2') color2.value = v
  else color1.value = v
}
function selectBand(i) { active.value = i; copyIndex(i) }

function onKey(e) {
  const tag = e.target && e.target.tagName
  if (tag === 'INPUT' && e.key !== 'Escape') return
  const action = resolveShortcut(e.key)
  if (!action) return
  switch (action) {
    case 'next': active.value = Math.min((active.value ?? -1) + 1, colors.value.length - 1); break
    case 'prev': active.value = Math.max((active.value ?? 1) - 1, 0); break
    case 'open':
    case 'copy': copyIndex(active.value); break
    case 'close': active.value = null; break
  }
}

watch(colors, () => { active.value = null })
onMounted(() => window.addEventListener('keydown', onKey))
onUnmounted(() => { window.removeEventListener('keydown', onKey); clearTimeout(_toastTimer) })
</script>

<template>
  <div class="app-grid">
    <ControlsPanel
      v-model:color1="color1" v-model:color2="color2" v-model:steps="steps"
      :min="min" :max="max" @random="onRandom" />

    <GradientPoster :colors="colors" :active-index="active" @select="selectBand" />

    <CopyToast :hex="toastHex" :visible="toastVisible" />
  </div>
</template>

<style scoped>
.app-grid {
  flex: 1; display: grid; grid-template-columns: minmax(240px, 30%) 1fr;
  min-height: 0; min-width: 0;
}
</style>
