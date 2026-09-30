<script setup>
import { HugeiconsIcon } from '@hugeicons/vue'
import { Cancel01Icon, MinusIcon } from '@hugeicons/core-free-icons'
const icons = { close: Cancel01Icon, minimize: MinusIcon }
const minimize = () => window.api.minimizeWindow()
const close = () => window.api.closeWindow()
</script>

<template>
  <header class="titlebar">
    <span class="display brand">ColorSteps</span>
    <div class="win-controls">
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
  height: 40px; padding: 0 12px 0 20px;
  background: var(--bg-elev); border-bottom: 1px solid var(--border);
  -webkit-app-region: drag;
}
.brand { font-size: 15px; letter-spacing: .04em; }
.win-controls { display: flex; gap: 4px; -webkit-app-region: no-drag; }
.win-btn {
  display: inline-flex; align-items: center; justify-content: center;
  width: 34px; height: 28px; border: none; border-radius: var(--r-sm);
  background: transparent; color: var(--fg); cursor: pointer;
}
.win-btn:hover { background: #333744; }
.win-close:hover { background: #C91F37; }
</style>
