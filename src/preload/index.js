'use strict'
import { contextBridge, ipcRenderer } from 'electron'

// Frontière unique entre le renderer (isolé) et le process main.
// Aucune API Node n'est exposée directement : seules ces opérations
// explicites et validées côté main sont accessibles via window.api.
contextBridge.exposeInMainWorld('api', {
  closeWindow: () => ipcRenderer.invoke('window:close'),
  minimizeWindow: () => ipcRenderer.invoke('window:minimize'),
  reloadWindow: () => ipcRenderer.invoke('window:reload'),
  copyText: (text) => ipcRenderer.invoke('clipboard:write', String(text)),
  captureScreen: () => ipcRenderer.invoke('picker:capture'),
  closePicker: () => ipcRenderer.invoke('picker:close')
})
