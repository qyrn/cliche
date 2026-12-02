import { pathToFileURL } from 'node:url'
import { net, protocol } from 'electron'
import { resolveCapturePath } from './captureStore'
import { thumbnailPath } from './thumbnailStore'

const CAPTURE_SCHEME = 'capture'
const NOT_FOUND = 404

function filePathOf(url: URL): string {
  const [name, takenAt] = url.pathname.slice(1).split('/').map(decodeURIComponent)
  if (url.host === 'thumb') {
    return thumbnailPath(name, Number(takenAt))
  }
  return resolveCapturePath(name)
}

export function declareCaptureScheme(): void {
  protocol.registerSchemesAsPrivileged([
    {
      scheme: CAPTURE_SCHEME,
      privileges: { standard: true, secure: true, supportFetchAPI: true, corsEnabled: true }
    }
  ])
}

export function serveCaptureFiles(): void {
  protocol.handle(CAPTURE_SCHEME, async (request) => {
    try {
      const file = await net.fetch(pathToFileURL(filePathOf(new URL(request.url))).toString())
      if (!file.ok) {
        return new Response(null, { status: NOT_FOUND })
      }
      const headers = new Headers(file.headers)
      headers.set('Access-Control-Allow-Origin', '*')
      return new Response(file.body, { status: file.status, headers })
    } catch {
      return new Response(null, { status: NOT_FOUND })
    }
  })
}
