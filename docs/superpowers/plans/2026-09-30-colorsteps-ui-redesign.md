# ColorSteps UI Redesign (Éditorial/Bold) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Refondre l'interface de ColorSteps en un « poster éditorial » bold où la couleur domine, en migration incrémentale composant par composant.

**Architecture:** Le renderer (root `src/`, alias `@`→`src`) est recomposé en composants Vue 3 `<script setup>` à responsabilité unique ; la logique couleur reste exclusivement dans `src/utils/color.js` (purement fonctionnelle, déjà testée). Les tokens de design sont des variables CSS ; les polices sont auto-hébergées via Fontsource (aucun CDN, cohérent avec la CSP de prod).

**Tech Stack:** Vue 3, electron-vite, Vitest + @vue/test-utils + happy-dom, Hugeicons (`@hugeicons/vue`, `@hugeicons/core-free-icons`), Fontsource.

**Spec:** docs/superpowers/specs/2026-09-30-colorsteps-ui-redesign-design.md

## Global Constraints

- Fenêtre Electron frameless ; `window.api` (close/minimize/reload/copyText) typé dans `src/types/renderer.d.ts`.
- CSP `default-src 'self'` en production → **aucun CDN** : polices et icônes bundlées.
- Aucune teinte de dégradé en dur ; tout découle de `color1`/`color2` au runtime.
- Contraste texte/couleur calculé via `adjust()` de `@/utils/color`.
- Accessibilité : bandes = `role="button"` + `tabindex` + `aria-label` = hex ; focus visible ; `prefers-reduced-motion` respecté ; overlay fermable par Échap.
- À la fin de CHAQUE tâche : `npm run build` + `npm run test:unit` + `npm run lint` au vert, puis commit.
- Échelle tokens : spacing 4px (4/8/12/16/24/32/48/64) ; rayons `--r-sm:6 --r-md:12 --r-lg:20`.
- Palette chromes : `--bg #16181F`, `--bg-elev #1F222C`, `--fg #F4F5F7`, `--fg-muted #9AA0AE`, `--border #2A2E3A`, `--accent #4C8DDD`.

**Note spec → réel :** le layout actuel du renderer est `src/` (et non `src/renderer/`) ; toutes les chemins ci-dessous utilisent `src/`. L'effet « display » éditorial est obtenu par graisse 800 + `letter-spacing` négatif (pas de police « Expanded » dédiée, non disponible en variable Fontsource).

**Fichier de structure :** les nouveaux composants vivent dans `src/components/` ; styles dans `src/styles/`.

---

## Task 1: Design tokens + polices auto-hébergées + base thème

**Files:**
- Create: `src/styles/tokens.css`
- Modify: `src/main.js` (imports polices + tokens)
- Create: `tests/unit/tokens.spec.js` (smoke : le module tokens s'exporte)

**Interfaces:**
- Produces: variables CSS globales `--bg --bg-elev --fg --fg-muted --border --accent --r-sm --r-md --r-lg` et classes `.display` / `.label` réutilisables par toutes les tâches suivantes.

- [ ] **Step 1: Installer les paquets de polices**

```bash
npm install @fontsource-variable/inter @fontsource-variable/archivo
```

- [ ] **Step 2: Créer `src/styles/tokens.css`**

```css
:root {
  --bg: #16181F;
  --bg-elev: #1F222C;
  --fg: #F4F5F7;
  --fg-muted: #9AA0AE;
  --border: #2A2E3A;
  --accent: #4C8DDD;
  --r-sm: 6px;
  --r-md: 12px;
  --r-lg: 20px;
  --ease: cubic-bezier(.165,.84,.44,1);
  --dur: 180ms;
}
html, body { margin: 0; background: var(--bg); color: var(--fg); }
body { font-family: 'Inter Variable', system-ui, sans-serif; overflow: hidden; }
.display {
  font-family: 'Archivo Variable', 'Inter Variable', sans-serif;
  font-weight: 800;
  letter-spacing: -0.02em;
}
.label {
  font-family: 'Inter Variable', sans-serif;
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.12em;
  font-size: var(--text-xs, 12px);
  color: var(--fg-muted);
}
@media (prefers-reduced-motion: reduce) {
  * { animation-duration: 0.001ms !important; transition-duration: 0.001ms !important; }
}
```

- [ ] **Step 3: Écrire le test smoke (échoue d'abord)** — `tests/unit/tokens.spec.js`

```js
/**
 * @vitest-environment node
 */
import { describe, it, expect } from 'vitest'
import { readFileSync } from 'node:fs'

describe('tokens.css', () => {
  it('exposes the editorial palette tokens', () => {
    const css = readFileSync(new URL('../../src/styles/tokens.css', import.meta.url), 'utf8')
    for (const t of ['--bg', '--bg-elev', '--fg', '--fg-muted', '--border', '--accent']) {
      expect(css).toContain(t)
    }
  })
})
```

- [ ] **Step 4: Run test → PASS** (le fichier existe)

Run: `npx vitest run tests/unit/tokens.spec.js` — Expected: PASS

- [ ] **Step 5: Importer dans `src/main.js`**

```js
import '@fontsource-variable/inter'
import '@fontsource-variable/archivo'
import './styles/tokens.css'
import { createApp } from 'vue'
import App from './App.vue'

createApp(App).mount('#app')
```

- [ ] **Step 6: Appliquer le fond global** — dans `src/App.vue`, remplacer le `#app { background:#181B25 }` existant par `#app { width:100%; height:100vh; background: var(--bg); }`.

- [ ] **Step 7: build + lint + commit**

```bash
npm run build && npm run lint
git add src/styles/tokens.css src/main.js src/App.vue tests/unit/tokens.spec.js package.json
git commit -m "feat(ui): add editorial design tokens and self-hosted fonts"
```

---

## Task 2: App shell — grille 32/68 + TitleBar

**Files:**
- Create: `src/components/TitleBar.vue`
- Modify: `src/App.vue` (structure + grille)
- Delete: `src/components/Option.vue` (remplacé par TitleBar)

**Interfaces:**
- Consumes: `window.api` (close/minimize).
- Produces: `TitleBar.vue` sans props ; layout `.app-grid` avec `grid-template-columns: minmax(260px,32%) 1fr` et deux slots `.controls` / `.poster` utilisés par Tasks 3–4.

- [ ] **Step 1: Créer `src/components/TitleBar.vue`**

```vue
<script setup>
import { HugeiconsIcon } from '@hugeicons/vue'
import { Cancel01Icon, MinusIcon } from '@hugeicons/core-free-icons'
const icons = { close: Cancel01Icon, minimize: MinusIcon }
</script>

<template>
  <header class="titlebar">
    <span class="display brand">ColorSteps</span>
    <div class="win-controls">
      <button class="win-btn" title="Réduire" @click="window.api.minimizeWindow()">
        <HugeiconsIcon :icon="icons.minimize" :size="16" color="currentColor" />
      </button>
      <button class="win-btn win-close" title="Fermer" @click="window.api.closeWindow()">
        <HugeiconsIcon :icon="icons.close" :size="16" color="currentColor" />
      </button>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  display: flex; align-items: center; justify-content: space-between;
  height: 40px; padding: 0 12px 0 20px;
  background: var(--bg-elev); border-bottom: 1px solid var(--border);
  -webkit-app-region: drag;
}
.brand { font-size: 15px; letter-spacing: .04em; }
.win-controls { display: flex; gap: 4px; -webkit-app-region: no-drag; }
.win-btn {
  display: inline-flex; align-items: center; justify-content: center;
  width: 34px; height: 28px; border: none; border-radius: var(--r-sm);
  background: transparent; color: var(--fg); cursor: pointer;
}
.win-btn:hover { background: #333744; }
.win-close:hover { background: #C91F37; }
</style>
```

- [ ] **Step 2: Restructurer `src/App.vue`** (template + grille)

```vue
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
#app { display: flex; flex-direction: column; height: 100vh; background: var(--bg); }
</style>
```

> `All.vue` portera la grille `.app-grid` à l'étape 3/4 ; à ce stade il doit rester fonctionnel tel quel.

- [ ] **Step 3: Supprimer l'ancien chrome** — `git rm src/components/Option.vue`. Vérifier qu'aucun import de `Option` ne subsiste :

Run: `npx eslint src/App.vue` (et `grep`/lecture) — Expected: aucune référence à `Option`.

- [ ] **Step 4: build + lint + test + commit**

```bash
npm run build && npm run test:unit && npm run lint
git add -A
git commit -m "feat(ui): add editorial TitleBar and app shell, drop legacy Option"
```

---

## Task 3: ControlsPanel (ColorInput + StepsSlider) — avec test de validation

**Files:**
- Create: `src/components/ColorInput.vue`
- Create: `src/components/StepsSlider.vue`
- Create: `src/components/ControlsPanel.vue`
- Modify: `src/components/All.vue` (utilise ControlsPanel + grille poster)
- Create: `tests/unit/ColorInput.spec.js`

**Interfaces:**
- Consumes: `randomHex` de `@/utils/color` ; `window.api` non requis ici.
- Produces: `ColorInput` (props `modelValue:String`, emit `update:modelValue` **uniquement sur hex valide**), `StepsSlider` (props `modelValue`, `min`, `max`, emit `update:modelValue`), `ControlsPanel` (props `color1`, `color2`, `steps`, emits `update:color1|update:color2|update:steps|random`).

- [ ] **Step 1: Écrire le test échouant** — `tests/unit/ColorInput.spec.js`

```js
/**
 * @vitest-environment happy-dom
 */
import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import ColorInput from '@/components/ColorInput.vue'

describe('ColorInput', () => {
  it('emits update only on a valid hex', async () => {
    const w = mount(ColorInput, { props: { modelValue: '#0EBEFF' } })
    await w.find('input.hex').setValue('#FF42B3')
    expect(w.emitted('update:modelValue').at(-1)).toEqual(['#FF42B3'])
  })
  it('does not emit on an invalid hex', async () => {
    const w = mount(ColorInput, { props: { modelValue: '#0EBEFF' } })
    await w.find('input.hex').setValue('nope')
    const last = w.emitted('update:modelValue')?.at(-1)
    expect(last).not.toEqual(['nope'])
    expect(w.find('input.hex').classes()).toContain('invalid')
  })
})
```

- [ ] **Step 2: Installer deps test + Run test → FAIL**

```bash
npm install -D @vue/test-utils happy-dom
npx vitest run tests/unit/ColorInput.spec.js
```
Expected: FAIL (composant absent).

- [ ] **Step 3: Créer `src/components/ColorInput.vue`**

```vue
<script setup>
import { ref, watch } from 'vue'
import { HugeiconsIcon } from '@hugeicons/vue'
import { ShuffleIcon } from '@hugeicons/core-free-icons'

const props = defineProps({ modelValue: String, label: String })
const emit = defineEmits(['update:modelValue', 'random'])
const local = ref(props.modelValue)
const invalid = ref(false)
const isValid = (v) => /^#([0-9a-f]{6})$/i.test(v)

watch(() => props.modelValue, (v) => { local.value = v })
function onInput(e) {
  const v = e.target.value
  invalid.value = !isValid(v)
  if (!invalid.value) emit('update:modelValue', v)
}
</script>

<template>
  <div class="color-input">
    <span class="label">{{ label }}</span>
    <div class="row">
      <input class="swatch" type="color" :value="isValid(modelValue) ? modelValue : '#000000'"
             @input="onInput($event)" aria-hidden="true">
      <input class="hex" :class="{ invalid }" :value="local" maxlength="7"
             @input="onInput($event)" spellcheck="false" :aria-label="label + ' hex'">
      <button class="dice" title="Aléatoire" @click="$emit('random')">
        <HugeiconsIcon :icon="ShuffleIcon" :size="18" color="currentColor" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.color-input { display: flex; flex-direction: column; gap: 8px; }
.row { display: flex; align-items: center; gap: 8px; }
.swatch { width: 44px; height: 44px; padding: 0; border: 1px solid var(--border);
  border-radius: var(--r-md); background: none; }
.hex {
  flex: 1; height: 44px; padding: 0 12px; border-radius: var(--r-md);
  border: 1px solid var(--border); background: var(--bg); color: var(--fg);
  font: 600 16px 'Inter Variable', sans-serif; text-transform: uppercase;
}
.hex.invalid { border-color: #C91F37; }
.dice { width: 44px; height: 44px; border-radius: var(--r-md); border: 1px solid var(--border);
  background: var(--bg-elev); color: var(--fg); cursor: pointer; display: inline-flex;
  align-items: center; justify-content: center; }
.dice:hover { background: var(--accent); color: #fff; }
</style>
```

- [ ] **Step 4: Run test → PASS**

Run: `npx vitest run tests/unit/ColorInput.spec.js` — Expected: PASS (2).

- [ ] **Step 5: Créer `src/components/StepsSlider.vue`**

```vue
<script setup>
const props = defineProps({ modelValue: Number, min: Number, max: Number })
const emit = defineEmits(['update:modelValue'])
</script>

<template>
  <div class="steps">
    <div class="top">
      <span class="label">Étapes</span>
      <span class="display value">{{ modelValue }}</span>
    </div>
    <input class="range" type="range" :min="min" :max="max" :value="modelValue"
           @input="emit('update:modelValue', Number($event.target.value))">
  </div>
</template>

<style scoped>
.steps { display: flex; flex-direction: column; gap: 12px; margin: 8px 0; }
.top { display: flex; align-items: baseline; justify-content: space-between; }
.value { font-size: 44px; line-height: 1; }
.range { -webkit-appearance: none; height: 6px; border-radius: 999px; background: var(--border); }
.range::-webkit-slider-thumb { -webkit-appearance: none; width: 20px; height: 20px;
  border-radius: 50%; background: var(--accent); border: 3px solid var(--bg); }
</style>
```

- [ ] **Step 6: Créer `src/components/ControlsPanel.vue`**

```vue
<script setup>
import ColorInput from './ColorInput.vue'
import StepsSlider from './StepsSlider.vue'
defineProps({ color1: String, color2: String, steps: Number, min: Number, max: Number })
const emit = defineEmits(['update:color1', 'update:color2', 'update:steps', 'random'])
</script>

<template>
  <section class="controls">
    <ColorInput label="De" :modelValue="color1" @update:modelValue="emit('update:color1', $event)"
                @random="emit('random')" />
    <StepsSlider :modelValue="steps" :min="min" :max="max" @update:modelValue="emit('update:steps', $event)" />
    <ColorInput label="Vers" :modelValue="color2" @update:modelValue="emit('update:color2', $event)"
                @random="emit('random')" />
  </section>
</template>

<style scoped>
.controls { display: flex; flex-direction: column; gap: 24px; padding: 32px 24px; height: 100%; }
</style>
```

- [ ] **Step 7: Câbler la grille dans `All.vue`** — ajouter `.app-grid` et utiliser `ControlsPanel`. Le `<script setup>` de `All.vue` conserve l'état (`color1/color2/steps/min/max`, computed `colors`, watchers). Remplacer la partie `<template>` « tools » par :

```vue
<template>
  <div class="app-grid">
    <ControlsPanel
      v-model:color1="color1" v-model:color2="color2" v-model:steps="steps"
      :min="min" :max="max" @random="onRandom" />
    <main class="poster"><!-- gradient bands: Task 4 --></main>
  </div>
</template>
<style scoped>
.app-grid { flex: 1; display: grid; grid-template-columns: minmax(260px,32%) 1fr; min-height: 0; }
.poster { display: flex; height: 100%; }
</style>
```

et ajouter la méthode au script :

```js
function onRandom() { color1.value = randomHex(); color2.value = randomHex() }
```

> Si `All.vue` est encore en Options API, convertir son `<script>` en `<script setup>` (`ref`/`computed`/`watch`) en réutilisant `interpolateColors`, `colorName`, `adjust` depuis `@/utils/color`. Conserver l'overlay de détail (empilé) en attendant Task 5.

- [ ] **Step 8: build + test + lint + commit**

```bash
npm run build && npm run test:unit && npm run lint
git add -A
git commit -m "feat(ui): add editorial controls panel with validated color inputs"
```

---

## Task 4: GradientPoster + GradientBand (bandes full-height) — test aria/contraste

**Files:**
- Create: `src/components/GradientBand.vue`
- Create: `src/components/GradientPoster.vue`
- Modify: `src/components/All.vue` (slot `.poster`)
- Create: `tests/unit/GradientBand.spec.js`

**Interfaces:**
- Consumes: `colorName` (→ hex majuscule) et `adjust` (→ couleur de texte) de `@/utils/color`.
- Produces: `GradientBand` (props `color:[Number]`, `index:Number`, emit `select(index)` ; `aria-label` = hex), `GradientPoster` (props `colors:[[r,g,b]]`, `activeIndex`, emit `select`).

- [ ] **Step 1: Test échouant** — `tests/unit/GradientBand.spec.js`

```js
/**
 * @vitest-environment happy-dom
 */
import { describe, it, expect } from 'vitest'
import { mount } from '@vue/test-utils'
import GradientBand from '@/components/GradientBand.vue'

describe('GradientBand', () => {
  it('exposes the hex as aria-label and uppercase display', () => {
    const w = mount(GradientBand, { props: { color: [14, 190, 255], index: 0 } })
    expect(w.attributes('aria-label')).toBe('#0EBEFF')
    expect(w.find('.band-hex').text()).toBe('#0EBEFF')
  })
  it('emits select with its index on click', async () => {
    const w = mount(GradientBand, { props: { color: [14, 190, 255], index: 3 } })
    await w.trigger('click')
    expect(w.emitted('select')[0]).toEqual([3])
  })
})
```

- [ ] **Step 2: Run → FAIL** — `npx vitest run tests/unit/GradientBand.spec.js`

- [ ] **Step 3: Créer `src/components/GradientBand.vue`**

```vue
<script setup>
import { computed } from 'vue'
import { colorName, adjust } from '@/utils/color'
const props = defineProps({ color: Array, index: Number })
const emit = defineEmits(['select'])
const hex = computed(() => colorName(props.color))
const style = computed(() => ({ background: `rgb(${props.color})`, color: adjust(props.color) }))
</script>

<template>
  <div class="band" role="button" tabindex="0" :style="style" :aria-label="hex"
       @click="emit('select', index)" @keydown.enter="emit('select', index)">
    <span class="band-no display">{{ String(index + 1).padStart(2, '0') }}</span>
    <span class="band-hex display">{{ hex }}</span>
  </div>
</template>

<style scoped>
.band { flex: 1; display: flex; flex-direction: column; justify-content: space-between;
  padding: 24px 16px; cursor: pointer; border: none; transition: transform var(--dur) var(--ease); }
.band:hover { transform: translateY(-2px); }
.band:focus-visible { outline: 3px solid var(--accent); outline-offset: -6px; }
.band-no { font-size: clamp(28px,3vw,44px); opacity: .85; }
.band-hex { font-size: clamp(14px,1.4vw,20px); }
</style>
```

- [ ] **Step 4: Run → PASS** — `npx vitest run tests/unit/GradientBand.spec.js`

- [ ] **Step 5: Créer `src/components/GradientPoster.vue`**

```vue
<script setup>
import GradientBand from './GradientBand.vue'
defineProps({ colors: Array, activeIndex: Number })
const emit = defineEmits(['select'])
</script>

<template>
  <main class="poster">
    <GradientBand v-for="(c, i) in colors" :key="i" :color="c" :index="i"
                  @select="emit('select', $event)" />
  </main>
</template>

<style scoped>
.poster { display: flex; height: 100%; min-height: 0; }
</style>
```

- [ ] **Step 6: Utiliser `GradientPoster` dans `All.vue`** — remplacer le `<main class="poster">…</main>` du Step 7 Task 3 par `<GradientPoster :colors="colors" :active-index="shownIndex" @select="openColor" />` et importer le composant.

- [ ] **Step 7: build + test + lint + commit**

```bash
npm run build && npm run test:unit && npm run lint
git add -A
git commit -m "feat(ui): add full-height gradient poster bands with contrast + a11y"
```

---

## Task 5: ColorDetailOverlay (Copier, Échap, clic hors-modal)

**Files:**
- Create: `src/components/ColorDetailOverlay.vue`
- Modify: `src/components/All.vue`
- Create: `tests/unit/ColorDetailOverlay.spec.js`

**Interfaces:**
- Consumes: `window.api.copyText`, `colorName`/`adjust` de `@/utils/color`.
- Produces: `ColorDetailOverlay` (props `open:Boolean`, `color:[Number]`, emits `close`, `copied:[hexString]`).

- [ ] **Step 1: Test échouant** — `tests/unit/ColorDetailOverlay.spec.js`

```js
/**
 * @vitest-environment happy-dom
 */
import { describe, it, expect, vi, beforeEach } from 'vitest'
import { mount } from '@vue/test-utils'
import ColorDetailOverlay from '@/components/ColorDetailOverlay.vue'

beforeEach(() => { window.api = { copyText: vi.fn().mockResolvedValue() } })

describe('ColorDetailOverlay', () => {
  it('copies the hex and emits copied on click', async () => {
    const w = mount(ColorDetailOverlay, { props: { open: true, color: [255, 66, 179] } })
    await w.find('.copy-btn').trigger('click')
    expect(window.api.copyText).toHaveBeenCalledWith('#FF42B3')
    expect(w.emitted('copied')[0]).toEqual(['#FF42B3'])
  })
  it('emits close on Escape', async () => {
    const w = mount(ColorDetailOverlay, { props: { open: true, color: [0, 0, 0] } })
    await w.trigger('keydown.escape')
    expect(w.emitted('close')).toBeTruthy()
  })
})
```

- [ ] **Step 2: Run → FAIL** — `npx vitest run tests/unit/ColorDetailOverlay.spec.js`

- [ ] **Step 3: Créer `src/components/ColorDetailOverlay.vue`**

```vue
<script setup>
import { computed } from 'vue'
import { colorName, adjust } from '@/utils/color'
import { HugeiconsIcon } from '@hugeicons/vue'
import { Copy01Icon, Cancel01Icon } from '@hugeicons/core-free-icons'
const props = defineProps({ open: Boolean, color: Array })
const emit = defineEmits(['close', 'copied'])
const hex = computed(() => props.color ? colorName(props.color) : '')
const style = computed(() => props.color
  ? { background: `rgb(${props.color})`, color: adjust(props.color) } : {})
async function copy() { await window.api.copyText(hex.value); emit('copied', hex.value) }
</script>

<template>
  <Transition name="zoom">
    <div v-if="open" class="overlay" :style="style" tabindex="0"
         @keydown.escape="emit('close')" @click.self="emit('close')">
      <button class="close-btn" title="Fermer" @click="emit('close')">
        <HugeiconsIcon :icon="Cancel01Icon" :size="28" color="currentColor" />
      </button>
      <div class="center">
        <div class="hex display">{{ hex }}</div>
        <button class="copy-btn" @click="copy">
          <span>Copier</span><HugeiconsIcon :icon="Copy01Icon" :size="22" color="currentColor" />
        </button>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.overlay { position: fixed; inset: 0; z-index: 20; display: flex;
  align-items: center; justify-content: center; }
.close-btn { position: absolute; top: 20px; right: 20px; border: none; background: transparent;
  color: inherit; cursor: pointer; }
.center { text-align: center; }
.hex { font-size: clamp(64px,12vw,160px); line-height: 1; }
.copy-btn { display: inline-flex; align-items: center; gap: 10px; margin-top: 32px;
  padding: 12px 22px; border: none; border-radius: var(--r-lg); background: rgba(0,0,0,.15);
  color: inherit; font: 600 18px 'Inter Variable', sans-serif; cursor: pointer; }
.copy-btn:hover { opacity: .88; }
.zoom-enter-active, .zoom-leave-active { transition: opacity var(--dur) var(--ease), transform var(--dur) var(--ease); }
.zoom-enter-from, .zoom-leave-to { opacity: 0; transform: scale(.9); }
</style>
```

- [ ] **Step 4: Run → PASS** — `npx vitest run tests/unit/ColorDetailOverlay.spec.js`

- [ ] **Step 5: Câbler dans `All.vue`** — remplacer l'ancien overlay par bande de Task 4 par `<ColorDetailOverlay :open="shownIndex!==null" :color="colors[shownIndex]" @close="shownIndex=null" @copied="onCopied" />`, ajouter `onCopied(hex){ copiedHex = hex; showToast() }`. Importer le composant.

- [ ] **Step 6: build + test + lint + commit**

```bash
npm run build && npm run test:unit && npm run lint
git add -A
git commit -m "feat(ui): add full-screen typographic color detail overlay with copy/esc"
```

---

## Task 6: CopyToast + raccourcis clavier + focus ARIA final

**Files:**
- Create: `src/components/CopyToast.vue`
- Modify: `src/components/All.vue` (raccourcis + toast + navigation clavier bandes)
- Modify: `src/main.js` si un fournisseur global est nécessaire (non requis ici)
- Create: `tests/unit/shortcuts.spec.js`

**Interfaces:**
- Consumes: `window.api` (via overlay), fonctions `onRandom`, navigation poster.
- Produces: `CopyToast` (props `hex:String`, `visible:Boolean`), composable local `useShortcuts` dans `All.vue`.

- [ ] **Step 1: Créer `src/components/CopyToast.vue`**

```vue
<script setup>
defineProps({ hex: String, visible: Boolean })
</script>

<template>
  <Transition name="slide">
    <div v-if="visible" class="toast" role="status" aria-live="polite">
      <span class="swatch" :aria-hidden="true"></span>
      <div><strong>{{ hex }}</strong><span>Copié</span></div>
    </div>
  </Transition>
</template>

<style scoped>
.toast { position: fixed; left: 20px; bottom: 20px; z-index: 30; display: flex; gap: 12px;
  align-items: center; padding: 12px 18px; background: var(--bg-elev); color: var(--fg);
  border: 1px solid var(--border); border-left: 4px solid #2ECC71; border-radius: var(--r-md);
  box-shadow: 0 8px 20px rgba(0,0,0,.35); }
.toast span { display: block; font-size: 12px; color: var(--fg-muted); }
.toast strong { font-family: 'Inter Variable'; font-size: 15px; }
.slide-enter-active, .slide-leave-active { transition: transform var(--dur) var(--ease), opacity var(--dur); }
.slide-enter-from, .slide-leave-to { transform: translateX(-120%); opacity: 0; }
</style>
```

- [ ] **Step 2: Test échouant des raccourcis** — `tests/unit/shortcuts.spec.js` (extrait la logique en helper pur pour la tester sans DOM lourd)

```js
/**
 * @vitest-environment node
 */
import { describe, it, expect } from 'vitest'
import { resolveShortcut } from '@/composables/shortcuts'

describe('shortcuts', () => {
  it('maps keys to actions', () => {
    expect(resolveShortcut('r')).toBe('random')
    expect(resolveShortcut('c')).toBe('copy')
    expect(resolveShortcut('ArrowRight')).toBe('next')
    expect(resolveShortcut('ArrowLeft')).toBe('prev')
    expect(resolveShortcut('Enter')).toBe('open')
    expect(resolveShortcut('Escape')).toBe('close')
    expect(resolveShortcut('x')).toBe(null)
  })
})
```

- [ ] **Step 3: Créer `src/composables/shortcuts.js`** (helper pur, testable)

```js
export function resolveShortcut(key) {
  switch (key) {
    case 'r': return 'random'
    case 'c': return 'copy'
    case 'ArrowRight': return 'next'
    case 'ArrowLeft': return 'prev'
    case 'Enter': return 'open'
    case 'Escape': return 'close'
    default: return null
  }
}
```

- [ ] **Step 4: Run → PASS** — `npx vitest run tests/unit/shortcuts.spec.js`

- [ ] **Step 5: Câbler dans `All.vue`** — écouter `keydown` monté/démonté (`onMounted`/`onUnmounted`), dispatch via `resolveShortcut` : `random→onRandom()`, `next/prev`→ajuster `shownIndex` (bornes 0..colors.length-1) et focus, `open`→poser `shownIndex=activeIndex`, `copy`→`window.api.copyText` du hex actif + `showToast`, `close`→`shownIndex=null`. Ignorer si une cible `input` est active (ne pas détourner la saisie hex). Rendre `CopyToast` et l'afficher 2 s après copie.

Extrait d'implémentation :

```js
import { resolveShortcut } from '@/composables/shortcuts'
function onKey(e) {
  const tag = e.target.tagName
  if (tag === 'INPUT' && e.key !== 'Escape') return
  const a = resolveShortcut(e.key)
  if (!a) return
  switch (a) {
    case 'random': onRandom(); break
    case 'next': shownIndex.value = Math.min((shownIndex.value ?? -1) + 1, colors.value.length - 1); break
    case 'prev': shownIndex.value = Math.max((shownIndex.value ?? 1) - 1, 0); break
    case 'copy': if (shownIndex.value != null) { window.api.copyText(colorName(colors.value[shownIndex.value])); showToast() } break
    case 'close': shownIndex.value = null; break
  }
}
onMounted(() => window.addEventListener('keydown', onKey))
onUnmounted(() => window.removeEventListener('keydown', onKey))
```

- [ ] **Step 6: build + test + lint + commit**

```bash
npm run build && npm run test:unit && npm run lint
git add -A
git commit -m "feat(ui): add copy toast, keyboard shortcuts and ARIA navigation"
```

---

## Task 7: Ajustements finaux (taille fenêtre, nettoyage Option résiduel, README)

**Files:**
- Modify: `src/main/index.js` (BrowserWindow size)
- Modify: `README.md` (section UI)

**Interfaces:** none (cosmétique/plateforme).

- [ ] **Step 1: Porter la taille mini** — dans `src/main/index.js`, `width: 900, height: 560` (et ajouter `minWidth: 760, minHeight: 500`).

- [ ] **Step 2: Vérifier absence de résidus** — aucune référence à `Option.vue`, `assets/icons`, `assets/css` :

Run: `npm run lint` + `grep -R "Option\|assets/icons\|tailwind" src` — Expected: aucune occurrence.

- [ ] **Step 3: Note UI dans README** — ajouter une section « Direction visuelle : éditorial/bold (voir spec) ».

- [ ] **Step 4: build + test + lint + commit**

```bash
npm run build && npm run test:unit && npm run lint
git add -A
git commit -m "chore(ui): set poster min window size and document redesign"
```

---

## Self-Review (après rédaction)

- **Couverture spec** : Layout(Task2/3/4), Tokens(Task1), Composants(Task3–6), États(Task3/5), A11y+clavier(Task4/6), Motion/reduced-motion(Task1/5), Migration incrémentale (par tâches), Taille fenêtre(Task7). Chaque exigence a une tâche. ✔
- **Placeholders** : aucun « TBD » ; code réel fourni. ✔
- **Cohérence types** : `window.api.copyText/closeWindow/minimizeWindow` (Task2/5/6) = `src/types/renderer.d.ts` ; `colorName/adjust/interpolateColors/randomHex` = signatures `@/utils/color`. `ColorDetailOverlay` émet `copied(hex)` consommé par `All.vue`. ✔
- **Risque police** : si `@fontsource-variable/archivo` indisponible, fallback `.display` sur `Inter Variable` (déclaré dans `tokens.css`). ✔
