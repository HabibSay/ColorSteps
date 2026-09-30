<template>
  <div id="app">
    <div class="content">
      <Option/>
      <div class="container">
        <All/>
      </div>
    </div>
  </div>
</template>

<script>
import Option from "@/components/Option"
import All from './components/All.vue'

export default {
  components: {
    Option,
    All
  },
  methods: {
    reset() {
      window.api.reloadWindow()
    }
  },
}
</script>

<style scoped>
#app {
    width: 100%;
    height: 100vh;
    background: var(--bg);
}
.container {
    width: 100%;
    height: 100%;
}
main {
  display: flex;
  flex: 1;
  font-size: calc(1em + 1vw);
}
</style>
