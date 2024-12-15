<template>
    <main>
        <div class="tools">
            <div>
                <input type="color" alt="icon-color" v-model="color1">
                <input ref="color1" id="color1" type="text" maxlength="7" v-model="color1">
                <button @click="randomHexCode1()" id="random1"><img title="Aléatoire" width="20px" src="../assets/icons/shuffle-2.svg"></button>
            </div>
            <div>
                <div class="vertical-range"><input class="range" type="range" :min="min" :max="max" v-model="steps"></div>
                <div class="steps">{{visualSteps}} {{visualStepsLabel}}</div>
            </div>
            <div>
                <input type="color" alt="icon-color" v-model="color2">
                <input ref="color2" id="color2" type="text" maxlength="7" v-model="color2">
                <button @click="randomHexCode2()" id="random2"><img title="Aléatoire" width="20px" src="../assets/icons/shuffle-2.svg"></button>
            </div>
        </div>
        <!-- FIN DIV TOOLS -->
        
            
        <div class="colors">
            <div :key="colorName(color)" @click="seeColor" ref="color" class="color" v-for="color in colors" :style="setStyles(color)">
                <span>&nbsp;{{colorName(color)}}</span>

                <div ref="thisColor" class="thisColor">
                    <Notification ref="notif" :hide="hide" :titleCode="colorName(color)" :iconColor="colorName(color)"/>
                    <div @click='closeColor' ref="close" class="close"><img width="40px" title="Fermer" src="../assets/icons/eye-off-outline.svg" alt=""></div>
                    <div class="modal-background" :style="setStyles(color)">
                        <div class="modal">
                            <p ref="colorCode" class="colorCode">{{colorName(color)}}</p>
                            <button @click='copyColor' ref="copiedBtn" class="copiedBtn" id="copiedBtn">
                                <span>Copier</span><img width="40px" src="../assets/icons/clipboard-outline.svg">
                            </button>
                            <!-- <p ref="copied" class="copied">Copié<img width="60px" src="../assets/icons/hand.svg" alt=""></p> -->
                        </div>
                    </div>
                </div>
            </div>
        </div>
    </main>
</template>

<script>

// const {clipboard} = require('electron');
import {clipboard} from "electron";
import Notification from './Notification.vue';

export default {
    components: {
        Notification
    },
    updated() {
        this.seeColor()
        this.closeColor(),
        this.copyColor()
    },
    mounted() {
        this.seeColor()
        this.closeColor(),
        this.copyColor()
    },
    data() {
        return {
            min: 3,
            max: 17,
            delta: 10,
            steps: 10,
            color1: '#0EBEFF',
            color2: '#FF42B3',
            hide: true
        }
    },
    methods: {
        randomHexCode1() {
            let hexCode = '#' + (Math.random() * 0xFFFFFF << 0).toString(16);
            this.$refs.color1.select();
            document.execCommand('copy');
            this.$refs.color1.value = hexCode.toUpperCase();
            document.execCommand('paste');
            this.$refs.color1.blur();

            clipboard.clear('Text');

        },
        randomHexCode2() {
            let hexCode = '#' + (Math.random() * 0xFFFFFF << 0).toString(16);
            this.$refs.color2.select();
            document.execCommand('copy');
            this.$refs.color2.value = hexCode.toUpperCase();
            document.execCommand('paste');
            this.$refs.color2.blur();

            clipboard.clear('Text');

        },
        randomHex() {
            return '#' + ('00' + Math.floor(Math.random() * 16777216).toString(16)).substr(-6)
        },
        hexArray(hex) {
            return /^#?([a-f\d]{2})([a-f\d]{2})([a-f\d]{2})$/i.exec(hex)
        },
        rgbObjectFromHex(hex) {
            var result = this.hexArray(hex)
            return result ? {
                r: parseInt(result[1], 16),
                g: parseInt(result[2], 16),
                b: parseInt(result[3], 16),
            } : null;
        },
        rgbArrayFromHex(hex) {
            const rgb = this.rgbObjectFromHex(hex)
            return [rgb.r, rgb.g, rgb.b]
        },
        hslObjectFromHex(hex) {
            const hsl = {}
            const rgb = this.rgbObjectFromHex(hex)

            rgb.r /= 255, rgb.g /= 255, rgb.b /= 255
            let max = Math.max(rgb.r, rgb.g, rgb.b)
            let min = Math.min(rgb.r, rgb.g, rgb.b)

            hsl.l = (max + min) / 2

            if (max == min) {
                hsl.h = hsl.s = 0 // achromatic
            } else {
                let d = max - min

                hsl.s = hsl.l > 0.5 ? (d / (2 - max - min)) : (d / (max + min))

                switch (max) {
                    case rgb.r:
                        hsl.h = (rgb.g - rgb.b) / d + (rgb.g < rgb.b ? 6 : 0)
                        break
                    case rgb.g:
                        hsl.h = (rgb.b - rgb.r) / d + 2
                        break
                    case rgb.b:
                        hsl.h = (rgb.r - rgb.g) / d + 4
                        break
                }

                hsl.h /= 6;
            }

            return {
                h: Math.round(hsl.h * 360),
                s: Math.round(hsl.s * 100),
                l: Math.round(hsl.l * 100),
            }
        },
        hslArrayFromHex(hex) {
            const hsl = this.hslObjectFromHex(hex)
            return [hsl.h, hsl.s, hsl.l]
        },
        hexToRgb(hex) {
            const rgb = this.rgbObjectFromHex(hex)
            return `rgb(${rgb.r},${rgb.g},${rgb.b})`
        },
        hexToHsl(hex) {
            const hsl = this.hslObjectFromHex(hex)
            return `hsl(${hsl.h},${hsl.s}%,${hsl.l}%)`
        },
        rgbChannelToHex(channel) {
            const hex = channel.toString(16)
            return hex.length == 1 ? `0${hex}` : hex
        },
        rgbToHex(r, g, b) {
            return `#${this.rgbChannelToHex(r)}${this.rgbChannelToHex(g)}${this.rgbChannelToHex(b)}`
        },
        rgbArrayToHex(color) {
            return this.rgbToHex(color[0], color[1], color[2])
        },
        hslToRgbObject(h, s, l) {
            var r, g, b;

            if (s == 0) {
                r = g = b = l; // achromatic
            } else {
                var hue2rgb = function hue2rgb(p, q, t) {
                    if (t < 0) t += 1;
                    if (t > 1) t -= 1;
                    if (t < 1 / 6) return p + (q - p) * 6 * t;
                    if (t < 1 / 2) return q;
                    if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6;
                    return p;
                }

                var q = l < 0.5 ? l * (1 + s) : l + s - l * s;
                var p = 2 * l - q;
                r = hue2rgb(p, q, h + 1 / 3);
                g = hue2rgb(p, q, h);
                b = hue2rgb(p, q, h - 1 / 3);
            }

            return {
                r: Math.round(r * 255),
                g: Math.round(g * 255),
                b: Math.round(b * 255)
            }
        },
        hslToRgb(h, s, l) {
            const rgb = this.hslToRgbObject(h, s, l)
            return `rgb(${rgb.r}, ${rgb.g}, ${rgb.b})`
        },
        hslToHex(h, s, l) {
            const rgb = this.hslToRgbObject(h, s, l)
            return this.rgbToHex(rgb.r, rgb.g, rgb.b)
        },
        brightness(hex) {
            const rgb = this.rgbObjectFromHex(hex)
            return (rgb.r * 299 + rgb.g * 587 + rgb.b * 114) / 1000
        },
        foregroundAdjust(hex, test, lightHex, darkHex) {
            test = test || 154
            lightHex = lightHex || '#fff'
            darkHex = darkHex || '#000'
            return this.brightness(hex) < test ? lightHex : darkHex
        },
        interpolateColor(color1, color2, factor) {
            if (arguments.length < 3) {
                factor = 0.5
            }
            const result = color1.slice()

            for (var i = 0; i < 3; i++) {
                result[i] = Math.round(result[i] + factor * (color2[i] - color1[i]))
            }
            return result
        },
        interpolateColors(color1, color2, steps) {
            let stepFactor = 1 / (steps - 1)
            let interpolatedColorArray = []

            color1 = this.rgbArrayFromHex(color1).map(Number)
            color2 = this.rgbArrayFromHex(color2).map(Number)

            for (var i = 0; i < steps; i++) {
                interpolatedColorArray.push(this.interpolateColor(color1, color2, stepFactor * i))
            }

            return interpolatedColorArray
        },
        adjust(color) {
            const hex = this.rgbToHex(color[0], color[1], color[2]);
            return this.foregroundAdjust(hex);
        },
        setStyles(color) {
            return `background: rgb(${color}); color: ${this.adjust(color)}`;
        },
        colorName(color) {
            return this.rgbArrayToHex(color);
        },
        seeColor() {
            let eyeBtns = this.$refs.color;
            let thisColors = this.$refs.thisColor;

            for (let i = 0; i < eyeBtns.length; i++) {
                eyeBtns[i].addEventListener('click', function () {
                    thisColors[i].classList.add('shown');
                });
            }
        },
        closeColor() {
            let closeBtns = this.$refs.close;
            let thisColors = this.$refs.thisColor;

            for (let i = 0; i < closeBtns.length, i < thisColors.length; i++) {

                closeBtns[i].addEventListener('click', function () {
                    thisColors[i].classList.add('out');

                    setTimeout(function () {
                        thisColors[i].classList.remove('shown');
                        thisColors[i].classList.remove('out');
                    }, 1500);
                });

            }
        },
        copyColor() {
            let copiedBtns = this.$refs.copiedBtn;
            let colorCodes = this.$refs.colorCode;
            let notifs = this.$refs.notif;

            for (let i = 0; i < copiedBtns.length, i < colorCodes.length, i < notifs.length; i++) {

                copiedBtns[i].addEventListener('click', function () {
                    clipboard.writeText(colorCodes[i].innerText);

                    // notifs[i].$props.hide == true ? false : true;

                    setTimeout(function () {
                        // copiedMsgs[i].classList.remove('shown');
                    }, 2000);
                });
            }
        }
    },
    computed: {
        colors() {
            return this.interpolateColors(this.color1, this.color2, this.steps);
        },
        visualSteps() {
            return (this.steps - 2);
        },
        visualStepsLabel() {
            return (this.visualSteps === 1 ? 'step' : 'steps');
        },
        showToast() {
            return this.hide == true ? false : true;
        }
    },
    watch: {
        colors: function () {
            console.log('Color DIV change');
            this.seeColor();
            this.closeColor();
            this.copyColor();
        },
        steps: function () {
            console.log('Color Step change');

            this.seeColor();
            this.closeColor();
            this.copyColor();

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