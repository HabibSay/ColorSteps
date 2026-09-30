<script setup>
import { computed } from 'vue'
import { colorName, adjust } from '@/utils/color'
const props = defineProps({ color: Array, index: Number, active: Boolean })
const emit = defineEmits(['select'])
const hex = computed(() => colorName(props.color))
const style = computed(() => ({ background: `rgb(${props.color})`, color: adjust(props.color) }))
</script>

<template>
  <div class="band" :class="{ active }" role="button" tabindex="0" :style="style"
       :aria-label="hex" @click="emit('select', index)" @keydown.enter="emit('select', index)">
    <span class="band-no display">{{ String(index + 1).padStart(2, '0') }}</span>
    <span class="band-hex display">{{ hex }}</span>
  </div>
</template>

<style scoped>
.band { flex: 1; min-width: 0; display: flex; flex-direction: column;
  justify-content: space-between; padding: 24px 16px; cursor: pointer; border: none;
  transition: transform var(--dur) var(--ease); }
.band:hover { transform: translateY(-2px); }
.band:focus-visible { outline: 3px solid var(--accent); outline-offset: -6px; }
.band.active { box-shadow: inset 0 0 0 3px rgba(0,0,0,.2); }
.band-no { font-size: clamp(28px, 3vw, 44px); opacity: .85; }
.band-hex { font-size: clamp(14px, 1.4vw, 20px); }
</style>
