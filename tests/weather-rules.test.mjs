// @ts-check

import assert from 'node:assert/strict'
import { test } from 'node:test'
import * as THREE from 'three'
import { LONGEST_STEP } from '../renderer/frame-step.js'
import { DRY_SECONDS, SOAK_SECONDS, wetnessAfter } from '../renderer/terrain/wet-ground.js'
import {
  AURORA_FROM_LATITUDE, AURORA_FULL_FROM_LATITUDE, auroraStrength, CURTAINS, curtainFold,
  curtainGlow, curtainPlace, rayGlows, RAYS,
} from '../renderer/weather/aurora-curtains.js'
import {
  BOLT_FAR, BOLT_NEAR, BOLT_TOP, boltFoot, boltGlow, KINKS, layBolt,
} from '../renderer/weather/bolt-path.js'
import {
  CLOUD_CLEAR_FROM, CLOUD_HEIGHT, cloudEdgeFor, cloudLayerHeight, cloudOpacity, cloudRimAlpha,
  cloudTint, cloudUnderside,
} from '../renderer/weather/cloud-look.js'
import {
  CLOUD_DRIFT, CLOUD_TEXELS, CLOUD_TILE, cloudLookup, cloudPixel, cloudTiles,
} from '../renderer/weather/cloud-pattern.js'
import {
  cloudShadowLight, cloudShadowOffset, cloudShadowReach, cloudShadowStrength,
} from '../renderer/weather/cloud-shadow.js'
import {
  createLightning, FIRST_WAIT, FLASH_LIFE, STRIKE_WAIT, THUNDER_DELAY,
} from '../renderer/weather/lightning.js'
import {
  BOW_BANDS, BOW_EDGE, BOW_INNER, BOW_OUTER, BOW_REACH, bowColor, bowGlow, bowMiddle,
  bowStrength, showersAfter, SHOWER_LINGERS,
} from '../renderer/weather/rainbow-bow.js'
import {
  createRainfall, DROP_COUNT, dropCount, FALL_HEIGHT, FALL_REACH, SHOWN_STRIDE, streakLean,
  whatFalls,
} from '../renderer/weather/rainfall.js'
import {
  createShootingStars, FIRST_STAR_WAIT, STAR_LIFE, STAR_REACH, STAR_RUN, starPlace,
  starryNight,
} from '../renderer/weather/shooting-star.js'
import {
  createWeather, kindFor, ODDS, SPELL, TURN, TURN_PACE, WEATHER,
} from '../renderer/weather/weather.js'
import { DOWNWIND } from '../renderer/weather/wind.js'
import { mulberry32 } from '../shared/rng.mjs'
import { serveRootImports } from '../tools/fixtures/browser-root.mjs'

// The daylight imports `/shared/…` as the browser does; this lets Node resolve that, and
// must come before it is loaded.
serveRootImports()

const { createDaylight } = await import('../renderer/daylight.js')

/** A frame at sixty a second, in seconds. */
const FRAME = 1 / 60

/** Frame lengths no rule may add up: not a number, endless either way, and backwards. */
const NO_FRAMES = [NaN, Infinity, -Infinity, -0.5]

/**
 * @param {() => number} random - A source of numbers.
 * @returns {{ random: () => number, draws: () => number }} The same source, counting how
 *   often it is asked.
 */
function counted(random) {
  let draws = 0

  return {
    random: () => {
      draws++

      return random()
    },
    draws: () => draws,
  }
}

test('the weather changes by itself to the kind the odds give, at each boundary', () => {
  assert.deepEqual(
    [0, 0.44999, 0.45, 0.71999, 0.72, 0.86999, 0.87, 0.93999, 0.94, 0.99999].map(kindFor),
    [0, 0, 1, 1, 2, 2, 3, 3, 4, 4],
  )
  assert.equal(kindFor(NaN), ODDS.length)
})

test('weather holds for a spell, then turns, and takes its draws from the source given', () => {
  const source = counted(mulberry32(7))
  const weather = createWeather(source.random)

  // A quarter of a second is a whole number of them in a spell, and adds up exactly.
  const quarter = 0.25
  const frames = SPELL[0] / quarter

  assert.equal(LONGEST_STEP, 0.1, 'a quarter second is two and a half longest steps')

  for (let frame = 0; frame < (frames - 1) * 2.5; frame++) {
    weather.update(LONGEST_STEP)
  }

  assert.equal(source.draws(), 0, 'nothing is drawn while the first spell lasts')

  for (let frame = 0; frame < 4; frame++) {
    weather.update(LONGEST_STEP)
  }

  assert.equal(source.draws(), 2, 'the new kind and how long it lasts')

  // The same seed gives the same weather.
  const again = createWeather(mulberry32(7))

  for (let frame = 0; frame < frames * 2.5 + 2; frame++) {
    again.update(LONGEST_STEP)
  }

  assert.equal(again.name(), weather.name())
  assert.equal(typeof createWeather().name(), 'string', 'Math.random serves when none is given')
})

test('weather that would bring rain reaches parched country as a dry wind', () => {
  const weather = createWeather(mulberry32(1))

  weather.next()
  weather.next()
  assert.equal(weather.name(), 'rain')

  let conditions = weather.update(0, 1)

  for (let frame = 0; frame < 600; frame++) {
    conditions = weather.update(0.1, 1)
  }

  assert.equal(weather.name(), 'dry wind')
  assert.ok(conditions.fall < WEATHER.rain.fall * 0.13, 'almost no rain falls')
  assert.ok(Math.abs(conditions.wind - WEATHER.rain.wind) < 1e-9, 'the wind is spared nothing')
})

test('the wind is a unit vector, near enough, and carries the clouds its own way', () => {
  assert.ok(Math.abs(Math.hypot(DOWNWIND.x, DOWNWIND.z) - 1) < 1e-3)

  const tiles = [CLOUD_TILE, CLOUD_TILE]
  const [u0, v0] = cloudLookup(100, 200, 0, tiles)
  const [u1, v1] = cloudLookup(100, 200, 10, tiles)

  assert.deepEqual([u0, v0], [100 / CLOUD_TILE, 200 / CLOUD_TILE])
  // A lookup that moves upwind is a pattern that moves downwind.
  assert.ok(Math.abs((u0 - u1) - 10 * CLOUD_DRIFT * DOWNWIND.x) < 1e-12)
  assert.ok(Math.abs((v0 - v1) - 10 * CLOUD_DRIFT * DOWNWIND.z) < 1e-12)
})

test('every texel of the cloud map is four whole bytes, a little bluer than gray', () => {
  const thick = new Set()

  for (let y = 0; y < CLOUD_TEXELS; y += 37) {
    for (let x = 0; x < CLOUD_TEXELS; x += 41) {
      const [red, green, blue, alpha] = cloudPixel(x / CLOUD_TEXELS, y / CLOUD_TEXELS)

      assert.ok([red, green, blue, alpha].every((byte) =>
        Number.isInteger(byte) && byte >= 0 && byte <= 255))
      assert.ok(red >= 232 && red === green)
      assert.equal(blue, Math.min(255, red + 4))
      thick.add(alpha)
    }
  }

  assert.ok(thick.size > 50, 'the thickness varies across the map')
})

test('clouds grow with the cover, darken toward rain and thin out at the rim', () => {
  assert.equal(cloudEdgeFor(0), 1)
  assert.equal(cloudEdgeFor(1), 0.25)
  assert.ok(cloudEdgeFor(0.2) < cloudEdgeFor(0.1))
  assert.deepEqual(cloudTint(0, 1).toArray(), [1, 1, 1])
  assert.deepEqual(cloudTint(0, 0.5).toArray(), [0.5, 0.5, 0.5])
  assert.ok(cloudTint(1, 1).r < 0.2, 'rain cloud is dark')
  assert.deepEqual(
    [0, CLOUD_CLEAR_FROM, CLOUD_CLEAR_FROM + 1e-9, 1].map(cloudRimAlpha),
    [1, 1, 0, 0],
  )
  assert.equal(cloudOpacity(0.5, 0.5, 1), 0)
  assert.equal(cloudOpacity(0.5, 0.55, 1), 1)
  assert.equal(cloudOpacity(0.5, 0.9, 0), 0)
  assert.equal(cloudUnderside(0.5, 0.5), 1)
  assert.ok(Math.abs(cloudUnderside(0.5, 0.9) - 0.58) < 1e-12)
})

test('a cloud shadow is lost under overcast and is not thrown past the horizon', () => {
  assert.equal(cloudShadowStrength(1, 0), 0.5)
  assert.equal(cloudShadowStrength(0, 0), 0)
  assert.ok(Math.abs(cloudShadowStrength(1, 1) - 0.075) < 1e-12)
  assert.deepEqual(cloudShadowOffset(0, 1, 0, 520), [0, 0])
  // A sun on the horizon throws no farther than one standing at 0.3.
  assert.deepEqual(cloudShadowOffset(1, 0, 0, 520), cloudShadowOffset(1, 0.3, 0, 520))
  assert.deepEqual(cloudShadowOffset(1, -1, 0, 520), cloudShadowOffset(1, 0.3, 0, 520))
  // Three quarters of a meter along for each meter of height, under a light 37 degrees
  // up; a point halfway up to the layer is shaded from half as far along the light.
  assert.ok(Math.abs(cloudShadowReach(0.6, 0.8, 0)[0] - 0.75) < 1e-12)
  assert.ok(Math.abs(cloudShadowOffset(0.6, 0.8, 0, 520)[0] - 390) < 1e-9)
  assert.ok(Math.abs(cloudShadowOffset(0.6, 0.8, 0, 260)[0] - 195) < 1e-9)
  assert.equal(cloudShadowLight(0.5, 0.4, 0.5), 1)
  assert.equal(cloudShadowLight(0.5, 0.58, 0.5), 0.5)
})

test('what falls is snow in the cold, dust in a dry wind, rain otherwise, nothing indoors', () => {
  assert.deepEqual(whatFalls(0.7, 0, false, false), { kind: 'rain', amount: 0.7 })
  assert.deepEqual(whatFalls(0.7, 0.5, true, false), { kind: 'snow', amount: 0.7 })
  assert.deepEqual(whatFalls(0, 0.5, true, false), { kind: 'snow', amount: 0 })
  assert.deepEqual(whatFalls(0.1, 0.5, false, false), { kind: 'dust', amount: 0.5 })
  assert.deepEqual(whatFalls(0, 0.02, false, false), { kind: 'rain', amount: 0.02 })
  assert.deepEqual(whatFalls(1, 1, false, true), { kind: 'dust', amount: 0 })
})

test('drops stay in the box round the eye, however far and fast the eye moves', () => {
  const rain = createRainfall()
  const walk = mulberry32(5)

  assert.deepEqual(
    [-1, 0, 0.5, 1, 7].map(dropCount), [0, 0, DROP_COUNT / 2, DROP_COUNT, DROP_COUNT],
  )
  assert.equal(rain.update(FRAME, 0, 0, 0, 'rain', 0, 1), 0)
  assert.equal(rain.update(FRAME, 0, 0, 0, 'rain', NaN, 1), 0)

  for (let frame = 0; frame < 40; frame++) {
    const eye = [walk() * 1e5 - 5e4, walk() * 200, walk() * 1e5 - 5e4]
    const kind = /** @type {const} */ (['rain', 'snow', 'dust'])[frame % 3]
    const count = rain.update(walk() * 0.2, eye[0], eye[1], eye[2], kind, 1, walk())

    assert.equal(count, DROP_COUNT)

    for (let drop = 0; drop < count; drop++) {
      const [x, y, z, size] = rain.shown.subarray(drop * SHOWN_STRIDE, (drop + 1) * SHOWN_STRIDE)

      assert.ok(Math.abs(x - eye[0]) <= FALL_REACH && Math.abs(z - eye[2]) <= FALL_REACH)
      assert.ok(y - eye[1] >= -FALL_HEIGHT * 0.35 && y - eye[1] <= FALL_HEIGHT * 0.65)
      assert.ok(size >= 0 && size <= 1)
    }
  }
})

test('rain streaks lean most when the wind blows straight across the view', () => {
  assert.equal(streakLean(0, 0), 0)
  assert.ok(Math.abs(streakLean(0, 1) - 0.35 * DOWNWIND.x) < 1e-15)
  assert.ok(Math.abs(streakLean(Math.atan2(DOWNWIND.x, DOWNWIND.z), 1)) < 1e-12, 'none upwind')
})

test('lightning waits for a storm, strikes at uneven intervals and dies in half a second', () => {
  /** @type {number[]} */
  const thunder = []
  const source = counted(mulberry32(11))
  const lightning = createLightning((delay) => thunder.push(delay), source.random)

  for (let frame = 0; frame < 6000; frame++) {
    assert.equal(lightning(FRAME, 0.7), 0, 'a storm of exactly 0.7 is not enough')
  }

  /** @type {number[]} */
  const strikes = []
  let seconds = 0
  let dark = 0

  for (let frame = 0; frame < 60 * 600; frame++) {
    const before = thunder.length
    const flash = lightning(FRAME, 0.71)

    seconds += FRAME

    if (thunder.length > before) {
      strikes.push(seconds)
      dark = 0
    }
    else {
      dark += FRAME
    }

    assert.ok(flash >= 0 && flash <= 1)

    if (dark > FLASH_LIFE + FRAME) {
      assert.equal(flash, 0)
    }
  }

  assert.ok(Math.abs(strikes[0] - FIRST_WAIT) < 2 * FRAME, 'the first comes after six seconds')
  assert.ok(strikes.length > 40)
  assert.equal(source.draws(), strikes.length * 2)

  for (let strike = 1; strike < strikes.length; strike++) {
    const gap = strikes[strike] - strikes[strike - 1]

    assert.ok(gap >= STRIKE_WAIT[0] - FRAME && gap <= STRIKE_WAIT[1] + FRAME)
  }

  assert.ok(thunder.every((delay) => delay >= THUNDER_DELAY[0] && delay < THUNDER_DELAY[1]))
})

test('a bolt runs from the cloud to below its foot, with a fork off the upper trunk', () => {
  for (let seed = 0; seed < 50; seed++) {
    const source = counted(mulberry32(seed))
    const bolt = layBolt(seed / 10, source.random)

    assert.equal(source.draws(), 4 + 2 * (KINKS + 1))
    assert.ok(bolt.away >= BOLT_NEAR && bolt.away <= BOLT_FAR)
    assert.ok(bolt.bearing >= 0 && bolt.bearing < Math.PI * 2)
    assert.equal(bolt.trunk.length, KINKS + 1)
    assert.equal(bolt.fork.length, KINKS + 1)
    assert.deepEqual(bolt.trunk[0].slice(0, 2), [0, BOLT_TOP])
    assert.ok(Math.abs(bolt.trunk[KINKS][1] + 40) < 1e-9, 'the trunk ends 40 m below its foot')

    const from = bolt.trunk.findIndex(([x, y]) => x === bolt.fork[0][0] && y === bolt.fork[0][1])

    assert.ok(from >= 3 && from <= 7, 'the fork leaves the trunk between its 3rd and 7th kink')
    assert.ok(bolt.fork[KINKS][1] > 0, 'the fork ends in the air')
    assert.ok(bolt.trunk.every(([, , half], at) => at === 0 || half < bolt.trunk[at - 1][2]))
  }

  assert.equal(layBolt(0, mulberry32(1)).away, BOLT_NEAR)
  assert.equal(layBolt(3.9, mulberry32(1)).away, BOLT_FAR)
  assert.equal(layBolt(60, mulberry32(1)).away, BOLT_FAR)

  const bolt = layBolt(2, mulberry32(3))
  const [x, y, z] = boltFoot(bolt, 10, 50, -30)

  assert.ok(Math.abs(Math.hypot(x - 10, z + 30) - bolt.away) < 1e-9)
  assert.equal(y, 30)
  assert.deepEqual(boltGlow(0.02), { opacity: 0.032, visible: false })
  assert.deepEqual(boltGlow(1), { opacity: 1, visible: true })
})

test('a rainbow needs a shower, the sun out and the sun low, and stands opposite the sun', () => {
  assert.equal(showersAfter(0, 0.7, FRAME), 0.7)
  assert.equal(showersAfter(1, 0, LONGEST_STEP), 1 - LONGEST_STEP / SHOWER_LINGERS)
  assert.equal(showersAfter(0.001, 0, LONGEST_STEP), 0, 'the memory never goes below none')
  assert.equal(showersAfter(1, 0, 1e9), showersAfter(1, 0, LONGEST_STEP), 'no frame is longer')

  for (const dt of NO_FRAMES) {
    assert.equal(showersAfter(0.4, 0.1, dt), 0.4, `a frame of ${dt} s takes nothing away`)
  }
  assert.equal(bowStrength(1, 1, 1, 0.3, true), 0)
  assert.equal(bowStrength(1, 0.45, 1, 0.3, false), 0, 'too little sun')
  assert.equal(bowStrength(1, 1, 1, 0.62, false), 0, 'the sun too high')
  assert.equal(bowStrength(0, 1, 1, 0.3, false), 0, 'no rain')
  assert.ok(bowStrength(1, 1, 1, 0.3, false) > 0.98)
  assert.deepEqual(bowMiddle([1, 2, 3], [0, 1, 0]), [1, 2 - BOW_REACH, 3])
  assert.ok(BOW_INNER < BOW_OUTER && BOW_OUTER < BOW_REACH)
  assert.equal(bowColor(0), BOW_EDGE)
  assert.equal(bowColor(1), BOW_EDGE)
  assert.deepEqual(
    BOW_BANDS.map((_, band) => bowColor((band + 1) / (BOW_BANDS.length + 1))),
    BOW_BANDS,
  )
  assert.deepEqual(bowGlow(0.01), { visible: false, opacity: 0.006999999999999999 })
  assert.equal(bowGlow(1).visible, true)
})

test('the aurora shows on clear nights toward the poles', () => {
  assert.equal(auroraStrength(0, 0, 1, true), 0)
  assert.equal(auroraStrength(1, 0, 1, false), 0)
  assert.equal(auroraStrength(0, 1, 1, false), 0)
  assert.equal(auroraStrength(0, 0, AURORA_FROM_LATITUDE, false), 0)
  assert.equal(auroraStrength(0, 0, 1, false), 1, 'full at a pole, and never more')
  assert.equal(auroraStrength(0, 0, AURORA_FULL_FROM_LATITUDE, false), 1)
  assert.ok(auroraStrength(0, 0, AURORA_FULL_FROM_LATITUDE - 0.01, false) < 1)
  assert.ok(Math.abs(auroraStrength(0, 0, 0.8, false) - (0.8 - AURORA_FROM_LATITUDE) * 3.2) < 1e-12)

  const glows = rayGlows()

  assert.equal(glows.length, RAYS)
  assert.ok(glows.every((glow) => glow >= 0.08 && glow <= 1))
  assert.deepEqual(glows, rayGlows(), 'the curtain is painted the same every time')

  CURTAINS.forEach((curtain, index) => {
    const place = curtainPlace(index)

    assert.ok(Math.abs(Math.hypot(place.x, place.z) - curtain.far) < 1e-9)
    assert.ok(place.z < 0, 'every curtain hangs to the north')
    assert.ok(Math.abs(curtainFold(0.3, index)) <= 280)
  })
})

test('a curtain of the aurora never takes light out of the sky', () => {
  let dimmest = Infinity
  let brightest = 0

  for (let seconds = 0; seconds < 600; seconds += 0.25) {
    for (let index = 0; index < CURTAINS.length; index++) {
      dimmest = Math.min(dimmest, curtainGlow(1, seconds, index))
      brightest = Math.max(brightest, curtainGlow(1, seconds, index))
    }
  }

  // Its swell and its shimmer together swing wider than its middle brightness: where
  // they would take it below nothing, it is dark.
  assert.equal(dimmest, 0)
  assert.ok(brightest > 0.75 && brightest <= 0.8)
})

test('a shooting star comes only on a dark clear night, and is gone in under a second', () => {
  assert.equal(starryNight(0, 0, true), 0)
  assert.equal(starryNight(0, 0, false), 1)
  assert.equal(starryNight(0.5, 0.5, false), 0.25)

  const source = counted(mulberry32(21))
  const stars = createShootingStars(source.random)

  for (let frame = 0; frame < 6000; frame++) {
    assert.equal(stars(FRAME, 0.5).visible, false, 'a night of exactly 0.5 is not enough')
  }

  assert.equal(source.draws(), 0)

  let seconds = 0
  let seen = 0
  let streaks = 0
  let was = false

  for (let frame = 0; frame < 60 * 900; frame++) {
    const star = stars(FRAME, 0.9)

    seconds += FRAME

    if (star.visible && !was) {
      streaks++

      if (streaks === 1) {
        assert.ok(Math.abs(seconds - FIRST_STAR_WAIT) < 2 * FRAME)
      }

      assert.ok(Math.abs(Math.hypot(...star.start) - STAR_REACH) < 1e-9)
      assert.ok(Math.abs(Math.hypot(...star.path) - STAR_RUN) < 1e-9)
      assert.ok(star.start[1] > 0 && star.path[1] < 0, 'it starts up the sky and runs downward')
      assert.deepEqual(starPlace(star, [0, 0, 0]), star.start.map((at, axis) =>
        at + star.path[axis] * star.done))
    }

    if (star.visible) {
      seen++
      assert.ok(star.opacity >= 0 && star.opacity <= 0.9 && star.done < 1)
    }

    was = star.visible
  }

  assert.ok(streaks >= 14 && streaks <= 60)
  assert.equal(source.draws(), streaks * 5)
  assert.ok(Math.abs(seen / streaks - STAR_LIFE * 60) <= 1, 'each lasts three quarters of a second')
})

test('a frame of no finite length moves nothing in the sky, and the next good one goes on', () => {
  for (const dt of NO_FRAMES) {
    const weather = createWeather(mulberry32(3))
    const twin = createWeather(mulberry32(3))

    weather.next()
    twin.next()

    const before = { ...weather.update(FRAME) }

    twin.update(FRAME)
    assert.deepEqual({ ...weather.update(dt) }, before, `the weather after a frame of ${dt} s`)
    assert.deepEqual({ ...weather.update(FRAME) }, { ...twin.update(FRAME) })

    /** @type {number[]} */
    const thunder = []
    const lightning = createLightning((delay) => thunder.push(delay), mulberry32(4))
    const calm = createLightning(() => {}, mulberry32(4))

    lightning(dt, 1)

    for (let frame = 0; frame < 6 / FRAME - 2; frame++) {
      assert.equal(lightning(FRAME, 1), calm(FRAME, 1), `the flash after a frame of ${dt} s`)
    }

    assert.equal(thunder.length, 0, 'no strike before the storm has raged six seconds')

    const stars = createShootingStars(mulberry32(5))
    const others = createShootingStars(mulberry32(5))

    stars(dt, 1)

    for (let frame = 0; frame < 2000; frame++) {
      assert.deepEqual({ ...stars(FRAME, 1) }, { ...others(FRAME, 1) })
    }

    const rain = createRainfall()
    const still = Array.from(rain.offsets)

    assert.equal(rain.update(dt, 0, 0, 0, 'rain', 1, 1), DROP_COUNT)
    assert.deepEqual(Array.from(rain.offsets), still, `the drops after a frame of ${dt} s`)
    rain.update(FRAME, 0, 0, 0, 'rain', 1, 1)
    assert.ok(Array.from(rain.offsets).every(Number.isFinite))
    assert.notDeepEqual(Array.from(rain.offsets), still)

    const daylight = createDaylight(new THREE.Vector3())
    const hour = daylight.update(0).hour

    assert.equal(daylight.update(dt).hour, hour, `the hour after a frame of ${dt} s`)
    assert.ok(daylight.update(FRAME).hour > hour)
  }

  const daylight = createDaylight(new THREE.Vector3())
  const hour = daylight.update(0).hour

  assert.equal(daylight.update(1e9).hour, hour + LONGEST_STEP / 60, 'no frame is longer')
})

test('the weather turns the same way at thirty, sixty and a hundred and twenty frames a second', () => {
  /**
   * @param {number} rate - Frames a second.
   * @param {number} seconds - How long to let the weather turn.
   * @returns {import('../renderer/weather/weather.js').Conditions} The storm coming on.
   */
  const turned = (rate, seconds) => {
    const weather = createWeather(mulberry32(9))

    for (let step = 0; step < 3; step++) {
      weather.next()
    }

    let conditions = weather.update(0)

    for (let frame = 0; frame < seconds * rate; frame++) {
      conditions = weather.update(1 / rate)
    }

    return { ...conditions }
  }

  for (const seconds of [1, 3, TURN]) {
    const at60 = turned(60, seconds)

    for (const rate of [30, 120, 10]) {
      const other = turned(rate, seconds)

      for (const key of /** @type {(keyof typeof at60)[]} */ (Object.keys(at60))) {
        // Sums of a few hundred rounded steps: far inside a millionth.
        assert.ok(Math.abs(other[key] - at60[key]) < 1e-9, `${key} after ${seconds} s at ${rate}`)
      }
    }
  }

  // After one turn, what is left of the gap is e to the minus `TURN_PACE`: one part in twenty.
  const left = (WEATHER.storm.storm - turned(60, TURN).storm) / WEATHER.storm.storm

  assert.ok(Math.abs(left - Math.exp(-TURN_PACE)) < 1e-9)
})

test('the cloud layer hangs its height above the sea, wherever the sea stands', () => {
  assert.equal(cloudLayerHeight(0), CLOUD_HEIGHT)
  assert.equal(cloudLayerHeight(30), CLOUD_HEIGHT + 30, 'a world whose sea stands 30 m up')
  assert.equal(cloudLayerHeight(-12.5), CLOUD_HEIGHT - 12.5)
})

test('the ground soaks and dries at the same pace at thirty, sixty and a hundred and twenty frames a second', () => {
  /**
   * @param {number} rate - Frames a second.
   * @param {number} rain - How hard it rains, 0–1.
   * @param {number} start - How wet the ground starts, 0–1.
   * @returns {number} How wet it is after two seconds.
   */
  const after = (rate, rain, start) => {
    let wetness = start

    for (let frame = 0; frame < 2 * rate; frame++) {
      wetness = wetnessAfter(wetness, rain, 1 / rate)
    }

    return wetness
  }

  for (const [rain, start] of [[1, 0], [0, 1], [0.7, 0.2]]) {
    for (const rate of [30, 120]) {
      assert.ok(Math.abs(after(rate, rain, start) - after(60, rain, start)) < 1e-9)
    }
  }

  // After one soaking time the ground has closed all but e to the minus one of the gap.
  assert.ok(Math.abs(wetnessAfter(0, 1, SOAK_SECONDS / 20) - (1 - Math.exp(-1 / 20))) < 1e-12)
  assert.equal(wetnessAfter(0.4, 1, 0), 0.4, 'a frame of no length changes nothing')
  assert.equal(wetnessAfter(0.4, 1, NaN), 0.4, 'nor one of no finite length')
})

test('rain soaks the ground in moments and it dries over minutes, by the world clock\'s hour', () => {
  let wetness = 0

  for (let frame = 0; frame < 120; frame++) {
    wetness = wetnessAfter(wetness, 1, 1 / 60)
  }

  assert.ok(wetness > 0.5, 'two seconds of heavy rain leave dry ground more than half soaked')

  /** @param {number} seconds - How long the rain has stopped. @returns {number} Wetness. */
  const dryFor = (seconds) => {
    let left = 1

    for (let gone = 0; gone < seconds; gone += 1 / 60) {
      left = wetnessAfter(left, 0, 1 / 60)
    }

    return left
  }

  assert.equal(DRY_SECONDS, 60, 'one hour of the world clock')
  assert.ok(dryFor(30) > 0.5, 'still more than half wet half a minute after the rain')
  assert.ok(dryFor(3 * DRY_SECONDS) < 0.1, 'less than a tenth wet three minutes after it')
})

test('the cloud pattern fits the map a whole number of times, so it does not jump where the map wraps', () => {
  for (const [width, depth] of [[5120, 5120], [10240, 10240], [10240, 3000], [1000, 800]]) {
    const tiles = cloudTiles(width, depth)

    assert.ok(Number.isInteger(Math.round(width / tiles[0] * 1e9) / 1e9))
    assert.ok(Math.abs(width / tiles[0] - Math.round(width / tiles[0])) < 1e-9)
    assert.ok(Math.abs(depth / tiles[1] - Math.round(depth / tiles[1])) < 1e-9)

    // A whole map further on, the same place in the pattern.
    const [u0, v0] = cloudLookup(123.5, 456.25, 77, tiles)
    const [u1, v1] = cloudLookup(123.5 + width, 456.25 + depth, 77, tiles)

    assert.ok(Math.abs((u1 - u0) - Math.round(u1 - u0)) < 1e-9)
    assert.ok(Math.abs((v1 - v0) - Math.round(v1 - v0)) < 1e-9)
  }

  // Meridian, 10.24 km across: five repeats of 2048 m, the nearest to 1900 m.
  assert.deepEqual(cloudTiles(10240, 10240), [2048, 2048])
})
