import type { Region } from '../shared/types'
import { toRegionWithin } from './frameRegion'
import { personalInfoAreas } from './personalInfo'
import { exportRegion } from './regionExport'
import type { CapturedFrame } from './screenGrab'
import { recognizeWords } from './textRecognition'

export async function scanFrameForPersonalInfo(frame: CapturedFrame, payload: unknown): Promise<Region[]> {
  const zone = toRegionWithin(payload, frame)
  const { png } = await exportRegion(frame, { region: zone, blurs: [] })
  const words = await recognizeWords(png)
  return personalInfoAreas(words, zone)
}
