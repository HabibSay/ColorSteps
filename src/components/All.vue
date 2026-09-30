<template>
    <main>
        <div class="tools">
            <div>
                <input type="color" alt="icon-color" v-model="color1">
                <input ref="color1" id="color1" type="text" maxlength="7" v-model="color1">
                <button @click="randomHexCode1()" id="random1" title="Aléatoire"><HugeiconsIcon :icon="icons.shuffle" :size="20" color="currentColor" /></button>
            </div>
            <div>
                <div class="vertical-range"><input class="range" type="range" :min="min" :max="max" v-model="steps"></div>
                <div class="steps">{{visualSteps}} {{visualStepsLabel}}</div>
            </div>
            <div>
                <input type="color" alt="icon-color" v-model="color2">
                <input ref="color2" id="color2" type="text" maxlength="7" v-model="color2">
                <button @click="randomHexCode2()" id="random2" title="Aléatoire"><HugeiconsIcon :icon="icons.shuffle" :size="20" color="currentColor" /></button>
            </div>
        </div>
        <!-- FIN DIV TOOLS -->
        
            
        <div class="colors">
            <div :key="colorName(color)" @click="openColor(i)" class="color" v-for="(color, i) in colors" :style="setStyles(color)">
                <span>&nbsp;{{colorName(color)}}</span>

                <div class="thisColor" :class="{shown: shownIndex === i, out: closingIndex === i}">
                    <Notification :hide="copiedIndex !== i" :titleCode="colorName(color)" :iconColor="colorName(color)"/>
                    <div @click.stop="closeColor(i)" class="close"><HugeiconsIcon :icon="icons.eyeOff" :size="40" color="currentColor" /></div>
                    <div class="modal-background" :style="setStyles(color)">
                        <div class="modal">
                            <p class="colorCode">{{colorName(color)}}</p>
                            <button @click.stop="copyColor(color, i)" class="copiedBtn">
                                <span>Copier</span><HugeiconsIcon :icon="icons.clipboard" :size="40" color="currentColor" />
                            </button>
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </main>
</template>

<script>
import Notification from './Notification.vue';
import { interpolateColors, colorName as toHex, adjust as fgFor, randomHex } from '../utils/color';
import { HugeiconsIcon } from '@hugeicons/vue';
import { ShuffleIcon, EyeOffIcon, ClipboardIcon } from '@hugeicons/core-free-icons';

export default {
    components: {
        Notification,
        HugeiconsIcon
    },
    data() {
        return {
            icons: { shuffle: ShuffleIcon, eyeOff: EyeOffIcon, clipboard: ClipboardIcon },
            min: 3,
            max: 17,
            delta: 10,
            steps: 10,
            color1: '#0EBEFF',
            color2: '#FF42B3',
            shownIndex: null,
            closingIndex: null,
            copiedIndex: null
        }
    },
    methods: {
        randomHexCode1() {
            this.color1 = randomHex();
        },
        randomHexCode2() {
            this.color2 = randomHex();
        },
        setStyles(color) {
            return `background: rgb(${color}); color: ${fgFor(color)}`;
        },
        colorName(color) {
            return toHex(color);
        },
        openColor(i) {
            if (this.closingIndex !== null) {
                clearTimeout(this._closeTimer);
                this.closingIndex = null;
            }
            this.shownIndex = i;
        },
        closeColor(i) {
            this.closingIndex = i;
            this._closeTimer = setTimeout(() => {
                if (this.shownIndex === i) this.shownIndex = null;
                this.closingIndex = null;
            }, 1500);
        },
        copyColor(color, i) {
            window.api.copyText(this.colorName(color));
            this.copiedIndex = i;
            clearTimeout(this._copyTimer);
            this._copyTimer = setTimeout(() => {
                this.copiedIndex = null;
            }, 2000);
        }
    },
    computed: {
        colors() {
            return interpolateColors(this.color1, this.color2, this.steps);
        },
        visualSteps() {
            return (this.steps - 2);
        },
        visualStepsLabel() {
            return (this.visualSteps === 1 ? 'step' : 'steps');
        }
    },
    watch: {
        colors() {
            this.shownIndex = null;
            this.closingIndex = null;
            this.copiedIndex = null;
        }
    },
}
</script>

<style scoped>
.tools {
    flex: 1;
    padding: 1em 4em 23px 1.2em;
    user-select: none;
}

.tools div {
    display: flex;
    width: 250px;
    position: relative;
}

.tools div + div {
    margin-top: 1.5em;
}

.tools .steps {
    position: absolute;
    top: 50%;
    left: 7em;
    transform: translate(0, -50%);
    padding: 0;
    margin: 0;
    color:white;
    width: 100px;
}

.vertical-range {
    display: flex;
    align-items: center;
    width: 10em;
    height: 9em;
    transform: rotate(-90deg);
}

.tools button {
    border: none;
    border-top-right-radius: 50%;
    border-bottom-right-radius: 50%;
    outline: none;
    padding: 0.9em;
    cursor: pointer;
}

.tools button:hover {
    background: #4C8DDD;
}

input {
    margin: 0;
    padding: 0 0.5em;
    font-size: inherit;
    font-family: inherit;
    width: 8rem;
    border: none;
    outline: none;
    border-radius: 0; 
}

input[type=color] {
    padding: 0;
    width: 3rem;
    height: 2em;
    border-radius: 1em 0 0 1em;
}
input[type=color]::-moz-color-swatch {
    border: none;
    border-radius: 1em;
    transform: scale(0.75);
}
input[type=color]::-webkit-color-swatch {
    border: none;
    border-radius: 1em;
}
input[type=color]::-webkit-color-swatch-wrapper {
    padding: 0.25em;
    border-radius: 1em;
}
input[type=range] {
    -webkit-appearance: none;
    outline: none;
    display: inline-block;
    padding: 0;
    margin: 0;
    border: 0;
    width: 100%;
    height: 0.25em;
    border-radius: 1em;
    cursor: pointer;
    font-size: inherit;
    background: var(--fg);
}

input[type=range]::-webkit-slider-runnable-track {
    -webkit-appearance: none;
    background: whitesmoke;
    outline: none;
    border: 0;
    border-radius: 30px;
    height: 0.5em;
}

input[type=range]::-moz-focus-outer {
    border: 0;
}

input[type=range]::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 0.5em;
    height: 0.5em;
    border: none;
    border-radius: 1em;
    box-shadow: 0 0 0 0.3em #4C8DDD;
    background: #4C8DDD;
    transform: scale(1);
    transition: transform 0.3s ease-out;
}
input[type=range]::-webkit-slider-thumb:focus, input[type=range]::-webkit-slider-thumb:active {
    -webkit-appearance: none;
    transform: scale(1.25);
}

@supports (-webkit-backdrop-filter: blur(2em)) {
    input[type=color] {
        display: none;
    }

    input {
        border-radius: 1em;
        padding: 0.25em 0.5em;
        width: 9em;
    }
}
.colors {
    flex: 2;
    display: flex;
    height: 92vh;
    flex-direction: column;

}

.colors .color {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    font-size: 15pt;
    padding: 0 1em;
    transition: 300ms linear;
    text-transform: uppercase;
    cursor: pointer;
    user-select: none;
}

.colors .color:hover span {
    transform: scale(1.20);
}

.close {
    font-family: sans-serif;
    font-size: 26pt;
    color: white;
    position: absolute;
    right: 20px;
    top: 5px;
    cursor: pointer;
    user-select: none;
}

.thisColor {
    position: fixed;
    display: table;
    height: calc(480px - 38.073px);
    margin-top: 38.073px;
    width: 100%;
    bottom: 0;
    left: 0;
    transform: scale(0);
    z-index: 1;
}

.thisColor.shown {
    transform: scaleY(0.01) scaleX(0);
    animation: unfoldIn 1s cubic-bezier(0.165, 0.84, 0.44, 1) forwards;
}

.thisColor.shown .modal-background .modal {
    transform: scale(0);
    animation: zoomIn 0.5s 0.8s cubic-bezier(0.165, 0.84, 0.44, 1) forwards;
}

.thisColor.shown.out {
    transform: scale(1);
    animation: unfoldOut 1s 0.3s cubic-bezier(0.165, 0.84, 0.44, 1) forwards;
}

.thisColor.shown.out .modal-background .modal {
    animation: zoomOut 0.5s cubic-bezier(0.165, 0.84, 0.44, 1) forwards;
}

.thisColor .modal-background {
    cursor: default;
    display: flex;
    flex-direction: column;
    height: 100%;
    justify-content: center;
    align-items: center;
    padding-top: 60px;
}

.thisColor .modal-background .modal {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
}

.thisColor .modal-background .modal .colorCode {
    font-size: 50pt;
    margin: 0;
    user-select: all;
}

.modal-background .modal button {
    display: flex;
    justify-content: space-evenly;
    align-items: center;
    font-size: 18px;
    margin-top: 20px;
    padding: 5px 15px;
    background-color: #efefef;
    border-radius: 10px;
    box-shadow: 0 3px 2px rgba(0, 0, 0, .3);
    cursor: pointer;
    border: none;
    outline: none;
}

.modal-background .modal button span {
    font-size: 16pt;
}

.modal-background .modal button img {
    margin-left: 10px;
}

.modal-background .modal button:hover {
    opacity: 0.9;
}

@keyframes fadeIn {
    from {
        opacity: 0;
    } to {
        opacity: 1;
    }
}

@keyframes fadeOut {
    from {
        opacity: 1;
    }

    to {
        opacity: 0;
    }
}

@keyframes unfoldIn {
    0% {
        transform: scaleY(0.005) scaleX(0);
    }

    50% {
        transform: scaleY(0.005) scaleX(1);
    }

    100% {
        transform: scaleY(1) scaleX(1);
    }
}

@keyframes unfoldOut {
    0% {
        transform: scaleY(1) scaleX(1);
    }

    50% {
        transform: scaleY(0.005) scaleX(1);
    }

    100% {
        transform: scaleY(0.005) scaleX(0);
    }
}

@keyframes zoomIn {
    0% {
        transform: scale(0);
    }

    100% {
        transform: scale(1);
    }
}

@keyframes zoomOut {
    0% {
        transform: scale(1);
    }

    100% {
        transform: scale(0);
    }
}
</style>