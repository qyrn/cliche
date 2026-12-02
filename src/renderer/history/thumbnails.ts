import type { CaptureEntry } from '../../shared/types'

const THUMBNAIL_BOX_WIDTH = 512
const THUMBNAIL_BOX_HEIGHT = 320
const THUMBNAIL_QUALITY = 0.82

interface PendingThumbnail {
  entry: CaptureEntry
  image: HTMLImageElement
}

const pending: PendingThumbnail[] = []
let working = false

function encoded(value: string): string {
  return encodeURIComponent(value)
}

export function captureUrl(name: string): string {
  return `capture://shot/${encoded(name)}`
}

function thumbnailUrl(entry: CaptureEntry): string {
  return `capture://thumb/${encoded(entry.name)}/${Math.trunc(entry.takenAt)}`
}

async function renderThumbnail(entry: CaptureEntry): Promise<Blob> {
  const response = await fetch(captureUrl(entry.name))
  if (!response.ok) {
    throw new Error(`Capture introuvable : ${entry.name}`)
  }
  const bitmap = await createImageBitmap(await response.blob())
  try {
    const scale = Math.min(1, THUMBNAIL_BOX_WIDTH / bitmap.width, THUMBNAIL_BOX_HEIGHT / bitmap.height)
    const canvas = new OffscreenCanvas(
      Math.max(1, Math.round(bitmap.width * scale)),
      Math.max(1, Math.round(bitmap.height * scale))
    )
    const context = canvas.getContext('2d')
    if (!context) {
      throw new Error('Canvas indisponible')
    }
    context.imageSmoothingQuality = 'high'
    context.drawImage(bitmap, 0, 0, canvas.width, canvas.height)
    return await canvas.convertToBlob({ type: 'image/webp', quality: THUMBNAIL_QUALITY })
  } finally {
    bitmap.close()
  }
}

function showBlob(image: HTMLImageElement, blob: Blob): void {
  const url = URL.createObjectURL(blob)
  image.addEventListener('load', () => URL.revokeObjectURL(url), { once: true })
  image.src = url
}

async function drainPending(): Promise<void> {
  if (working) {
    return
  }
  working = true
  for (let next = pending.shift(); next; next = pending.shift()) {
    if (!next.image.isConnected) {
      continue
    }
    try {
      const blob = await renderThumbnail(next.entry)
      showBlob(next.image, blob)
      await window.captures.saveThumbnail(next.entry, new Uint8Array(await blob.arrayBuffer()))
    } catch (error) {
      console.error(`Miniature impossible pour ${next.entry.name}`, error)
      next.image.src = captureUrl(next.entry.name)
    }
  }
  working = false
}

export function showThumbnail(image: HTMLImageElement, entry: CaptureEntry): void {
  image.addEventListener(
    'error',
    () => {
      pending.push({ entry, image })
      void drainPending()
    },
    { once: true }
  )
  image.src = thumbnailUrl(entry)
}
