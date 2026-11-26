// @ts-check

import { registerHooks } from 'node:module'
import path from 'node:path'
import { pathToFileURL } from 'node:url'
import { ROOT } from './paths.mjs'

/**
 * Folders the browser is served at the root of the site, so that `/shared/wrap.mjs` in a
 * renderer module is `shared/wrap.mjs` of this checkout. The same folders as the first
 * two of `SERVED` in `tools/serve.mjs`.
 */
const ROOT_FOLDERS = ['/shared/', '/renderer/']

/**
 * What the browser loads when a renderer module imports `three`: the build with the node
 * materials, which the page's import map in `renderer/index.html` names. Node on its own
 * would load the core build, where `MeshStandardNodeMaterial` and its like do not exist,
 * and the modules that make such materials as they load (the sky's and the weather's)
 * would fail.
 */
const THREE_AS_THE_PAGE_MAPS_IT = 'three/webgpu'

/**
 * Lets Node load the renderer modules that import by the browser's root path.
 *
 * `renderer/collision.js`, `prop-colliders.js`, `terrain/ground-color.js`, `daylight.js`
 * and others import `/shared/…`. The browser asks the server for that; Node would look
 * at the root of the disk and find nothing. After this call such an import is resolved
 * inside the checkout, as `tools/serve.mjs` serves it and as `tests/imports.test.mjs`
 * reads it, and the modules run unchanged. `three` is resolved as the page's import map
 * resolves it, for the same reason.
 *
 * It takes effect for modules loaded after the call, so the fixture generator calls it
 * before it imports any case file.
 */
export function serveRootImports() {
  registerHooks({
    resolve(specifier, context, nextResolve) {
      if (ROOT_FOLDERS.some((folder) => specifier.startsWith(folder))) {
        return nextResolve(pathToFileURL(path.join(ROOT, specifier)).href, context)
      }

      if (specifier === 'three') {
        return nextResolve(THREE_AS_THE_PAGE_MAPS_IT, context)
      }

      return nextResolve(specifier, context)
    },
  })
}
