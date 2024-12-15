<template>
    <div>
        <header>
            <div class="logo-name">ColorSteps</div>
            <div @click="closeWindow()" class="option option1" id="close">✖</div>
            <div @click="minimizeWindow()" class="option option2" id="minimize">⚊</div>
        </header>
    </div>
</template>

<script>
const { remote } = require('electron')

export default {
    name: 'Option',
    components: {
    },
    methods: {
        closeWindow() {
            remote.getCurrentWindow().close();
        },
        minimizeWindow() {
            remote.getCurrentWindow().minimize();
        }
    }
}
</script>

<style scoped>

header {
    display: flex;
    flex-direction: row-reverse;
    justify-content: flex-start;
    background: #353535;
    align-self: stretch;
    -webkit-app-region: drag;
}

.logo-name {
    display: flex;
    position: relative;
    align-items: center;
    justify-content: center;
    overflow: hidden;
    left: -86%;
    color: white;
    font-size: 14pt;
    -webkit-app-region: drag;
}

.option {
    color:white;
    padding: 10px 15px;
    font-size: 1rem;
    cursor: pointer;
    user-select: none;
    position: relative;
    right: -94px;
    -webkit-app-region: no-drag;
}

.option:hover {
    background: #C91F37;
}

.option2:hover {
    background: #757575;
}
</style>