<script setup>
import { ref, computed, watch, onMounted, onUnmounted } from 'vue'
import TitleBar from './TitleBar.vue'
import ControlsPanel from './ControlsPanel.vue'
import GradientPoster from './GradientPoster.vue'
import CopyToast from './CopyToast.vue'
import ShortcutsHelp from './ShortcutsHelp.vue'
import ExportModal from './ExportModal.vue'
import { interpolateColors, formatColor, randomHex, harmonize, applyOverrides, colorName } from '../utils/color'
import { resolveShortcut } from '../composables/shortcuts'

const min = 3
const max = 17
const steps = ref(10)
const color1 = ref('#0EBEFF')
const color2 = ref('#FF42B3')
const active = ref(null)
const toastText = ref('')
const toastVisible = ref(false)
const controlsOpen = ref(true)
const helpOpen = ref(false)
const mode = ref('oklab')
const easing = ref('linear')
const format = ref('hex')
const harmony = ref('complementary')
const overrides = ref({})
const locked = ref({})
const exportOpen = ref(false)
let _toastTimer = null

const baseColors = computed(() => interpolateColors(color1.value, color2.value, steps.value, { mode: mode.value, easing: easing.value }))
const colors = computed(() => applyOverrides(baseColors.value, overrides.value, locked.value))
const suggestions = computed(() => harmonize(color1.value, harmony.value))

function applyHarmony() {
  const s = suggestions.value
  if (s.length) color2.value = s[0]
}
function useSuggestion(hex) { color2.value = hex }

function onEdit(index, hex) {
  overrides.value = { ...overrides.value, [index]: hex }
  locked.value = { ...locked.value, [index]: true }
}
function onToggleLock(index) {
  const l = { ...locked.value }
  const o = { ...overrides.value }
  if (l[index]) { l[index] = false; delete o[index] }
  else { o[index] = colorName(baseColors.value[index]); l[index] = true }
  locked.value = l
  overrides.value = o
}

function showToast(text) {
  toastText.value = text
  toastVisible.value = true
  clearTimeout(_toastTimer)
  _toastTimer = setTimeout(() => { toastVisible.value = false }, 2000)
}
function copyIndex(i) {
  if (i == null || !colors.value[i]) return
  const value = formatColor(colors.value[i], format.value)
  window.api.copyText(value)
  showToast(value)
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
  if (helpOpen.value && action !== 'help' && action !== 'close') return
  switch (action) {
    case 'help': helpOpen.value = !helpOpen.value; break
    case 'next': active.value = Math.min((active.value ?? -1) + 1, colors.value.length - 1); break
    case 'prev': active.value = Math.max((active.value ?? 1) - 1, 0); break
    case 'open':
    case 'copy': copyIndex(active.value); break
    case 'close': if (helpOpen.value) helpOpen.value = false; else active.value = null; break
  }
}

watch(steps, () => { overrides.value = {}; locked.value = {}; active.value = null })
onMounted(() => window.addEventListener('keydown', onKey))
onUnmounted(() => { window.removeEventListener('keydown', onKey); clearTimeout(_toastTimer) })
</script>

<template>
  <div class="app">
    <TitleBar @toggle-controls="controlsOpen = !controlsOpen" @help="helpOpen = !helpOpen" />

    <div class="app-grid" :class="controlsOpen ? 'drawer-open' : 'collapsed'">
      <div class="controls-wrap">
        <ControlsPanel
          v-model:color1="color1" v-model:color2="color2" v-model:steps="steps"
          v-model:mode="mode" v-model:easing="easing" v-model:format="format"
          v-model:harmony="harmony" :suggestions="suggestions"
          @apply-harmony="applyHarmony" @use-suggestion="useSuggestion"
          @open-export="exportOpen = true"
          :min="min" :max="max" @random="onRandom" />
      </div>

      <GradientPoster :colors="colors" :active-index="active" :format="format" :locked="locked"
                      @select="selectBand" @edit="onEdit" @toggle-lock="onToggleLock" />
    </div>

    <CopyToast :text="toastText" :visible="toastVisible" />
    <ShortcutsHelp :open="helpOpen" @close="helpOpen = false" />
    <ExportModal :open="exportOpen" :colors="colors" :format="format"
                 :meta="{ from: color1, to: color2, mode, easing }"
                 @close="exportOpen = false" @copied="(k) => showToast('Copié · ' + k)" />
  </div>
</template>

<style scoped>
.app { display: flex; flex-direction: column; height: 100vh; background: var(--bg); }
.app-grid {
  flex: 1; display: grid; grid-template-columns: minmax(240px, 30%) 1fr;
  grid-template-rows: minmax(0, 1fr);
  min-height: 0; min-width: 0; overflow: hidden;
  transition: grid-template-columns var(--dur) var(--ease);
}
.controls-wrap {
  min-width: 0; min-height: 0; overflow-x: hidden; overflow-y: auto;
  background: var(--bg);
  scrollbar-width: thin; scrollbar-color: var(--border) transparent;
}
.controls-wrap::-webkit-scrollbar { width: 10px; }
.controls-wrap::-webkit-scrollbar-track { background: transparent; }
.controls-wrap::-webkit-scrollbar-thumb { background: var(--border); border-radius: 999px;
  border: 3px solid transparent; background-clip: content-box; }
.controls-wrap::-webkit-scrollbar-thumb:hover { background: #3a3f4d; background-clip: content-box; }
.app-grid.collapsed { grid-template-columns: minmax(0, 0%) 1fr; }

@media (max-width: 820px) {
  .app-grid, .app-grid.collapsed { grid-template-columns: 1fr; transition: none; }
  .controls-wrap {
    position: fixed; top: 40px; left: 0; bottom: 0; width: min(320px, 82%);
    z-index: 30; background: var(--bg); border-right: 1px solid var(--border);
    transform: translateX(-100%); transition: transform var(--dur) var(--ease);
  }
  .app-grid.drawer-open .controls-wrap { transform: translateX(0); }
}
</style>
