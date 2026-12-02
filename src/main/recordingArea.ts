import type { Region } from '../shared/types'

const MIN_LOGICAL_SIDE = 2

export interface RecordingArea {
  x: number
  y: number
  width: number
  height: number
  scale: number
}

export function recordingAreaOf(region: Region, frameWidth: number, screen: Region): RecordingArea | null {
  const scale = frameWidth / screen.width
  const left = Math.round(region.x / scale)
  const top = Math.round(region.y / scale)
  const width = Math.round((region.x + region.width) / scale) - left
  const height = Math.round((region.y + region.height) / scale) - top
  if (width < MIN_LOGICAL_SIDE || height < MIN_LOGICAL_SIDE) {
    return null
  }
  return { x: screen.x + left, y: screen.y + top, width, height, scale }
}
