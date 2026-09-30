import { fileURLToPath, URL } from 'node:url'
import vue from '@vitejs/plugin-vue'

const src = (p) => fileURLToPath(new URL(`./src/${p}`, import.meta.url))

export default {
  main: {
    entry: src('main/index.js')
  },
  preload: {
    // Un seul script de preload, entrée explicite.
    input: src('preload/index.js')
  },
  renderer: {
    root: fileURLToPath(new URL('./src', import.meta.url)),
    build: {
      rollupOptions: {
        input: src('index.html')
      }
    },
    resolve: {
      alias: {
        '@': fileURLToPath(new URL('./src', import.meta.url))
      },
      extensions: ['.mjs', '.js', '.ts', '.jsx', '.tsx', '.json', '.vue']
    },
    plugins: [vue()]
  }
}
