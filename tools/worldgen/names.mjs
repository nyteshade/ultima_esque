// @ts-check

const STARTS = [
  'Har', 'Tes', 'Osk', 'Cal', 'Brin', 'Mar', 'Sab', 'Wex', 'Thist', 'Pel', 'Ven', 'Ash',
  'Dun', 'Stone', 'High', 'Grey', 'Salt', 'Cin', 'Elm', 'Fen', 'Gal', 'Hol', 'Ir', 'Jor',
  'Kes', 'Lor', 'Mor', 'Nev', 'Or', 'Quil', 'Ros', 'Sel', 'Tor', 'Ul', 'Var', 'Wil', 'Yar',
  'Zen', 'Amber', 'Black', 'Cray', 'Dray', 'Eld', 'Fair', 'Glen', 'Hazel',
]

const ENDS = [
  'row', 'wick', 'mere', 'cote', 'gate', 'combe', 'down', 'ford', 'holt', 'stead', 'mouth',
  'reach', 'hollow', 'wake', 'barrow', 'ley', 'thorpe', 'by', 'den', 'field', 'marsh', 'crest',
]

const SHRINE_THEMES = [
  'Tides', 'Embers', 'Roots', 'Gales', 'Dusk', 'Dawn', 'Stars', 'Rain', 'Stone', 'Frost',
  'Ash', 'Salt', 'Moss', 'Thunder', 'Reeds', 'Silence', 'Harvest', 'Mist', 'Wells', 'Larks',
  'Sand', 'Snow', 'Vines', 'Echoes',
]

/**
 * How many times over, for each name wanted, a name is drawn again when it is taken,
 * before the kind's names are numbered instead.
 */
const MOST_DRAWS_EACH = 50

/** How each kind of place turns a root word into a name. */
const STYLES = Object.freeze({
  town: [(/** @type {string} */ root) => root],
  village: [
    (/** @type {string} */ root) => root,
    (/** @type {string} */ root) => `Little ${root}`,
    (/** @type {string} */ root) => `Nether ${root}`,
  ],
  castle: [(/** @type {string} */ root) => `${root} Keep`],
  cave: [
    (/** @type {string} */ root) => `${root} Cave`,
    (/** @type {string} */ root) => `${root} Deep`,
    (/** @type {string} */ root) => `The ${root} Hollow`,
  ],
  ruins: [(/** @type {string} */ root) => `Old ${root}`],
  menhir: [(/** @type {string} */ root) => `The ${root} Stone`],
})

/**
 * Invents place names for one kind of landmark. Names are built from syllables, so the
 * generator never runs out however large the map is.
 *
 * @param {string} kind - Landmark kind.
 * @param {number} count - How many names to make.
 * @param {() => number} rng - Random number generator returning `[0, 1)`.
 * @param {Set<string>} used - Names already taken. New names are added to it.
 * @returns {string[]} `count` names, none of them in use before the call.
 */
export function makePlaceNames(kind, count, rng, used) {
  const pickFrom = (/** @type {any[]} */ list) => list[Math.floor(rng() * list.length)]
  const names = []
  let draws = 0

  while (names.length < count) {
    const name = kind === 'shrine'
      ? `Shrine of ${pickFrom(SHRINE_THEMES)}`
      : pickFrom(STYLES[/** @type {keyof typeof STYLES} */ (kind)])(
        `${pickFrom(STARTS)}${pickFrom(ENDS)}`,
      )

    draws++

    // A name taken is drawn again: a village is not called "Calstead 3" for want of a
    // word. Only a kind that has run through its words is numbered.
    const unique = used.has(name) && draws > MOST_DRAWS_EACH * count
      ? `${name} ${names.length + 2}`
      : name

    if (!used.has(unique)) {
      used.add(unique)
      names.push(unique)
    }
  }

  return names
}
