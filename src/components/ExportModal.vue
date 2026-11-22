<script setup>
import { ref, computed, onMounted, onBeforeUnmount } from 'vue'
import { HugeiconsIcon } from '@hugeicons/vue'
import { Cancel01Icon, Copy01Icon } from '@hugeicons/core-free-icons'
import { toCss, toCssVars, toJson, toTailwind } from '@/utils/exporters'
import { exportPng } from '@/utils/exportPng'

const props = defineProps({
  open: Boolean,
  colors: { type: Array, default: () => [] },
  format: { type: String, default: 'hex' },
  meta: { type: Object, default: () => ({}) }
})
const emit = defineEmits(['close', 'copied'])
const kinds = ['CSS', 'Variables', 'JSON', 'Tailwind']
const kind = ref('CSS')

const code = computed(() => {
  const c = props.colors || []
  switch (kind.value) {
    case 'CSS': return toCss(c, props.format)
    case 'Variables': return toCssVars(c, props.format)
    case 'JSON': return toJson(c, props.meta)
    case 'Tailwind': return toTailwind(c)
    default: return ''
  }
})

async function copy() { await window.api.copyText(code.value); emit('copied', kind.value) }
function downloadPng() { exportPng(props.colors) }
function onKey(e) { if (e.key === 'Escape') emit('close') }
onMounted(() => window.addEventListener('keydown', onKey))
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
</script>

<template>
  <Transition name="fade">
    <div v-if="open" class="scrim" @click.self="emit('close')">
      <div class="card" role="dialog" aria-modal="true" aria-label="Export">
        <button class="close" aria-label="Fermer" @click="emit('close')">
          <HugeiconsIcon :icon="Cancel01Icon" :size="20" color="currentColor" />
        </button>
        <h2 class="display title">Export</h2>
        <div class="tabs" role="tablist">
          <button v-for="k in kinds" :key="k" class="tab" :class="{ on: kind === k }"
                  role="tab" :aria-selected="kind === k" @click="kind = k">{{ k }}</button>
        </div>
        <pre class="code">{{ code }}</pre>
        <div class="actions">
          <button class="btn primary" @click="copy">
            <span>Copier</span><HugeiconsIcon :icon="Copy01Icon" :size="18" color="currentColor" />
          </button>
          <button class="btn" @click="downloadPng">Télécharger PNG</button>
        </div>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.scrim { position: fixed; inset: 0; z-index: 45; background: rgba(0,0,0,.55);
  display: flex; align-items: center; justify-content: center; padding: 24px; }
.card { position: relative; width: min(560px, 92vw); max-height: 86vh; display: flex;
  flex-direction: column; background: var(--bg-elev); color: var(--fg);
  border: 1px solid var(--border); border-radius: var(--r-lg); padding: 28px;
  box-shadow: 0 20px 60px rgba(0,0,0,.5); }
.title { margin: 0 0 16px; font-size: 24px; }
.close { position: absolute; top: 16px; right: 16px; border: none; background: transparent;
  color: var(--fg-muted); cursor: pointer; }
.close:hover { color: var(--fg); }
.tabs { display: flex; gap: 6px; margin-bottom: 14px; flex-wrap: wrap; }
.tab { padding: 7px 14px; border: 1px solid var(--border); border-radius: var(--r-md);
  background: var(--bg); color: var(--fg-muted); font: 600 13px 'Inter Variable', sans-serif; cursor: pointer; }
.tab.on { background: var(--accent); color: #fff; border-color: var(--accent); }
.code { flex: 1; overflow: auto; margin: 0; padding: 16px; background: var(--bg);
  border: 1px solid var(--border); border-radius: var(--r-md); color: var(--fg);
  font: 500 13px/1.5 ui-monospace, 'SF Mono', Menlo, monospace; white-space: pre; min-height: 160px; }
.actions { display: flex; gap: 12px; margin-top: 16px; }
.btn { display: inline-flex; align-items: center; gap: 8px; padding: 10px 18px; border-radius: var(--r-md);
  border: 1px solid var(--border); background: var(--bg); color: var(--fg);
  font: 600 14px 'Inter Variable', sans-serif; cursor: pointer; }
.btn:hover { border-color: var(--accent); }
.btn.primary { background: var(--accent); color: #fff; border-color: var(--accent); }
.btn.primary:hover { opacity: .92; }
.fade-enter-active, .fade-leave-active { transition: opacity var(--dur) var(--ease); }
.fade-enter-from, .fade-leave-to { opacity: 0; }
</style>
