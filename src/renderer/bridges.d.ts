import type { HistoryBridge, IndicatorBridge, OverlayBridge } from '../shared/types'

declare global {
  interface Window {
    overlay: OverlayBridge
    captures: HistoryBridge
    indicator: IndicatorBridge
  }
}
