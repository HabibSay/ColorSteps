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
const { remote } = window.require('electron')

import Option from "@/components/Option"
import All from './components/All.vue'

export default {
  components: {
    Option,
    All
  },
  methods: {
    reset() {
      remote.getCurrentWindow().reload()
    }
  },
}
</script>

<style scoped>
#app {
    width: 100%;
    height: 100vh;
    background: #181B25;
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
