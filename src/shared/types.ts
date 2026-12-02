export const IpcChannel = {
  OverlayFrame: 'overlay:frame',
  OverlayFrameDrawn: 'overlay:frame-drawn',
  OverlayCopy: 'overlay:copy',
  OverlayReadText: 'overlay:read-text',
  OverlayRecord: 'overlay:record',
  OverlayFindPersonalInfo: 'overlay:find-personal-info',
  OverlayDismiss: 'overlay:dismiss',
  HistoryList: 'history:list',
  HistoryCopyImage: 'history:copy-image',
  HistoryReadText: 'history:read-text',
  HistoryOpen: 'history:open',
  HistoryOpenFolder: 'history:open-folder',
  HistoryTrash: 'history:trash',
  HistoryStartDrag: 'history:start-drag',
  HistoryTexts: 'history:texts',
  HistorySaveThumbnail: 'history:save-thumbnail',
  HistoryTextsRead: 'history:texts-read',
  HistoryChanged: 'history:changed',
  IndicatorShow: 'indicator:show'
} as const

export interface ScreenFrame {
  width: number
  height: number
  pixels: Uint8Array
  windows: Region[]
}

export interface Region {
  x: number
  y: number
  width: number
  height: number
}

export interface ExportRequest {
  region: Region
  blurs: Region[]
}

export interface KnownTexts {
  texts: Record<string, string>
  remaining: number
}

export interface CaptureEntry {
  name: string
  takenAt: number
}

export interface OverlayBridge {
  onFrame(listener: (frame: ScreenFrame) => void): void
  frameDrawn(): void
  copy(request: ExportRequest): void
  readText(request: ExportRequest): void
  record(region: Region): void
  findPersonalInfo(zone: Region): Promise<Region[]>
  dismiss(): void
}

export interface IndicatorState {
  region: Region
  startedAt: number
}

export interface IndicatorBridge {
  onShow(listener: (state: IndicatorState) => void): void
}

export interface HistoryBridge {
  list(): Promise<CaptureEntry[]>
  copyImage(name: string): Promise<void>
  readText(name: string): Promise<string>
  open(name: string): Promise<void>
  openFolder(): Promise<void>
  trash(name: string): Promise<void>
  startDrag(name: string): void
  texts(): Promise<KnownTexts>
  saveThumbnail(entry: CaptureEntry, webp: Uint8Array): Promise<void>
  onTextsRead(listener: (update: KnownTexts) => void): void
  onChanged(listener: () => void): void
}
