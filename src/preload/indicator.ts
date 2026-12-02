import { contextBridge, ipcRenderer } from 'electron'
import { IpcChannel, type IndicatorBridge, type IndicatorState } from '../shared/types'

const indicatorBridge: IndicatorBridge = {
  onShow: (listener) => {
    ipcRenderer.on(IpcChannel.IndicatorShow, (_event, state: IndicatorState) => listener(state))
  }
}

contextBridge.exposeInMainWorld('indicator', indicatorBridge)
