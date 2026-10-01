<script setup>
import { ref, onMounted, onBeforeUnmount } from 'vue'
const emit = defineEmits(['picked', 'cancel'])
const shot = ref('')
const ready = ref(false)
const canvasEl = ref(null)
const pos = ref({ x: 0, y: 0 })
const color = ref('#000000')
let ctx = null
let cw = 0
let chh = 0

function toHex(d) {
  return '#' + [d[0], d[1], d[2]].map((v) => v.toString(16).padStart(2, '0')).join('').toUpperCase()
}
function sample(cx, cy) {
  if (!ctx) return null
  const fx = cw / window.innerWidth
  const fy = chh / window.innerHeight
  const x = Math.max(0, Math.min(cw - 1, Math.floor(cx * fx)))
  const y = Math.max(0, Math.min(chh - 1, Math.floor(cy * fy)))
  try { return toHex(ctx.getImageData(x, y, 1, 1).data) } catch { return null }
}
function onMove(e) {
  pos.value = { x: e.clientX, y: e.clientY }
  const hex = sample(e.clientX, e.clientY)
  if (hex) color.value = hex
}
function onClick(e) {
  const hex = sample(e.clientX, e.clientY)
  if (hex) { emit('picked', hex); window.api.closePicker() }
}
function onKey(e) {
  if (e.key === 'Escape') { emit('cancel'); window.api.closePicker() }
}

onMounted(async () => {
  window.addEventListener('keydown', onKey)
  const data = await window.api.captureScreen()
  if (!data) { emit('cancel'); return }
  const img = new Image()
  img.onload = () => {
    const c = canvasEl.value
    c.width = img.naturalWidth
    c.height = img.naturalHeight
    cw = c.width; chh = c.height
    ctx = c.getContext('2d', { willReadFrequently: true })
    ctx.drawImage(img, 0, 0)
    shot.value = data.image
    ready.value = true
  }
  img.onerror = () => { emit('cancel'); window.api.closePicker() }
  img.src = data.image
})
onBeforeUnmount(() => window.removeEventListener('keydown', onKey))
</script>

<template>
  <div class="picker">
    <div v-if="!ready" class="loading">Préparation de la capture…</div>
    <template v-else>
      <img :src="shot" class="shot" alt="" draggable="false">
      <canvas ref="canvasEl" class="offscreen"></canvas>
      <div class="hud" :style="{ left: (pos.x + 16) + 'px', top: (pos.y + 16) + 'px' }">
        <span class="sw" :style="{ background: color }"></span><span>{{ color }}</span>
      </div>
      <div class="hint">Cliquez pour prélever la couleur · Échap pour annuler</div>
    </template>
  </div>
</template>

<style scoped>
.picker { position: fixed; inset: 0; z-index: 50; background: #000; cursor: crosshair;
  user-select: none; overflow: hidden; }
.loading { position: absolute; inset: 0; display: flex; align-items: center; justify-content: center;
  color: var(--fg-muted); font: 500 14px 'Inter Variable', sans-serif; }
.shot { position: absolute; inset: 0; width: 100vw; height: 100vh; object-fit: fill; display: block; }
.offscreen { position: fixed; left: -99999px; top: 0; }
.hud { position: fixed; display: flex; align-items: center; gap: 8px; pointer-events: none;
  padding: 6px 10px; background: var(--bg-elev); color: var(--fg); border: 1px solid var(--border);
  border-radius: var(--r-sm); font: 600 13px 'Inter Variable', monospace; box-shadow: 0 6px 18px rgba(0,0,0,.4); }
.hud .sw { width: 16px; height: 16px; border-radius: 4px; border: 1px solid var(--border); }
.hint { position: fixed; bottom: 24px; left: 50%; transform: translateX(-50%);
  padding: 8px 16px; background: var(--bg-elev); color: var(--fg); border: 1px solid var(--border);
  border-radius: var(--r-lg); font: 500 13px 'Inter Variable', sans-serif; }
</style>
