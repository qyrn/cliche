import type { ExportRequest, Region } from '../shared/types'
import type { CapturedFrame } from './screenGrab'

const MAX_BLURS = 500

function isRegion(value: unknown): value is Region {
  if (typeof value !== 'object' || value === null) {
    return false
  }
  const candidate: Partial<Record<keyof Region, unknown>> = value
  return [candidate.x, candidate.y, candidate.width, candidate.height].every(Number.isInteger)
}

export function toRegionWithin(payload: unknown, frame: Pick<CapturedFrame, 'width' | 'height'>): Region {
  if (
    !isRegion(payload) ||
    payload.x < 0 ||
    payload.y < 0 ||
    payload.width < 1 ||
    payload.height < 1 ||
    payload.x + payload.width > frame.width ||
    payload.y + payload.height > frame.height
  ) {
    throw new Error('Zone de capture invalide')
  }
  return payload
}

export function toExportRequestWithin(
  payload: unknown,
  frame: Pick<CapturedFrame, 'width' | 'height'>
): ExportRequest {
  if (
    typeof payload !== 'object' ||
    payload === null ||
    !('region' in payload) ||
    !('blurs' in payload) ||
    !Array.isArray(payload.blurs) ||
    payload.blurs.length > MAX_BLURS
  ) {
    throw new Error('Demande de capture invalide')
  }
  return {
    region: toRegionWithin(payload.region, frame),
    blurs: payload.blurs.map((blur: unknown) => toRegionWithin(blur, frame))
  }
}
