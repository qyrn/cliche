import { mkdir, readdir, rm, writeFile } from 'node:fs/promises'
import { join } from 'node:path'
import { app } from 'electron'
import type { CaptureEntry } from '../shared/types'
import { resolveCapturePath } from './captureStore'

const THUMBNAIL_EXTENSION = '.webp'
const MAX_THUMBNAIL_BYTES = 2 * 1024 * 1024
const WEBP_RIFF_TAG = 'RIFF'
const WEBP_FORMAT_TAG = 'WEBP'

function thumbnailDirectory(): string {
  return join(app.getPath('userData'), 'thumbnails')
}

function thumbnailFileName(entry: CaptureEntry): string {
  return `${entry.name}.${Math.trunc(entry.takenAt)}${THUMBNAIL_EXTENSION}`
}

function toCaptureEntry(name: unknown, takenAt: unknown): CaptureEntry {
  resolveCapturePath(name)
  if (typeof name !== 'string' || typeof takenAt !== 'number' || !Number.isFinite(takenAt) || takenAt < 0) {
    throw new Error('Miniature invalide')
  }
  return { name, takenAt }
}

function isWebp(bytes: Uint8Array): boolean {
  const header = Buffer.from(bytes.subarray(0, 12))
  return (
    header.toString('latin1', 0, 4) === WEBP_RIFF_TAG && header.toString('latin1', 8, 12) === WEBP_FORMAT_TAG
  )
}

export function thumbnailPath(name: unknown, takenAt: unknown): string {
  return join(thumbnailDirectory(), thumbnailFileName(toCaptureEntry(name, takenAt)))
}

export async function saveThumbnail(name: unknown, takenAt: unknown, bytes: unknown): Promise<void> {
  if (!(bytes instanceof Uint8Array) || bytes.length > MAX_THUMBNAIL_BYTES || !isWebp(bytes)) {
    throw new Error('Miniature invalide')
  }
  const path = thumbnailPath(name, takenAt)
  await mkdir(thumbnailDirectory(), { recursive: true })
  await writeFile(path, bytes)
}

export async function forgetStaleThumbnails(entries: CaptureEntry[]): Promise<void> {
  const directory = thumbnailDirectory()
  const kept = new Set(entries.map(thumbnailFileName))
  const files = await readdir(directory).catch(() => [])
  await Promise.all(
    files.filter((file) => !kept.has(file)).map((file) => rm(join(directory, file), { force: true }))
  )
}
