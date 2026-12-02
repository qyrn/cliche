import type { Region } from '../../shared/types'

const BORDER_GAP = 4
const PILL_GAP = 10

interface Size {
  width: number
  height: number
}

export interface Point {
  x: number
  y: number
}

export function borderAround(region: Region): Region {
  return {
    x: region.x - BORDER_GAP,
    y: region.y - BORDER_GAP,
    width: region.width + BORDER_GAP * 2,
    height: region.height + BORDER_GAP * 2
  }
}

export function pillPosition(region: Region, pill: Size, viewport: Size): Point | null {
  const below = region.y + region.height + PILL_GAP
  const above = region.y - PILL_GAP - pill.height
  const y = below + pill.height <= viewport.height ? below : above >= 0 ? above : null
  if (y === null) {
    return null
  }
  const x = Math.min(Math.max(0, region.x + region.width - pill.width), viewport.width - pill.width)
  return { x: Math.max(0, x), y }
}

export function elapsedLabel(milliseconds: number): string {
  const totalSeconds = Math.max(0, Math.floor(milliseconds / 1000))
  const hours = Math.floor(totalSeconds / 3600)
  const minutes = Math.floor((totalSeconds % 3600) / 60)
  const seconds = String(totalSeconds % 60).padStart(2, '0')
  return hours > 0 ? `${hours}:${String(minutes).padStart(2, '0')}:${seconds}` : `${minutes}:${seconds}`
}
