import { homedir } from 'node:os'
import { relative } from 'node:path'
import { setTimeout as delay } from 'node:timers/promises'
import { ipcMain, nativeImage, type IpcMainEvent } from 'electron'
import { IpcChannel, type Region } from '../shared/types'
import { readNewCaptureFirst } from './captureIndexer'
import { captureDirectory, saveCapture } from './captureStore'
import { copyPngToClipboard } from './waylandClipboard'
import { toExportRequestWithin, toRegionWithin } from './frameRegion'
import { notifyHistoryChanged, showHistoryWindow } from './historyWindow'
import { notify } from './notify'
import {
  hideOverlay,
  isOverlayWebContents,
  onOverlayLost,
  revealOverlay,
  sendFrameToOverlay,
  whenOverlayReady
} from './overlayWindow'
import { scanFrameForPersonalInfo } from './personalInfoScan'
import { recordingAreaOf, type RecordingArea } from './recordingArea'
import { hideRecordingIndicator, showRecordingIndicator } from './recordingIndicator'
import { exportRegion, type ExportedCapture } from './regionExport'
import { isRecording, onRecordingChanged, startRecording, stopRecording } from './screenRecorder'
import { grabActiveScreen, type CapturedFrame } from './screenGrab'
import { copyTextFromImage } from './textRecognition'
import { uiText } from './uiText'

const TEXT_PREVIEW_LENGTH = 160
const REVEAL_TIMEOUT_MS = 4000
const OVERLAY_FADE_MS = 200

let overlayBusy = false
let pendingFrame: CapturedFrame | null = null
let revealWatchdog: NodeJS.Timeout | undefined

function errorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

function previewOf(text: string): string {
  const singleLine = text.replace(/\s+/g, ' ')
  return singleLine.length > TEXT_PREVIEW_LENGTH ? `${singleLine.slice(0, TEXT_PREVIEW_LENGTH)}…` : singleLine
}

export async function startCapture(): Promise<void> {
  if (isRecording()) {
    await stopRecording()
    return
  }
  if (overlayBusy) {
    return
  }
  overlayBusy = true
  try {
    const frame = await grabActiveScreen()
    await whenOverlayReady()
    pendingFrame = frame
    sendFrameToOverlay(pendingFrame)
    revealWatchdog = setTimeout(() => abandonCapture(uiText().overlayUnresponsive), REVEAL_TIMEOUT_MS)
  } catch (error) {
    overlayBusy = false
    notify(uiText().captureFailed, errorMessage(error))
  }
}

function closeOverlay(): CapturedFrame | null {
  clearTimeout(revealWatchdog)
  const frame = pendingFrame
  pendingFrame = null
  hideOverlay()
  overlayBusy = false
  return frame
}

function abandonCapture(reason: string): void {
  if (overlayBusy) {
    closeOverlay()
    notify(uiText().captureFailed, reason)
  }
}

function revealDrawnFrame(): void {
  clearTimeout(revealWatchdog)
  if (pendingFrame) {
    revealOverlay()
  }
}

function takeRegion(payload: unknown): Promise<ExportedCapture> {
  const frame = closeOverlay()
  if (!frame) {
    throw new Error(uiText().noCaptureInProgress)
  }
  return exportRegion(frame, toExportRequestWithin(payload, frame))
}

async function copyAndSave({ png, preview }: ExportedCapture): Promise<void> {
  await copyPngToClipboard(png)
  const path = await saveCapture(png)
  readNewCaptureFirst(path).catch((error: unknown) =>
    console.error('Impossible de lire cette capture', error)
  )
  notifyHistoryChanged()
  const folder = relative(homedir(), captureDirectory())
  const image = nativeImage.createFromBitmap(Buffer.from(preview.bgra), {
    width: preview.width,
    height: preview.height
  })
  notify(uiText().captureCopied, uiText().captureAlsoIn(folder), { image, onClick: showHistoryWindow })
}

async function readTextFrom({ png }: ExportedCapture): Promise<void> {
  try {
    const text = await copyTextFromImage(png)
    if (text) {
      notify(uiText().textCopied, previewOf(text))
    } else {
      notify(uiText().noTextFound, uiText().noTextFoundHint)
    }
  } catch (error) {
    notify(uiText().textReadingFailed, errorMessage(error))
  }
}

interface RecordingTarget {
  area: RecordingArea
  onScreen: Region
}

function recordingTargetFrom(payload: unknown): RecordingTarget {
  const frame = closeOverlay()
  if (!frame) {
    throw new Error(uiText().noCaptureInProgress)
  }
  if (!frame.logicalScreen) {
    throw new Error(uiText().recordingScreenUnknown)
  }
  const area = recordingAreaOf(toRegionWithin(payload, frame), frame.width, frame.logicalScreen)
  if (!area) {
    throw new Error(uiText().recordingAreaTooSmall)
  }
  const onScreen = {
    x: area.x - frame.logicalScreen.x,
    y: area.y - frame.logicalScreen.y,
    width: area.width,
    height: area.height
  }
  return { area, onScreen }
}

async function recordRegion(payload: unknown): Promise<void> {
  try {
    const { area, onScreen } = recordingTargetFrom(payload)
    await delay(OVERLAY_FADE_MS)
    await startRecording(area)
    if (isRecording()) {
      showRecordingIndicator({ region: onScreen, startedAt: Date.now() })
    }
    notify(uiText().recordingStarted, uiText().recordingStartedHint)
  } catch (error) {
    notify(uiText().recordingFailed, errorMessage(error))
  }
}

function personalInfoIn(payload: unknown): Promise<Region[]> {
  return pendingFrame ? scanFrameForPersonalInfo(pendingFrame, payload) : Promise.resolve([])
}

function fromOverlay(handler: (payload: unknown) => Promise<void> | void) {
  return (event: IpcMainEvent, payload: unknown): void => {
    if (!isOverlayWebContents(event.sender)) {
      return
    }
    Promise.resolve()
      .then(() => handler(payload))
      .catch((error: unknown) => notify(uiText().somethingBroke, errorMessage(error)))
  }
}

export function registerCaptureFlow(): void {
  onOverlayLost(() => abandonCapture(uiText().overlayCrashed))
  onRecordingChanged((recording) => {
    if (!recording) {
      hideRecordingIndicator()
    }
  })
  ipcMain.on(IpcChannel.OverlayFrameDrawn, fromOverlay(revealDrawnFrame))
  ipcMain.on(
    IpcChannel.OverlayDismiss,
    fromOverlay(() => {
      closeOverlay()
    })
  )
  ipcMain.on(
    IpcChannel.OverlayCopy,
    fromOverlay(async (payload) => copyAndSave(await takeRegion(payload)))
  )
  ipcMain.handle(IpcChannel.OverlayFindPersonalInfo, (event, payload: unknown) =>
    isOverlayWebContents(event.sender) ? personalInfoIn(payload) : Promise.reject(new Error('Appel refusé'))
  )
  ipcMain.on(IpcChannel.OverlayRecord, fromOverlay(recordRegion))
  ipcMain.on(
    IpcChannel.OverlayReadText,
    fromOverlay(async (payload) => readTextFrom(await takeRegion(payload)))
  )
}
