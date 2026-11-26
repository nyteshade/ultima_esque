// @ts-check

// Imported by a relative path, unlike most of the renderer, so that this file loads
// under Node as well and the rule can be tested there.
import { own } from '../../shared/own.mjs'

/** Things people say whatever the day is like. */
const REMARKS = [
  'Fair day to you, traveller.',
  'Mind the north road. It washes out when it rains.',
  'The mill grinds slow when the wind drops.',
  'They say the caves go down three levels. I have never looked.',
  'The wheat is coming in well this year.',
  'There is a bed at the inn, if you want one.',
  'The lord keeps to his hall these days.',
  'You have the look of someone who has come a long way.',
  'The shrine keeper knows more of the old stones than I do.',
  'Ships have been putting in along the coast all week.',
  'Keep to the road after dark.',
  'A herd came down from the hills this morning.',
]

/**
 * Things said by people with a post to keep, whose talk is about their work.
 *
 * @type {Record<string, string[]>}
 */
const BY_TRADE = {
  guard: [
    'Keep the peace and you are welcome here.',
    'The gates stay open till dark.',
    'No trouble on the roads this week, that I have heard.',
    'Move along, traveller.',
  ],
  innkeeper: [
    'Sit where you like. The fire is good.',
    'We are busiest after dark. Come back then if you want company.',
    'Ale is in the cask and stew is in the pot.',
  ],
  trader: [
    'Fresh in this morning. Have a look.',
    'You will not find better this side of the hills.',
    'Trade is slow when the roads are wet.',
    'I pack up at dusk. Come early for the best of it.',
  ],
  traveller: [
    'Long road behind me, and longer ahead.',
    'The next town is a day on, if the weather holds.',
    'I slept by the road last night. I have had worse beds.',
    'Mind the bridges after rain.',
    'Trade is good in the south, they tell me.',
  ],
  farmhand: [
    'It wants rain, or it wants less of it. It always does.',
    'These rows will not hoe themselves.',
    'Mind the crop as you go.',
    'The mill takes what we grow. Ask there if you want flour.',
  ],
  angler: [
    'They are not biting today.',
    'Quiet, now. You will frighten the fish.',
    'Best on the turn of the tide, the fishing.',
    'The boats go out at first light. I am too old for that.',
  ],
  miller: [
    'She grinds best in a steady breeze. A gale and I must take the cloth off the sails.',
    'Flour for the whole village comes out of that door.',
    'No wind, no bread. That is the long and short of it.',
    'Bring your grain at first light and you will not wait.',
  ],
  lightkeeper: [
    'I trim the lamp at dusk and watch it till dawn.',
    'Two beams, turning all night. Ships steer by them.',
    'Fog is the worst of it. The light hardly carries.',
    'I sleep by day, mostly. You have caught me taking the air.',
  ],
  keeper: [
    'Tread quietly. This is an old place.',
    'The stones were here before the roads were.',
    'Stay as long as you need.',
  ],
  lord: [
    'You stand in my hall. Say what brings you.',
    'The harvest and the roads: that is all anyone brings me.',
    'Be welcome, so long as you keep my peace.',
  ],
}

/** Things people say when the weather or the hour gives them something to say. */
const OF_THE_HOUR = {
  rain: ['Foul weather. Come in and dry off.', 'This rain will be good for the fields, at least.'],
  night: ['Late to be abroad.', 'You should be by a fire at this hour.', 'Quiet night.'],
  morning: ['You are up early.', 'Mist on the water again this morning.'],
}

/**
 * Chooses what someone says when spoken to. The same person gives the same remark until
 * the weather or the time of day gives them something else to talk about.
 *
 * @param {number} who - Any number that tells this person from the next.
 * @param {import('../atmosphere.js').Air} air - The sky and weather.
 * @param {string} [trade] - Their post or calling, if they have one, such as `guard`,
 *   `innkeeper`, `trader`, `traveller`, `farmhand`, `angler`, `keeper` or `lord`. Someone
 *   at their post talks about their work.
 * @returns {string} What they say.
 */
export function smallTalk(who, air, trade) {
  const pick = (/** @type {string[]} */ lines) => lines[Math.abs(Math.round(who)) % lines.length]

  const ofTheTrade = own(BY_TRADE, trade)

  if (ofTheTrade) {
    return pick(ofTheTrade)
  }

  if (air.conditions.fall > 0.3) {
    return pick(OF_THE_HOUR.rain)
  }

  if (air.light.day < 0.3) {
    return pick(OF_THE_HOUR.night)
  }

  if (air.light.hour > 5 && air.light.hour < 8 && Math.round(who) % 2 === 0) {
    return pick(OF_THE_HOUR.morning)
  }

  return pick(REMARKS)
}
