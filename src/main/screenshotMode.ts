import { mkdtempSync } from 'node:fs'
import { mkdir, rm, utimes } from 'node:fs/promises'
import { tmpdir } from 'node:os'
import { setTimeout as delay } from 'node:timers/promises'
import { join, resolve } from 'node:path'
import {
  app,
  ipcMain,
  type BrowserWindow,
  type IpcMainEvent,
  type Point,
  type Rectangle,
  type Size
} from 'electron'
import { IpcChannel, type Region } from '../shared/types'
import { knownTexts, onTextsRead } from './captureIndexer'
import { listCaptures, saveCapture } from './captureStore'
import { serveCaptureFiles } from './captureProtocol'
import { registerHistoryIpc } from './historyIpc'
import { scanFrameForPersonalInfo } from './personalInfoScan'
import { exportRegion } from './regionExport'
import { createOffscreenWindow, savePageImage, waitForPage } from './offscreenPage'
import { loadRendererPage, rendererWebPreferences } from './rendererPage'
import { renderScene, SCENE_SIZE, type Scene } from './screenshotScene'
import { uiText } from './uiText'

const HISTORY_SIZE: Size = { width: 1080, height: 720 }
const SELECTION_PADDING_PIXELS = 16
const FRAME_DRAWN_TIMEOUT_MS = 10_000

const LOUPE_SHOT_SIZE: Size = { width: 460, height: 360 }
const LOUPE_SHOT_LEAD_PIXELS = 260
const LOUPE_AIM_INSET_PIXELS = 7

const ACTION_BAR_SHOWN = "!document.querySelector('#actions').hidden"
const LOUPE_SHOWN = "!document.querySelector('#loupe').hidden"
const SIZE_SHOWN = "!document.querySelector('#size').hidden"
const BLUR_SHOT_MARGIN_PIXELS = 40
const BLUR_SHOT_BAR_ROOM_PIXELS = 80
const SEARCH_QUERY = 'vanille'
const TEXT_READING_TIMEOUT_MS = 60_000
const TEXT_READING_POLL_MS = 250
const TYPE_SEARCH_QUERY = `(() => {
  const input = document.querySelector('#search')
  input.value = '${SEARCH_QUERY}'
  input.dispatchEvent(new Event('input'))
})()`
const VISIBLE_THUMBNAILS_LOADED = `document.querySelectorAll('.frame').length > 0 &&
  [...document.images]
    .filter((image) => image.getBoundingClientRect().top < window.innerHeight)
    .every((image) => image.complete && image.naturalWidth > 0)`

function sampleCaptureTimes(now: Date): number[] {
  const daysAgoAt = (days: number, hours: number, minutes: number): number =>
    new Date(now.getFullYear(), now.getMonth(), now.getDate() - days, hours, minutes).getTime()
  return [
    daysAgoAt(0, 14, 32),
    daysAgoAt(0, 11, 5),
    daysAgoAt(0, 9, 48),
    daysAgoAt(1, 21, 47),
    daysAgoAt(1, 18, 12),
    daysAgoAt(1, 14, 30),
    daysAgoAt(3, 16, 40),
    daysAgoAt(3, 10, 5)
  ]
}

async function seedHistory(scene: Scene): Promise<void> {
  for (const [index, takenAt] of sampleCaptureTimes(new Date()).entries()) {
    const region = scene.sampleRegions[index]
    if (!region) {
      throw new Error(`La scène n'a que ${scene.sampleRegions.length} zones data-capture`)
    }
    const { png } = await exportRegion(scene.frame, { region, blurs: [] })
    const path = await saveCapture(png)
    await utimes(path, takenAt / 1000, takenAt / 1000)
  }
}

function paddedRegion(region: Region, padding: number): Region {
  return {
    x: region.x - padding,
    y: region.y - padding,
    width: region.width + padding * 2,
    height: region.height + padding * 2
  }
}

function frameDrawnBy(window: BrowserWindow): Promise<void> {
  return new Promise((resolveDrawn, rejectDrawn) => {
    const listener = (event: IpcMainEvent): void => {
      if (event.sender === window.webContents) {
        clearTimeout(timeout)
        ipcMain.off(IpcChannel.OverlayFrameDrawn, listener)
        resolveDrawn()
      }
    }
    const timeout = setTimeout(() => {
      ipcMain.off(IpcChannel.OverlayFrameDrawn, listener)
      rejectDrawn(new Error("L'écran de sélection n'a jamais affiché la scène"))
    }, FRAME_DRAWN_TIMEOUT_MS)
    ipcMain.on(IpcChannel.OverlayFrameDrawn, listener)
  })
}

function dragAcross(window: BrowserWindow, region: Region): void {
  const end = { x: region.x + region.width, y: region.y + region.height }
  window.webContents.sendInputEvent({
    type: 'mouseDown',
    x: region.x,
    y: region.y,
    button: 'left',
    clickCount: 1
  })
  window.webContents.sendInputEvent({ type: 'mouseMove', ...end, button: 'left' })
  window.webContents.sendInputEvent({ type: 'mouseUp', ...end, button: 'left', clickCount: 1 })
}

function areaAround(point: Point, size: Size): Rectangle {
  return {
    x: Math.max(0, Math.min(point.x - LOUPE_SHOT_LEAD_PIXELS, SCENE_SIZE.width - size.width)),
    y: Math.max(0, Math.min(point.y - size.height / 2, SCENE_SIZE.height - size.height)),
    ...size
  }
}

async function photographSelection(scene: Scene, outputDirectory: string): Promise<void> {
  const window = createOffscreenWindow(SCENE_SIZE, rendererWebPreferences('overlay'))
  const frameDrawn = frameDrawnBy(window)
  await loadRendererPage(window, 'overlay')
  window.webContents.send(IpcChannel.OverlayFrame, scene.frame)
  await frameDrawn
  const hovered = scene.hoverTarget
  const hoverPoint = {
    x: hovered.x + Math.round(hovered.width / 2),
    y: hovered.y + Math.round(hovered.height / 2)
  }
  window.webContents.sendInputEvent({ type: 'mouseMove', ...hoverPoint })
  await waitForPage(window, SIZE_SHOWN)
  await savePageImage(window, join(outputDirectory, 'window.png'))
  const selection = paddedRegion(scene.heroRegion, SELECTION_PADDING_PIXELS)
  const start = { x: selection.x, y: selection.y }
  const end = { x: selection.x + selection.width, y: selection.y + selection.height }
  const aimed = {
    x: scene.loupeTarget.x + scene.loupeTarget.width - LOUPE_AIM_INSET_PIXELS,
    y: scene.loupeTarget.y + Math.round(scene.loupeTarget.height / 2)
  }
  window.webContents.sendInputEvent({ type: 'mouseDown', ...start, button: 'left', clickCount: 1 })
  window.webContents.sendInputEvent({ type: 'mouseMove', ...aimed, button: 'left' })
  await waitForPage(window, LOUPE_SHOWN)
  await savePageImage(window, join(outputDirectory, 'loupe.png'), areaAround(aimed, LOUPE_SHOT_SIZE))
  window.webContents.sendInputEvent({ type: 'mouseMove', ...end, button: 'left' })
  window.webContents.sendInputEvent({ type: 'mouseUp', ...end, button: 'left', clickCount: 1 })
  await waitForPage(window, ACTION_BAR_SHOWN)
  await savePageImage(window, join(outputDirectory, 'hero.png'))
  ipcMain.handle(IpcChannel.OverlayFindPersonalInfo, (event, payload: unknown) =>
    event.sender === window.webContents
      ? scanFrameForPersonalInfo(scene.frame, payload)
      : Promise.reject(new Error('Appel refusé'))
  )
  const blurZone = paddedRegion(scene.blurZone, SELECTION_PADDING_PIXELS)
  dragAcross(window, blurZone)
  await waitForPage(window, ACTION_BAR_SHOWN)
  window.webContents.sendInputEvent({ type: 'keyDown', keyCode: 'B' })
  await waitForPage(window, blurStatusSettled())
  await savePageImage(window, join(outputDirectory, 'blur.png'), {
    x: blurZone.x - BLUR_SHOT_MARGIN_PIXELS,
    y: blurZone.y - BLUR_SHOT_MARGIN_PIXELS,
    width: blurZone.width + BLUR_SHOT_MARGIN_PIXELS * 2,
    height: blurZone.height + BLUR_SHOT_MARGIN_PIXELS + BLUR_SHOT_BAR_ROOM_PIXELS
  })
}

async function waitUntilEveryCaptureIsRead(): Promise<void> {
  const deadline = Date.now() + TEXT_READING_TIMEOUT_MS
  for (;;) {
    const entries = await listCaptures()
    const known = await knownTexts(entries)
    if (known.remaining === 0 && Object.keys(known.texts).length === entries.length) {
      return
    }
    if (Date.now() > deadline) {
      throw new Error("Tesseract n'a pas fini de lire les captures de démo")
    }
    await delay(TEXT_READING_POLL_MS)
  }
}

function countShows(label: string): string {
  return `(document.querySelector('#count').textContent === ${JSON.stringify(label)})`
}

function blurStatusSettled(): string {
  const searching = JSON.stringify(uiText().searchingPersonalInfo)
  return `(() => {
    const status = document.querySelector('#blur-status').textContent
    return status !== '' && status !== ${searching}
  })()`
}

async function photographHistory(scene: Scene, outputDirectory: string): Promise<void> {
  const window = createOffscreenWindow(HISTORY_SIZE, rendererWebPreferences('history'))
  registerHistoryIpc((contents) => contents === window.webContents)
  onTextsRead((update) => window.webContents.send(IpcChannel.HistoryTextsRead, update))
  await loadRendererPage(window, 'history')
  await waitForPage(window, VISIBLE_THUMBNAILS_LOADED)
  await waitUntilEveryCaptureIsRead()
  const allCaptures = uiText().captureCount(scene.sampleRegions.length)
  await waitForPage(window, countShows(allCaptures))
  await savePageImage(window, join(outputDirectory, 'history.png'))
  await window.webContents.executeJavaScript(TYPE_SEARCH_QUERY)
  await waitForPage(window, `!${countShows(allCaptures)}`)
  await savePageImage(window, join(outputDirectory, 'search.png'))
}

async function photographReadme(outputDirectory: string, workspace: string): Promise<void> {
  try {
    serveCaptureFiles()
    await mkdir(outputDirectory, { recursive: true })
    const scene = await renderScene()
    await seedHistory(scene)
    await photographSelection(scene, outputDirectory)
    await photographHistory(scene, outputDirectory)
  } finally {
    await rm(workspace, { recursive: true, force: true })
  }
}

export function runScreenshotMode(outputDirectory: string): void {
  const workspace = mkdtempSync(join(tmpdir(), 'cliche-screenshots-'))
  app.setPath('userData', join(workspace, 'user-data'))
  app.setPath('pictures', join(workspace, 'pictures'))
  const target = resolve(outputDirectory)
  void app
    .whenReady()
    .then(() => photographReadme(target, workspace))
    .then(
      () => {
        console.log(`Captures du README enregistrées dans ${target}`)
        app.quit()
      },
      (error: unknown) => {
        console.error('Les captures du README ont échoué', error)
        app.exit(1)
      }
    )
}
