<script setup>
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import ControlsPanel from './ControlsPanel.vue'
import GradientPoster from './GradientPoster.vue'
import ColorDetailOverlay from './ColorDetailOverlay.vue'
import CopyToast from './CopyToast.vue'
import { interpolateColors, colorName as toHex, randomHex } from '../utils/color'
import { resolveShortcut } from '../composables/shortcuts'

const min = 3
const max = 17
const steps = ref(10)
const color1 = ref('#0EBEFF')
const color2 = ref('#FF42B3')
const active = ref(null)      // index de la bande sélectionnée
const open = ref(false)       // détail ouvert
const toastHex = ref('')
const toastVisible = ref(false)
let _toastTimer = null

const colors = computed(() => interpolateColors(color1.value, color2.value, steps.value))
const activeColor = computed(() => (active.value != null ? colors.value[active.value] : null))

function showToast(hex) {
  toastHex.value = hex
  toastVisible.value = true
  clearTimeout(_toastTimer)
  _toastTimer = setTimeout(() => { toastVisible.value = false }, 2000)
}
function copyActive() {
  if (active.value != null) { const hex = toHex(colors.value[active.value]); window.api.copyText(hex); showToast(hex) }
}
function onRandom() { color1.value = randomHex(); color2.value = randomHex() }
function openColor(i) { active.value = i; open.value = true }
function closeDetail() { open.value = false }
function onCopied(hex) { showToast(hex) }

function onKey(e) {
  const tag = e.target && e.target.tagName
  if (tag === 'INPUT' && e.key !== 'Escape') return
  const action = resolveShortcut(e.key)
  if (!action) return
  switch (action) {
    case 'random': onRandom(); break
    case 'next': active.value = Math.min((active.value ?? -1) + 1, colors.value.length - 1); break
    case 'prev': active.value = Math.max((active.value ?? 1) - 1, 0); break
    case 'open': if (active.value != null) open.value = true; break
    case 'copy': copyActive(); break
    case 'close': closeDetail(); break
  }
}

watch(colors, () => { active.value = null; open.value = false })
onMounted(() => window.addEventListener('keydown', onKey))
onUnmounted(() => { window.removeEventListener('keydown', onKey); clearTimeout(_toastTimer) })
</script>

<template>
  <div class="app-grid">
    <ControlsPanel
      v-model:color1="color1" v-model:color2="color2" v-model:steps="steps"
      :min="min" :max="max" @random="onRandom" />

    <GradientPoster :colors="colors" :active-index="active" @select="openColor" />

    <ColorDetailOverlay :open="open && activeColor != null" :color="activeColor"
                        @close="closeDetail" @copied="onCopied" />

    <CopyToast :hex="toastHex" :visible="toastVisible" />
  </div>
</template>

<style scoped>
.app-grid { flex: 1; display: grid; grid-template-columns: minmax(260px, 32%) 1fr; min-height: 0; }
</style>
