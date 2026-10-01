<script setup>
import { ref, watch } from 'vue'
import { HugeiconsIcon } from '@hugeicons/vue'
import { ShuffleIcon, PipetteIcon } from '@hugeicons/core-free-icons'
import { cssColorToHex } from '../utils/domColor'
import { isEyeDropperSupported, pickColor } from '../utils/eyedropper'

const props = defineProps({ modelValue: String, label: String })
const emit = defineEmits(['update:modelValue', 'random'])
const local = ref(props.modelValue)
const invalid = ref(false)
const canPick = isEyeDropperSupported()

async function doPick() {
  const hex = await pickColor()
  if (hex) { local.value = hex; invalid.value = false; emit('update:modelValue', cssColorToHex(hex) || hex) }
}

// Ne recouvre le texte que si la valeur parente diffère de ce qui est saisi
// (évite d'écraser la frappe en cours, tout en propageant le « aléatoire »).
watch(() => props.modelValue, (v) => {
  if (cssColorToHex(local.value) !== v) local.value = v
})
function onInput(e) {
  const v = e.target.value
  local.value = v
  const hex = cssColorToHex(v)
  invalid.value = !hex
  if (hex) emit('update:modelValue', hex)
}
</script>

<template>
  <div class="color-input">
    <span class="label">{{ label }}</span>
    <div class="row">
      <input class="swatch" type="color"
             :value="(modelValue || '').toLowerCase()"
             @input="onInput($event)" :aria-label="label + ' color picker'">
      <input class="hex" :class="{ invalid }" :value="local" maxlength="18"
             @input="onInput($event)" spellcheck="false" :aria-label="label + ' couleur'">
      <button class="dice" title="Aléatoire" @click="emit('random')">
        <HugeiconsIcon :icon="ShuffleIcon" :size="18" color="currentColor" />
      </button>
      <button v-if="canPick" class="dice" title="Pipette" aria-label="Pipette" @click="doPick">
        <HugeiconsIcon :icon="PipetteIcon" :size="18" color="currentColor" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.color-input { display: flex; flex-direction: column; gap: 8px; min-width: 0; }
.row { display: flex; align-items: center; gap: 8px; min-width: 0; }
.swatch { flex: 0 0 44px; width: 44px; height: 44px; padding: 0; border: 1px solid var(--border);
  border-radius: var(--r-md); background: none; cursor: pointer; }
.swatch::-webkit-color-swatch-wrapper { padding: 4px; }
.swatch::-webkit-color-swatch { border: none; border-radius: calc(var(--r-md) - 4px); }
.hex {
  flex: 1 1 auto; min-width: 0; height: 44px; padding: 0 12px; border-radius: var(--r-md);
  border: 1px solid var(--border); background: var(--bg); color: var(--fg);
  font: 600 16px 'Inter Variable', sans-serif; text-transform: uppercase; outline: none;
}
.hex:focus-visible { border-color: var(--accent); box-shadow: 0 0 0 3px rgba(76,141,221,.35); }
.hex.invalid { border-color: #C91F37; }
.dice { width: 44px; height: 44px; border-radius: var(--r-md); border: 1px solid var(--border);
  background: var(--bg-elev); color: var(--fg); cursor: pointer; display: inline-flex;
  align-items: center; justify-content: center; }
.dice:hover { background: var(--accent); color: #fff; }
</style>
