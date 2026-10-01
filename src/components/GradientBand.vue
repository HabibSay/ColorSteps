<script setup>
import { computed } from 'vue'
import { formatColor, adjust } from '@/utils/color'
const props = defineProps({ color: Array, index: Number, active: Boolean, format: { type: String, default: 'hex' } })
const emit = defineEmits(['select'])
const text = computed(() => formatColor(props.color, props.format))
const style = computed(() => ({ background: `rgb(${props.color})`, color: adjust(props.color) }))
</script>

<template>
  <div class="band" :class="{ active }" role="button" tabindex="0" :style="style"
       :aria-label="'Copier ' + text" :title="'Copier ' + text"
       @click="emit('select', index)" @keydown.enter="emit('select', index)">
    <span class="band-no display">{{ String(index + 1).padStart(2, '0') }}</span>
    <span class="band-hex display">{{ text }}</span>
  </div>
</template>

<style scoped>
.band { flex: 1 1 0; min-width: 0; overflow: hidden; display: flex; flex-direction: column;
  align-items: center; justify-content: space-between; padding: 16px 4px; cursor: pointer;
  border: none; transition: transform var(--dur) var(--ease), box-shadow var(--dur) var(--ease); }
.band:hover { transform: translateY(-2px); }
.band:focus-visible { outline: 3px solid var(--accent); outline-offset: -4px; }
.band.active { box-shadow: inset 0 0 0 3px var(--accent); }
.band-no { font-size: clamp(14px, 1.6vw, 26px); opacity: .9; line-height: 1; }
.band-hex { writing-mode: vertical-rl; font-size: clamp(11px, 1vw, 14px);
  letter-spacing: .02em; white-space: nowrap; }
</style>
