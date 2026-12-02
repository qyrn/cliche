import { Worker } from 'node:worker_threads'
import type { ExportRequest } from '../shared/types'
import type { BgraImage, RegionExportReply } from './regionPixels'
import regionExportWorkerPath from './regionExportWorker?modulePath'
import type { CapturedFrame } from './screenGrab'

export interface ExportedCapture {
  png: Buffer
  preview: BgraImage
}

interface PendingExport {
  resolve: (exported: ExportedCapture) => void
  reject: (error: Error) => void
}

const pendingExports = new Map<number, PendingExport>()
let worker: Worker | null = null
let nextJobId = 0

function settle(reply: RegionExportReply): void {
  const pending = pendingExports.get(reply.id)
  pendingExports.delete(reply.id)
  if ('failure' in reply) {
    pending?.reject(new Error(reply.failure))
  } else {
    const { png, preview } = reply.exported
    pending?.resolve({ png: Buffer.from(png.buffer, png.byteOffset, png.byteLength), preview })
  }
}

function failEverything(error: Error): void {
  for (const pending of pendingExports.values()) {
    pending.reject(error)
  }
  pendingExports.clear()
}

function exportWorker(): Worker {
  if (worker) {
    return worker
  }
  const created = new Worker(regionExportWorkerPath)
  const forget = (error: Error): void => {
    if (worker === created) {
      worker = null
    }
    failEverything(error)
  }
  created.on('message', settle)
  created.on('error', forget)
  created.on('exit', () => forget(new Error("L'export de la capture s'est arrêté")))
  created.unref()
  worker = created
  return created
}

export function exportRegion(frame: CapturedFrame, request: ExportRequest): Promise<ExportedCapture> {
  const id = nextJobId++
  return new Promise((resolve, reject) => {
    pendingExports.set(id, { resolve, reject })
    exportWorker().postMessage({ id, pixels: frame.pixels, frameWidth: frame.width, ...request })
  })
}
