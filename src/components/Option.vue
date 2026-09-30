<template>
    <div>
        <header>
            <div class="logo-name">ColorSteps</div>
            <div @click="closeWindow()" class="option option1" id="close" title="Fermer"><HugeiconsIcon :icon="icons.close" :size="16" color="currentColor" /></div>
            <div @click="minimizeWindow()" class="option option2" id="minimize" title="Réduire"><HugeiconsIcon :icon="icons.minimize" :size="16" color="currentColor" /></div>
        </header>
    </div>
</template>

<script>
import { HugeiconsIcon } from '@hugeicons/vue'
import { Cancel01Icon, MinusIcon } from '@hugeicons/core-free-icons'

export default {
    name: 'Option',
    components: {
        HugeiconsIcon
    },
    data() {
        return {
            icons: { close: Cancel01Icon, minimize: MinusIcon }
        }
    },
    methods: {
        closeWindow() {
            window.api.closeWindow();
        },
        minimizeWindow() {
            window.api.minimizeWindow();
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
    display: inline-flex;
    align-items: center;
    justify-content: center;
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