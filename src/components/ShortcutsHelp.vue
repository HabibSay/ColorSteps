<script setup>
import { HugeiconsIcon } from '@hugeicons/vue'
import { Cancel01Icon } from '@hugeicons/core-free-icons'
defineProps({ open: Boolean })
const emit = defineEmits(['close'])
const shortcuts = [
  { keys: ['?'], desc: 'Afficher / masquer cette aide' },
  { keys: ['←', '→'], desc: 'Changer de bande' },
  { keys: ['Entrée', 'C'], desc: 'Copier la couleur active' },
  { keys: ['Échap'], desc: 'Désélectionner / fermer' },
  { keys: ['☰'], desc: 'Afficher / masquer les contrôles' }
]
function onKeydown(e) { if (e.key === 'Escape') emit('close') }
</script>

<template>
  <Transition name="fade">
    <div v-if="open" class="scrim" @click.self="emit('close')">
      <div class="card" role="dialog" aria-modal="true" aria-label="Aide raccourcis"
           tabindex="0" @keydown="onKeydown">
        <button class="close" aria-label="Fermer" @click="emit('close')">
          <HugeiconsIcon :icon="Cancel01Icon" :size="20" color="currentColor" />
        </button>
        <h2 class="display">Raccourcis</h2>
        <ul>
          <li v-for="s in shortcuts" :key="s.desc">
            <span class="keys"><kbd v-for="k in s.keys" :key="k">{{ k }}</kbd></span>
            <span class="desc">{{ s.desc }}</span>
          </li>
        </ul>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.scrim { position: fixed; inset: 0; z-index: 40; background: rgba(0,0,0,.55);
  display: flex; align-items: center; justify-content: center; }
.card { position: relative; width: min(420px, 90vw); background: var(--bg-elev);
  color: var(--fg); border: 1px solid var(--border); border-radius: var(--r-lg);
  padding: 28px; box-shadow: 0 20px 60px rgba(0,0,0,.5); }
.card h2 { margin: 0 0 18px; font-size: 24px; }
.card ul { list-style: none; margin: 0; padding: 0; display: flex; flex-direction: column; gap: 14px; }
.card li { display: flex; align-items: center; gap: 16px; }
.keys { display: flex; gap: 6px; min-width: 96px; }
kbd { font: 600 13px 'Inter Variable', monospace; background: var(--bg); color: var(--fg);
  border: 1px solid var(--border); border-bottom-width: 2px; border-radius: var(--r-sm);
  padding: 3px 8px; }
.desc { color: var(--fg-muted); font-size: 14px; }
.close { position: absolute; top: 14px; right: 14px; border: none; background: transparent;
  color: var(--fg-muted); cursor: pointer; }
.close:hover { color: var(--fg); }
.fade-enter-active, .fade-leave-active { transition: opacity var(--dur) var(--ease); }
.fade-enter-from, .fade-leave-to { opacity: 0; }
</style>
