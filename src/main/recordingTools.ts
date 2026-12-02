import { execFile } from 'node:child_process'
import { isCommandNotFound } from './systemTools'

const GSTREAMER_PACKAGE = 'gstreamer'
const ELEMENT_PACKAGES = {
  pipewiresrc: 'gst-plugin-pipewire',
  videoconvert: 'gst-plugins-base',
  videoscale: 'gst-plugins-base',
  x264enc: 'gst-plugins-ugly',
  mp4mux: 'gst-plugins-good',
  pulsesrc: 'gst-plugins-good',
  audioconvert: 'gst-plugins-base',
  audioresample: 'gst-plugins-base',
  avenc_aac: 'gst-libav'
} as const

type ElementCheck = 'present' | 'missing' | 'no-gstreamer'

function checkElement(element: string): Promise<ElementCheck> {
  return new Promise((resolve) => {
    execFile('gst-inspect-1.0', ['--exists', element], (error) => {
      if (isCommandNotFound(error)) {
        resolve('no-gstreamer')
      } else {
        resolve(error ? 'missing' : 'present')
      }
    })
  })
}

export async function findMissingRecordingPackages(): Promise<string[]> {
  const elements = Object.keys(ELEMENT_PACKAGES) as (keyof typeof ELEMENT_PACKAGES)[]
  const checks = await Promise.all(elements.map(checkElement))
  if (checks.includes('no-gstreamer')) {
    return [GSTREAMER_PACKAGE, ...new Set(Object.values(ELEMENT_PACKAGES))]
  }
  return [
    ...new Set(
      elements
        .filter((_element, index) => checks[index] === 'missing')
        .map((element) => ELEMENT_PACKAGES[element])
    )
  ]
}
