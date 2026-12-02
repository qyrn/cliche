import { mkdir } from 'node:fs/promises'
import { Menu, Tray, shell } from 'electron'
import { canLaunchAtLogin, isLaunchedAtLogin, setLaunchAtLogin } from './autostart'
import { captureDirectory } from './captureStore'
import { startCapture } from './captureFlow'
import { showHistoryWindow } from './historyWindow'
import { resourcePath } from './resourcePath'
import { isRecording, onRecordingChanged, recordingDirectory, stopRecording } from './screenRecorder'
import { uiText } from './uiText'

let tray: Tray | null = null
let launchedAtLogin = false
let quitApp: () => void = () => undefined

function changeLaunchAtLogin(enabled: boolean): void {
  launchedAtLogin = enabled
  setLaunchAtLogin(enabled).catch((error: unknown) =>
    console.error('Impossible de changer le lancement au démarrage', error)
  )
}

async function openVideos(): Promise<void> {
  await mkdir(recordingDirectory(), { recursive: true })
  await shell.openPath(recordingDirectory())
}

function trayMenu(recording: boolean): Menu {
  const text = uiText()
  return Menu.buildFromTemplate([
    recording
      ? { label: text.trayStopRecording, click: () => void stopRecording() }
      : { label: text.trayCapture, click: () => void startCapture() },
    { label: text.trayHistory, click: showHistoryWindow },
    { label: text.trayOpenFolder, click: () => void shell.openPath(captureDirectory()) },
    { label: text.trayOpenVideos, click: () => void openVideos() },
    { type: 'separator' },
    {
      label: text.trayLaunchAtLogin,
      type: 'checkbox',
      checked: launchedAtLogin,
      visible: canLaunchAtLogin(),
      click: (item) => changeLaunchAtLogin(item.checked)
    },
    { label: text.trayQuit, click: quitApp }
  ])
}

function showRecordingState(recording: boolean): void {
  tray?.setImage(resourcePath('tray', recording ? 'tray-recording.png' : 'tray.png'))
  tray?.setToolTip(recording ? uiText().trayRecordingTooltip : 'cliché')
  tray?.setContextMenu(trayMenu(recording))
}

export async function createTray(onQuit: () => void): Promise<void> {
  launchedAtLogin = canLaunchAtLogin() && (await isLaunchedAtLogin())
  quitApp = onQuit
  tray = new Tray(resourcePath('tray', 'tray.png'))
  tray.on('click', () => {
    if (isRecording()) {
      void stopRecording()
    } else {
      showHistoryWindow()
    }
  })
  showRecordingState(false)
  onRecordingChanged(showRecordingState)
}
