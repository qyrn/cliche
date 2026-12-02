import { BrowserWindow } from 'electron'
import { IpcChannel, type IndicatorState } from '../shared/types'
import { loadRendererPage, rendererWebPreferences } from './rendererPage'

let indicator: BrowserWindow | null = null

export function hideRecordingIndicator(): void {
  indicator?.destroy()
  indicator = null
}

export function showRecordingIndicator(state: IndicatorState): void {
  hideRecordingIndicator()
  const window = new BrowserWindow({
    show: false,
    frame: false,
    fullscreen: true,
    transparent: true,
    backgroundColor: '#00000000',
    alwaysOnTop: true,
    skipTaskbar: true,
    focusable: false,
    movable: false,
    minimizable: false,
    maximizable: false,
    hasShadow: false,
    title: 'cliché',
    webPreferences: rendererWebPreferences('indicator')
  })
  window.setIgnoreMouseEvents(true)
  indicator = window
  loadRendererPage(window, 'indicator')
    .then(() => {
      if (indicator === window) {
        window.webContents.send(IpcChannel.IndicatorShow, state)
        window.showInactive()
      }
    })
    .catch((error: unknown) => console.error("Impossible d'afficher l'indicateur d'enregistrement", error))
}
