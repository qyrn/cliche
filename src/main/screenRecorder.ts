import { spawn, type ChildProcess } from 'node:child_process'
import { rm, stat } from 'node:fs/promises'
import { homedir } from 'node:os'
import { join, relative } from 'node:path'
import { app, shell } from 'electron'
import { writeTimestampedFile } from './captureStore'
import { notify } from './notify'
import { heardAudioMonitor } from './audioOutput'
import type { RecordingArea } from './recordingArea'
import { findMissingRecordingPackages } from './recordingTools'
import { resourcePath } from './resourcePath'
import { uiText } from './uiText'
import { copyFileToClipboard } from './waylandClipboard'

const RECORDING_EXTENSION = '.mp4'
const STARTED_LINE = 'recording'
const STOP_TIMEOUT_MS = 15_000

interface ActiveRecording {
  child: ChildProcess
  closed: Promise<void>
}

let active: ActiveRecording | null = null
const recordingListeners: ((recording: boolean) => void)[] = []

export function recordingDirectory(): string {
  return join(app.getPath('videos'), 'Screencasts')
}

export function isRecording(): boolean {
  return active !== null
}

export function onRecordingChanged(listener: (recording: boolean) => void): void {
  recordingListeners.push(listener)
}

function announce(recording: boolean): void {
  for (const listener of recordingListeners) {
    listener(recording)
  }
}

async function hasContent(path: string): Promise<boolean> {
  return stat(path).then(
    (details) => details.size > 0,
    () => false
  )
}

async function finishRecording(path: string, exitCode: number | null, detail: string): Promise<void> {
  if (exitCode !== 0 || !(await hasContent(path))) {
    await rm(path, { force: true })
    notify(uiText().recordingFailed, detail || uiText().recordingStoppedEarly)
    return
  }
  await copyFileToClipboard(path).catch((error: unknown) =>
    console.error('Impossible de copier la vidéo', error)
  )
  const folder = relative(homedir(), recordingDirectory())
  notify(uiText().recordingSaved, uiText().recordingAlsoIn(folder), {
    onClick: () => shell.showItemInFolder(path)
  })
}

function followRecorder(child: ChildProcess, path: string): Promise<void> {
  return new Promise((resolveStarted, rejectStarted) => {
    let started = false
    const errors: Buffer[] = []
    child.stdout?.on('data', (chunk: Buffer) => {
      if (!started && chunk.toString().includes(STARTED_LINE)) {
        started = true
        resolveStarted()
      }
    })
    child.stderr?.on('data', (chunk: Buffer) => errors.push(chunk))
    child.on('error', (error) => errors.push(Buffer.from(error.message)))
    child.on('close', (exitCode) => {
      active = null
      announce(false)
      const detail = Buffer.concat(errors).toString().trim()
      if (started) {
        void finishRecording(path, exitCode, detail)
      } else {
        void rm(path, { force: true })
        rejectStarted(new Error(detail || uiText().recordingStoppedEarly))
      }
    })
  })
}

export async function startRecording(area: RecordingArea): Promise<void> {
  if (active) {
    return
  }
  const missingPackages = await findMissingRecordingPackages()
  if (missingPackages.length > 0) {
    throw new Error(uiText().recordingNeedsPackages(missingPackages))
  }
  const audioMonitor = await heardAudioMonitor()
  const path = await writeTimestampedFile(recordingDirectory(), RECORDING_EXTENSION, '')
  const child = spawn(
    resourcePath('bin', 'kwin-record'),
    [area.x, area.y, area.width, area.height, area.scale].map(String).concat(path, audioMonitor),
    { stdio: ['ignore', 'pipe', 'pipe'] }
  )
  active = { child, closed: new Promise((resolve) => child.once('close', () => resolve())) }
  announce(true)
  await followRecorder(child, path)
}

export async function stopRecording(): Promise<void> {
  if (!active) {
    return
  }
  const { child, closed } = active
  child.kill('SIGINT')
  const forceStop = setTimeout(() => child.kill('SIGKILL'), STOP_TIMEOUT_MS)
  await closed
  clearTimeout(forceStop)
}
