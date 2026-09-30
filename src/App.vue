<script setup>
import TitleBar from '@/components/TitleBar.vue'
import All from '@/components/All.vue'
</script>

<template>
  <div id="app">
    <TitleBar />
    <All />
  </div>
</template>

<style scoped>
#app {
  display: flex;
  flex-direction: column;
  height: 100vh;
  background: var(--bg);
}
</style>
