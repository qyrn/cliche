import type { Region } from '../shared/types'

export interface BgraImage {
  bgra: Uint8Array
  width: number
  height: number
}

export function cropRgba(pixels: Uint8Array, frameWidth: number, region: Region): Buffer {
  const rowBytes = region.width * 4
  const cropped = Buffer.allocUnsafe(rowBytes * region.height)
  for (let row = 0; row < region.height; row++) {
    const start = ((region.y + row) * frameWidth + region.x) * 4
    cropped.set(pixels.subarray(start, start + rowBytes), row * rowBytes)
  }
  return cropped
}

export function shrinkToBgra(rgba: Uint8Array, width: number, height: number, maxWidth: number): BgraImage {
  const scale = Math.min(1, maxWidth / width)
  const targetWidth = Math.max(1, Math.round(width * scale))
  const targetHeight = Math.max(1, Math.round(height * scale))
  const bgra = Buffer.alloc(targetWidth * targetHeight * 4)
  for (let targetY = 0; targetY < targetHeight; targetY++) {
    const top = Math.floor((targetY * height) / targetHeight)
    const bottom = Math.max(top + 1, Math.floor(((targetY + 1) * height) / targetHeight))
    for (let targetX = 0; targetX < targetWidth; targetX++) {
      const left = Math.floor((targetX * width) / targetWidth)
      const right = Math.max(left + 1, Math.floor(((targetX + 1) * width) / targetWidth))
      let red = 0
      let green = 0
      let blue = 0
      for (let y = top; y < bottom; y++) {
        for (let x = left; x < right; x++) {
          const source = (y * width + x) * 4
          red += rgba[source] ?? 0
          green += rgba[source + 1] ?? 0
          blue += rgba[source + 2] ?? 0
        }
      }
      const count = (bottom - top) * (right - left)
      const target = (targetY * targetWidth + targetX) * 4
      bgra[target] = Math.round(blue / count)
      bgra[target + 1] = Math.round(green / count)
      bgra[target + 2] = Math.round(red / count)
      bgra[target + 3] = 0xff
    }
  }
  return { bgra, width: targetWidth, height: targetHeight }
}

export interface RegionExportJob {
  id: number
  pixels: Uint8Array
  frameWidth: number
  region: Region
  blurs: Region[]
}

export interface ExportedRegion {
  png: Uint8Array
  preview: BgraImage
}

export type RegionExportReply = { id: number; exported: ExportedRegion } | { id: number; failure: string }
