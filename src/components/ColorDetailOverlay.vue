<script setup>
import { computed } from 'vue'
import { colorName, adjust } from '@/utils/color'
import { HugeiconsIcon } from '@hugeicons/vue'
import { Copy01Icon, Cancel01Icon } from '@hugeicons/core-free-icons'
const props = defineProps({ open: Boolean, color: Array })
const emit = defineEmits(['close', 'copied'])
const hex = computed(() => (props.color ? colorName(props.color) : ''))
const style = computed(() => props.color
  ? { background: `rgb(${props.color})`, color: adjust(props.color) } : {})
async function copy() { await window.api.copyText(hex.value); emit('copied', hex.value) }
function onKeydown(e) { if (e.key === 'Escape') emit('close') }
</script>

<template>
  <Transition name="zoom">
    <div v-if="open" class="overlay" :style="style" tabindex="0"
         role="dialog" aria-modal="true" :aria-label="hex"
         @keydown="onKeydown" @click.self="emit('close')">
      <button class="close-btn" title="Fermer" aria-label="Fermer" @click="emit('close')">
        <HugeiconsIcon :icon="Cancel01Icon" :size="28" color="currentColor" />
      </button>
      <div class="center">
        <div class="hex display">{{ hex }}</div>
        <button class="copy-btn" @click="copy">
          <span>Copier</span><HugeiconsIcon :icon="Copy01Icon" :size="22" color="currentColor" />
        </button>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.overlay { position: fixed; inset: 0; z-index: 20; display: flex;
  align-items: center; justify-content: center; }
.close-btn { position: absolute; top: 20px; right: 24px; border: none; background: transparent;
  color: inherit; cursor: pointer; }
.center { text-align: center; }
.hex { font-size: clamp(64px, 12vw, 160px); line-height: 1; user-select: all; }
.copy-btn { display: inline-flex; align-items: center; gap: 10px; margin-top: 32px;
  padding: 12px 22px; border: none; border-radius: var(--r-lg); background: rgba(0,0,0,.15);
  color: inherit; font: 600 18px 'Inter Variable', sans-serif; cursor: pointer; }
.copy-btn:hover { opacity: .88; }
.zoom-enter-active, .zoom-leave-active { transition: opacity var(--dur) var(--ease), transform var(--dur) var(--ease); }
.zoom-enter-from, .zoom-leave-to { opacity: 0; transform: scale(.9); }
</style>
