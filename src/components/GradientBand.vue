<script setup>
import { computed, ref } from 'vue'
import { formatColor, colorName, adjust } from '@/utils/color'
import { HugeiconsIcon } from '@hugeicons/vue'
import { Edit01Icon, LockIcon } from '@hugeicons/core-free-icons'
const props = defineProps({
  color: Array, index: Number, active: Boolean,
  format: { type: String, default: 'hex' }, locked: Boolean
})
const emit = defineEmits(['select', 'edit', 'toggle-lock'])
const text = computed(() => formatColor(props.color, props.format))
const style = computed(() => ({ background: `rgb(${props.color})`, color: adjust(props.color) }))
const currentHex = computed(() => colorName(props.color).toLowerCase())
const colorInput = ref(null)
function openEditor() { if (colorInput.value) colorInput.value.click() }
function onEdit(e) { emit('edit', props.index, e.target.value.toUpperCase()) }
</script>

<template>
  <div class="band" :class="{ active, locked }" role="button" tabindex="0" :style="style"
       :aria-label="'Copier ' + text" :title="'Copier ' + text"
       @click="emit('select', index)" @keydown.enter="emit('select', index)">
    <div class="band-top">
      <span class="band-no display">{{ String(index + 1).padStart(2, '0') }}</span>
      <span v-if="locked" class="lock-badge" title="Étape verrouillée" aria-label="Verrouillée">
        <HugeiconsIcon :icon="LockIcon" :size="14" color="currentColor" />
      </span>
    </div>

    <div class="tools">
      <button class="tool" title="Éditer la couleur" aria-label="Éditer" @click.stop="openEditor">
        <HugeiconsIcon :icon="Edit01Icon" :size="16" color="currentColor" />
      </button>
      <button class="tool" :class="{ on: locked }"
              :title="locked ? 'Déverrouiller' : 'Verrouiller'"
              :aria-label="locked ? 'Déverrouiller' : 'Verrouiller'"
              @click.stop="emit('toggle-lock', index)">
        <HugeiconsIcon :icon="LockIcon" :size="16" color="currentColor" />
      </button>
      <input ref="colorInput" class="hidden-color" type="color" :value="currentHex"
             aria-hidden="true" tabindex="-1" @input="onEdit">
    </div>

    <span class="band-hex display">{{ text }}</span>
  </div>
</template>

<style scoped>
.band { position: relative; flex: 1 1 0; min-width: 0; overflow: hidden; display: flex;
  flex-direction: column; align-items: center; justify-content: space-between; padding: 16px;
  cursor: pointer; border: none; transition: transform var(--dur) var(--ease), box-shadow var(--dur) var(--ease); }
.band:hover { transform: translateY(-2px); }
.band:focus-visible { outline: 3px solid var(--accent); outline-offset: -4px; }
.band.active { box-shadow: inset 0 0 0 3px var(--accent); }
.band-top { display: flex; align-items: center; gap: 6px; }
.band-no { font-size: clamp(14px, 1.6vw, 26px); opacity: .9; line-height: 1; }
.lock-badge { opacity: .9; display: inline-flex; }
.band-hex { writing-mode: vertical-rl; font-size: clamp(11px, 1vw, 14px); letter-spacing: .02em; white-space: nowrap; }
.tools { position: absolute; top: 8px; right: 8px; display: flex; gap: 4px; opacity: 0;
  transition: opacity var(--dur) var(--ease); }
.band:hover .tools, .band:focus-within .tools { opacity: 1; }
.tool { display: inline-flex; align-items: center; justify-content: center; width: 28px; height: 28px;
  border: none; border-radius: var(--r-sm); background: rgba(0,0,0,.28); color: inherit; cursor: pointer; }
.tool:hover { background: rgba(0,0,0,.5); }
.tool.on { background: var(--accent); color: #fff; }
.hidden-color { position: absolute; width: 0; height: 0; opacity: 0; pointer-events: none; border: 0; padding: 0; }
</style>
