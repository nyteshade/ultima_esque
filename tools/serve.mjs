// @ts-check

import { createReadStream } from 'node:fs'
import { stat } from 'node:fs/promises'
import { createServer } from 'node:http'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { own } from '../shared/own.mjs'

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..')
const PORT = Number(process.env.PORT ?? 5173)

/** Folders the server will hand out. Everything else is a 404. */
const SERVED = ['renderer', 'shared', 'build', 'node_modules/three']

/** @type {Record<string, string>} */
const TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.png': 'image/png',
}

const server = createServer(async (request, response) => {
  const url = new URL(request.url ?? '/', 'http://localhost')
  const pathname = decodeURIComponent(url.pathname)
  const relative = pathname === '/'
    ? 'renderer/index.html'
    : path.normalize(pathname).replace(/^[/\\]+/, '')
  const file = path.join(ROOT, relative)
  const allowed = SERVED.some((folder) => relative === folder || relative.startsWith(`${folder}/`))

  try {
    if (!allowed || !file.startsWith(ROOT + path.sep) || !(await stat(file)).isFile()) {
      throw new Error('not served')
    }

    response.writeHead(200, {
      'Content-Type': own(TYPES, path.extname(file)) ?? 'application/octet-stream',
      'Cache-Control': 'no-store',
    })
    createReadStream(file).pipe(response)
  }
  catch {
    response.writeHead(404, { 'Content-Type': 'text/plain; charset=utf-8' })
    response.end('Not found\n')
  }
})

server.listen(PORT, '127.0.0.1', () => {
  console.log(`serving http://127.0.0.1:${PORT}/`)
})
