<script setup>
import { HugeiconsIcon } from '@hugeicons/vue'
import { Cancel01Icon, MinusIcon, Menu01Icon, HelpCircleIcon } from '@hugeicons/core-free-icons'
const icons = { close: Cancel01Icon, minimize: MinusIcon, menu: Menu01Icon, help: HelpCircleIcon }
const minimize = () => window.api.minimizeWindow()
const close = () => window.api.closeWindow()
const emit = defineEmits(['toggle-controls', 'help'])
</script>

<template>
  <header class="titlebar">
    <div class="left">
      <button class="win-btn" title="Panneau" aria-label="Afficher/masquer les contrôles" @click="emit('toggle-controls')">
        <HugeiconsIcon :icon="icons.menu" :size="18" color="currentColor" />
      </button>
      <span class="display brand">ColorSteps</span>
    </div>
    <div class="win-controls">
      <button class="win-btn" title="Aide" aria-label="Aide raccourcis" @click="emit('help')">
        <HugeiconsIcon :icon="icons.help" :size="18" color="currentColor" />
      </button>
      <button class="win-btn" title="Réduire" @click="minimize">
        <HugeiconsIcon :icon="icons.minimize" :size="16" color="currentColor" />
      </button>
      <button class="win-btn win-close" title="Fermer" @click="close">
        <HugeiconsIcon :icon="icons.close" :size="16" color="currentColor" />
      </button>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  display: flex; align-items: center; justify-content: space-between;
  height: 40px; padding: 0 12px 0 12px;
  background: var(--bg-elev); border-bottom: 1px solid var(--border);
  -webkit-app-region: drag;
}
.left { display: flex; align-items: center; gap: 8px; }
.brand { font-size: 15px; letter-spacing: .04em; }
.win-controls { display: flex; gap: 4px; -webkit-app-region: no-drag; }
.win-btn {
  display: inline-flex; align-items: center; justify-content: center;
  width: 34px; height: 28px; border: none; border-radius: var(--r-sm);
  background: transparent; color: var(--fg); cursor: pointer;
  -webkit-app-region: no-drag;
}
.win-btn:hover { background: #333744; }
.win-close:hover { background: #C91F37; }
</style>
