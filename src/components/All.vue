<script setup>
import { ref, computed, watch } from 'vue'
import ControlsPanel from './ControlsPanel.vue'
import Notification from './Notification.vue'
import { interpolateColors, colorName as toHex, adjust as fgFor, randomHex } from '../utils/color'

const min = 3
const max = 17
const steps = ref(10)
const color1 = ref('#0EBEFF')
const color2 = ref('#FF42B3')
const shownIndex = ref(null)
const closingIndex = ref(null)
const copiedIndex = ref(null)
let _closeTimer = null
let _copyTimer = null

const colors = computed(() => interpolateColors(color1.value, color2.value, steps.value))

function onRandom() { color1.value = randomHex(); color2.value = randomHex() }
function colorName(c) { return toHex(c) }
function setStyles(c) { return `background: rgb(${c}); color: ${fgFor(c)}` }
function openColor(i) {
  if (closingIndex.value !== null) { clearTimeout(_closeTimer); closingIndex.value = null }
  shownIndex.value = i
}
function closeColor(i) {
  closingIndex.value = i
  _closeTimer = setTimeout(() => {
    if (shownIndex.value === i) shownIndex.value = null
    closingIndex.value = null
  }, 1500)
}
function copyColor(c, i) {
  window.api.copyText(toHex(c))
  copiedIndex.value = i
  clearTimeout(_copyTimer)
  _copyTimer = setTimeout(() => { copiedIndex.value = null }, 2000)
}

watch(colors, () => { shownIndex.value = null; closingIndex.value = null; copiedIndex.value = null })
</script>

<template>
  <div class="app-grid">
    <ControlsPanel
      v-model:color1="color1" v-model:color2="color2" v-model:steps="steps"
      :min="min" :max="max" @random="onRandom" />

    <main class="poster colors">
      <div v-for="(color, i) in colors" :key="i" class="color" :style="setStyles(color)"
           @click="openColor(i)">
        <span>{{ colorName(color) }}</span>

        <div class="thisColor" :class="{ shown: shownIndex === i, out: closingIndex === i }">
          <Notification :hide="copiedIndex !== i" :titleCode="colorName(color)" :iconColor="colorName(color)" />
          <div class="close" @click.stop="closeColor(i)" title="Fermer">✕</div>
          <div class="modal-background" :style="setStyles(color)">
            <div class="modal">
              <p class="colorCode display">{{ colorName(color) }}</p>
              <button class="copiedBtn" @click.stop="copyColor(color, i)"><span>Copier</span></button>
            </div>
          </div>
        </div>
      </div>
    </main>
  </div>
</template>

<style scoped>
.app-grid { flex: 1; display: grid; grid-template-columns: minmax(260px, 32%) 1fr; min-height: 0; }
.poster { min-width: 0; }
.colors { display: flex; flex-direction: column; height: 100%; }
.colors .color {
  flex: 1; display: flex; align-items: center; justify-content: center;
  font-size: 15pt; padding: 0 1em; transition: 300ms linear;
  text-transform: uppercase; cursor: pointer; user-select: none;
}
.colors .color:hover span { transform: scale(1.2); }
.close {
  font-family: sans-serif; font-size: 26pt; color: white; position: absolute;
  right: 20px; top: 5px; cursor: pointer; user-select: none;
}
.thisColor {
  position: fixed; display: table; height: 100%; width: 100%;
  top: 0; left: 0; transform: scale(0); z-index: 1;
}
.thisColor.shown { transform: scaleY(.01) scaleX(0); animation: unfoldIn 1s cubic-bezier(.165,.84,.44,1) forwards; }
.thisColor.shown .modal-background .modal { transform: scale(0); animation: zoomIn .5s .8s cubic-bezier(.165,.84,.44,1) forwards; }
.thisColor.shown.out { transform: scale(1); animation: unfoldOut 1s .3s cubic-bezier(.165,.84,.44,1) forwards; }
.thisColor.shown.out .modal-background .modal { animation: zoomOut .5s cubic-bezier(.165,.84,.44,1) forwards; }
.thisColor .modal-background {
  cursor: default; display: flex; flex-direction: column; height: 100%;
  justify-content: center; align-items: center;
}
.thisColor .modal-background .modal { display: flex; flex-direction: column; justify-content: center; align-items: center; }
.thisColor .modal-background .modal .colorCode { font-size: 80px; margin: 0; user-select: all; }
.modal-background .modal button {
  display: flex; justify-content: space-evenly; align-items: center; font-size: 18px;
  margin-top: 20px; padding: 5px 15px; background-color: #efefef; border-radius: 10px;
  box-shadow: 0 3px 2px rgba(0,0,0,.3); cursor: pointer; border: none; outline: none;
}
.modal-background .modal button span { font-size: 16pt; }
.modal-background .modal button:hover { opacity: .9; }
@keyframes unfoldIn { 0% { transform: scaleY(.005) scaleX(0); } 50% { transform: scaleY(.005) scaleX(1); } 100% { transform: scaleY(1) scaleX(1); } }
@keyframes unfoldOut { 0% { transform: scaleY(1) scaleX(1); } 50% { transform: scaleY(.005) scaleX(1); } 100% { transform: scaleY(.005) scaleX(0); } }
@keyframes zoomIn { from { transform: scale(0); } to { transform: scale(1); } }
@keyframes zoomOut { from { transform: scale(1); } to { transform: scale(0); } }
</style>
