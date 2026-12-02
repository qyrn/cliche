import { parentPort } from 'node:worker_threads'
import { pixelate } from '../shared/pixelate'
import { encodeOpaquePng } from './pngEncoder'
import { cropRgba, shrinkToBgra, type RegionExportJob, type RegionExportReply } from './regionPixels'

const PREVIEW_MAX_WIDTH = 360

function exportRegion(job: RegionExportJob): RegionExportReply {
  try {
    for (const blur of job.blurs) {
      pixelate(job.pixels, job.frameWidth, blur)
    }
    const { width, height } = job.region
    const rgba = cropRgba(job.pixels, job.frameWidth, job.region)
    return {
      id: job.id,
      exported: {
        png: encodeOpaquePng(rgba, width, height),
        preview: shrinkToBgra(rgba, width, height, PREVIEW_MAX_WIDTH)
      }
    }
  } catch (error) {
    return { id: job.id, failure: error instanceof Error ? error.message : String(error) }
  }
}

parentPort?.on('message', (job: RegionExportJob) => parentPort?.postMessage(exportRegion(job)))
