/**
 * Typage du pont IPC exposé par src/preload/index.js via contextBridge.
 * Améliore l'autocomplétion / le contrôle éditeur pour `window.api`.
 */
export interface ScreenShot {
  image: string
  width: number
  height: number
  dpr: number
}

export interface WindowApi {
  closeWindow(): Promise<void>
  minimizeWindow(): Promise<void>
  reloadWindow(): Promise<void>
  copyText(text: string): Promise<void>
  captureScreen(): Promise<ScreenShot | null>
  closePicker(): Promise<void>
}

declare global {
  interface Window {
    api: WindowApi
  }
}

export {}
