<script setup>
defineProps({ text: String, visible: Boolean })
</script>

<template>
  <Transition name="slide">
    <div v-if="visible" class="toast" role="status" aria-live="polite">
      <strong class="hex">{{ text }}</strong>
      <span>Copié</span>
    </div>
  </Transition>
</template>

<style scoped>
.toast { position: fixed; left: 20px; bottom: 20px; z-index: 30; display: flex; gap: 12px;
  align-items: center; padding: 12px 18px; background: var(--bg-elev); color: var(--fg);
  border: 1px solid var(--border); border-left: 4px solid #2ECC71; border-radius: var(--r-md);
  box-shadow: 0 8px 20px rgba(0,0,0,.35); }
.toast .hex { font: 600 15px 'Inter Variable', sans-serif; }
.toast span { font-size: 12px; color: var(--fg-muted); }
.slide-enter-active, .slide-leave-active { transition: transform var(--dur) var(--ease), opacity var(--dur); }
.slide-enter-from, .slide-leave-to { transform: translateX(-120%); opacity: 0; }
</style>
