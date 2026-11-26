// @ts-check

/**
 * @typedef {object} Input
 * @property {() => { x: number, y: number }} move - Movement intent. `x` is right and
 *   `y` is forward, each in `[-1, 1]`.
 * @property {() => boolean} running - True while a Shift key is held.
 * @property {() => number} depth - Which way a swimmer wants to go: 1 to dive while C is
 *   held, -1 to rise while Space is held, otherwise 0.
 * @property {() => { dx: number, dy: number, wheel: number }} takeLook - Pointer drag and
 *   scroll gathered since the last call. Calling it resets them.
 * @property {(handler: (key: string) => void) => void} onKey - Called once per key press
 *   with the pressed key's `code`.
 */

/**
 * Gathers keyboard, pointer and scroll input for the avatar and camera.
 *
 * @param {HTMLElement} element - Element that receives pointer and scroll input.
 * @returns {Input} Polled input state.
 */
export function createInput(element) {
  /** @type {Set<string>} */
  const held = new Set()
  /** @type {((key: string) => void)[]} */
  const handlers = []
  const look = { dx: 0, dy: 0, wheel: 0 }
  let dragging = false

  window.addEventListener('keydown', (event) => {
    if (event.code === 'Space') {
      event.preventDefault()
    }

    if (!event.repeat) {
      handlers.forEach((handler) => handler(event.code))
    }

    held.add(event.code)
  })
  window.addEventListener('keyup', (event) => held.delete(event.code))
  window.addEventListener('blur', () => held.clear())

  element.addEventListener('pointerdown', (event) => {
    dragging = true
    element.setPointerCapture(event.pointerId)
    element.style.cursor = 'grabbing'
  })
  element.addEventListener('pointerup', (event) => {
    dragging = false
    element.releasePointerCapture(event.pointerId)
    element.style.cursor = 'grab'
  })
  element.addEventListener('pointermove', (event) => {
    if (dragging) {
      look.dx += event.movementX
      look.dy += event.movementY
    }
  })
  element.addEventListener('wheel', (event) => {
    event.preventDefault()
    look.wheel += event.deltaY
  }, { passive: false })

  const axis = (/** @type {string[]} */ positive, /** @type {string[]} */ negative) =>
    (positive.some((code) => held.has(code)) ? 1 : 0)
    - (negative.some((code) => held.has(code)) ? 1 : 0)

  return {
    move: () => ({
      x: axis(['KeyD', 'ArrowRight'], ['KeyA', 'ArrowLeft']),
      y: axis(['KeyW', 'ArrowUp'], ['KeyS', 'ArrowDown']),
    }),
    running: () => held.has('ShiftLeft') || held.has('ShiftRight'),
    depth: () => axis(['KeyC'], ['Space']),
    takeLook: () => {
      const taken = { ...look }

      look.dx = 0
      look.dy = 0
      look.wheel = 0

      return taken
    },
    onKey: (handler) => handlers.push(handler),
  }
}
