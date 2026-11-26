// @ts-check

/**
 * @typedef {object} PaintedRect
 * @property {number} x - Left edge, in canvas pixels.
 * @property {number} y - Top edge, in canvas pixels.
 * @property {number} width - Width, in canvas pixels.
 * @property {number} height - Height, in canvas pixels.
 * @property {unknown} fillStyle - What it was filled with: a color string or a gradient.
 * @property {number} globalAlpha - The context's opacity at the time, 0–1.
 */

/**
 * @typedef {object} FakeGradient
 * @property {number[]} from - The arguments the gradient was created with.
 * @property {[number, string][]} stops - Each color stop: its offset, 0–1, and its color.
 */

/**
 * @typedef {object} FakeCanvas
 * @property {number} width - Width, in pixels, as the renderer set it.
 * @property {number} height - Height, in pixels, as the renderer set it.
 * @property {PaintedRect[]} rects - Every `fillRect`, in the order it was called.
 * @property {FakeGradient[]} gradients - Every gradient created, in order.
 * @property {{ name: string, args: unknown[], fillStyle: unknown }[]} calls - Every other
 *   drawing call (paths, fills, clearing), in order, with the fill color at the time.
 */

/**
 * Puts a stand-in for the browser's `document` in place, whose canvases paint nothing
 * and remember what they were asked to paint.
 *
 * `renderer/sky.js` and `renderer/moon.js` paint the star field, the glow, the haze and
 * the moon's face onto canvases, and the weather's modules make canvases as they load.
 * Node has no canvas, so none of them can run there as they are. With this stand-in they
 * run unchanged, and a fixture can read back which stars were asked for, which color
 * stops the gradients were given and which shapes were filled: the part a port has to
 * reproduce.
 *
 * A canvas made while the stand-in was in place keeps working after `remove`.
 *
 * @returns {{ canvases: FakeCanvas[], remove: () => void }} Every canvas created so far,
 *   in order, and a function that puts back whatever `document` was there before.
 */
export function fakeDocument() {
  /** @type {FakeCanvas[]} */
  const canvases = []
  const scope = /** @type {any} */ (globalThis)
  const before = scope.document

  scope.document = {
    createElement: () => {
      /** @type {FakeCanvas} */
      const canvas = { width: 0, height: 0, rects: [], gradients: [], calls: [] }
      /** @param {number[]} from @returns {FakeGradient} */
      const gradient = (from) => {
        /** @type {FakeGradient & { addColorStop: (offset: number, color: string) => void }} */
        const made = {
          from,
          stops: [],
          addColorStop: (offset, color) => {
            made.stops.push([offset, color])
          },
        }

        canvas.gradients.push(made)

        return made
      }
      /** @type {Record<string, unknown>} */
      const context = {
        fillStyle: '#000000',
        globalAlpha: 1,
        globalCompositeOperation: 'source-over',
        createLinearGradient: (/** @type {number[]} */ ...from) => gradient(from),
        createRadialGradient: (/** @type {number[]} */ ...from) => gradient(from),
        // Pixels that can be written and are never shown.
        createImageData: (/** @type {number} */ width, /** @type {number} */ height) =>
          ({ width, height, data: new Uint8ClampedArray(width * height * 4) }),
        getImageData: (
          /** @type {number} */ _x,
          /** @type {number} */ _y,
          /** @type {number} */ width,
          /** @type {number} */ height,
        ) => ({ width, height, data: new Uint8ClampedArray(width * height * 4) }),
        fillRect: (
          /** @type {number} */ x,
          /** @type {number} */ y,
          /** @type {number} */ width,
          /** @type {number} */ height,
        ) => {
          canvas.rects.push({
            x, y, width, height, fillStyle: context.fillStyle, globalAlpha: context.globalAlpha,
          })
        },
      }
      const painted = new Proxy(context, {
        get: (target, name) => (name in target
          ? target[/** @type {string} */ (name)]
          : (/** @type {unknown[]} */ ...args) => {
            canvas.calls.push({ name: String(name), args, fillStyle: target.fillStyle })
          }),
      })

      canvases.push(canvas)

      return Object.assign(canvas, { getContext: () => painted })
    },
  }

  return {
    canvases,
    remove: () => {
      scope.document = before
    },
  }
}
