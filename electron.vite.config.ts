import { resolve } from 'node:path'
import { defineConfig } from 'electron-vite'
import type { Plugin } from 'vite'

const relaxCspForDevServer: Plugin = {
  name: 'relax-csp-for-dev-server',
  apply: 'serve',
  transformIndexHtml: (html) =>
    html.includes('connect-src ')
      ? html
          .replace("style-src 'self'", "style-src 'self' 'unsafe-inline'")
          .replace('connect-src ', 'connect-src ws: ')
      : html.replace("style-src 'self'", "style-src 'self' 'unsafe-inline'; connect-src ws:")
}

export default defineConfig({
  main: {},
  preload: {
    build: {
      isolatedEntries: true,
      rollupOptions: {
        input: {
          overlay: resolve(import.meta.dirname, 'src/preload/overlay.ts'),
          history: resolve(import.meta.dirname, 'src/preload/history.ts'),
          indicator: resolve(import.meta.dirname, 'src/preload/indicator.ts')
        },
        output: { format: 'cjs', entryFileNames: '[name].cjs' }
      }
    }
  },
  renderer: {
    root: 'src/renderer',
    plugins: [relaxCspForDevServer],
    build: {
      rollupOptions: {
        input: {
          overlay: resolve(import.meta.dirname, 'src/renderer/overlay/index.html'),
          history: resolve(import.meta.dirname, 'src/renderer/history/index.html'),
          indicator: resolve(import.meta.dirname, 'src/renderer/indicator/index.html')
        }
      }
    }
  }
})
