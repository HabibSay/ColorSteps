'use strict'

import { app, BrowserWindow, ipcMain, clipboard, shell, session, screen, desktopCapturer } from 'electron'
import { join } from 'node:path'

const isDev = !app.isPackaged
const sleep = (ms) => new Promise((r) => setTimeout(r, ms))

// Défense en profondeur : rend le renderer sandboxé (process isolé, pas d'accès
// Node direct). Doit être appelé avant le ready de l'app.
app.enableSandbox()

// Enregistre les opérations fenêtre/presse-papiers côté main, seules API
// accessibles au renderer via window.api (voir src/preload/index.js).
function registerIpcHandlers() {
  const senderWindow = (event) => BrowserWindow.fromWebContents(event.sender)
  ipcMain.handle('window:close', (e) => { const w = senderWindow(e); if (w) w.close() })
  ipcMain.handle('window:minimize', (e) => { const w = senderWindow(e); if (w) w.minimize() })
  ipcMain.handle('window:reload', (e) => { const w = senderWindow(e); if (w) w.reload() })
  ipcMain.handle('clipboard:write', (e, text) => clipboard.writeText(text))

  // Sélecteur de couleur plein-écran : fige le bureau (hors app), puis
  // passe la fenêtre en plein écran pour afficher la capture.
  ipcMain.handle('picker:capture', async (e) => {
    const win = senderWindow(e)
    if (!win) return null
    const disp = screen.getDisplayMatching(win.getBounds())
    win.hide()
    await sleep(220)
    const sources = await desktopCapturer.getSources({
      types: ['screen'],
      thumbnailSize: {
        width: Math.round(disp.size.width * disp.scaleFactor),
        height: Math.round(disp.size.height * disp.scaleFactor)
      }
    })
    const src = sources.find((s) => s.display_id === String(disp.id)) || sources[0]
    win.setFullScreen(true)
    win.show()
    if (!src || src.thumbnail.isEmpty()) return null
    return {
      image: src.thumbnail.toDataURL(),
      width: disp.size.width,
      height: disp.size.height,
      dpr: disp.scaleFactor
    }
  })
  ipcMain.handle('picker:close', (e) => {
    const win = senderWindow(e)
    if (win) { win.setFullScreen(false); win.show() }
  })
}

// Durcissement : bloque navigation externe et ouverture de fenêtres.
function hardenWindow(win) {
  win.webContents.on('will-navigate', (e, url) => {
    if (url !== win.webContents.getURL()) e.preventDefault()
  })
  win.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//i.test(url)) shell.openExternal(url)
    return { action: 'deny' }
  })
}

function createWindow() {
  const win = new BrowserWindow({
    width: 900,
    height: 560,
    minWidth: 760,
    minHeight: 500,
    resizable: true,
    frame: false,
    webPreferences: {
      // Sécurité : renderer isolé et sandboxé, aucun accès Node direct.
      nodeIntegration: false,
      contextIsolation: true,
      sandbox: true,
      preload: join(__dirname, '../preload/index.js')
    }
  })

  hardenWindow(win)
  win.setOpacity(1)

  if (isDev && process.env.VITE_DEV_SERVER_URL) {
    win.loadURL(process.env.VITE_DEV_SERVER_URL)
  } else {
    win.loadFile(join(__dirname, '../renderer/index.html'))
  }
}

// CSP stricte appliquée uniquement en production (les assets sont locaux).
function applyCSP() {
  const csp = [
    "default-src 'self'",
    "script-src 'self'",
    "style-src 'self' 'unsafe-inline'",
    "img-src 'self' data:",
    "font-src 'self' data:"
  ].join('; ')
  session.defaultSession.webRequest.onHeadersReceived((details, cb) => {
    cb({
      responseHeaders: {
        ...details.responseHeaders,
        'Content-Security-Policy': [csp]
      }
    })
  })
}

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit()
})

app.on('activate', () => {
  if (BrowserWindow.getAllWindows().length === 0) createWindow()
})

app.whenReady().then(() => {
  registerIpcHandlers()
  if (!isDev) applyCSP()
  createWindow()
})
