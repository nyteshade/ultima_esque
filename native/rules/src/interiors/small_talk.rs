//! What someone says when spoken to. Mirrors `renderer/interiors/small-talk.js`.

use super::air::Air;
use world::js_number::{element, round};

/// Things people say whatever the day is like. Same lines as `REMARKS` in small-talk.js.
const REMARKS: [&str; 12] = [
  "Fair day to you, traveller.",
  "Mind the north road. It washes out when it rains.",
  "The mill grinds slow when the wind drops.",
  "They say the caves go down three levels. I have never looked.",
  "The wheat is coming in well this year.",
  "There is a bed at the inn, if you want one.",
  "The lord keeps to his hall these days.",
  "You have the look of someone who has come a long way.",
  "The shrine keeper knows more of the old stones than I do.",
  "Ships have been putting in along the coast all week.",
  "Keep to the road after dark.",
  "A herd came down from the hills this morning.",
];

/// Things said by people with a post to keep, whose talk is about their work, as
/// `(calling, lines)`. Same callings and lines as `BY_TRADE` in small-talk.js.
const BY_TRADE: [(&str, &[&str]); 10] = [
  (
    "guard",
    &[
      "Keep the peace and you are welcome here.",
      "The gates stay open till dark.",
      "No trouble on the roads this week, that I have heard.",
      "Move along, traveller.",
    ],
  ),
  (
    "innkeeper",
    &[
      "Sit where you like. The fire is good.",
      "We are busiest after dark. Come back then if you want company.",
      "Ale is in the cask and stew is in the pot.",
    ],
  ),
  (
    "trader",
    &[
      "Fresh in this morning. Have a look.",
      "You will not find better this side of the hills.",
      "Trade is slow when the roads are wet.",
      "I pack up at dusk. Come early for the best of it.",
    ],
  ),
  (
    "traveller",
    &[
      "Long road behind me, and longer ahead.",
      "The next town is a day on, if the weather holds.",
      "I slept by the road last night. I have had worse beds.",
      "Mind the bridges after rain.",
      "Trade is good in the south, they tell me.",
    ],
  ),
  (
    "farmhand",
    &[
      "It wants rain, or it wants less of it. It always does.",
      "These rows will not hoe themselves.",
      "Mind the crop as you go.",
      "The mill takes what we grow. Ask there if you want flour.",
    ],
  ),
  (
    "angler",
    &[
      "They are not biting today.",
      "Quiet, now. You will frighten the fish.",
      "Best on the turn of the tide, the fishing.",
      "The boats go out at first light. I am too old for that.",
    ],
  ),
  (
    "miller",
    &[
      "She grinds best in a steady breeze. A gale and I must take the cloth off the sails.",
      "Flour for the whole village comes out of that door.",
      "No wind, no bread. That is the long and short of it.",
      "Bring your grain at first light and you will not wait.",
    ],
  ),
  (
    "lightkeeper",
    &[
      "I trim the lamp at dusk and watch it till dawn.",
      "Two beams, turning all night. Ships steer by them.",
      "Fog is the worst of it. The light hardly carries.",
      "I sleep by day, mostly. You have caught me taking the air.",
    ],
  ),
  (
    "keeper",
    &[
      "Tread quietly. This is an old place.",
      "The stones were here before the roads were.",
      "Stay as long as you need.",
    ],
  ),
  (
    "lord",
    &[
      "You stand in my hall. Say what brings you.",
      "The harvest and the roads: that is all anyone brings me.",
      "Be welcome, so long as you keep my peace.",
    ],
  ),
];

/// Things people say when it is raining or snowing. Same lines as `OF_THE_HOUR.rain`.
const RAIN: [&str; 2] = [
  "Foul weather. Come in and dry off.",
  "This rain will be good for the fields, at least.",
];

/// Things people say at night. Same lines as `OF_THE_HOUR.night`.
const NIGHT: [&str; 3] = [
  "Late to be abroad.",
  "You should be by a fire at this hour.",
  "Quiet night.",
];

/// Things people say early in the morning. Same lines as `OF_THE_HOUR.morning`.
const MORNING: [&str; 2] = ["You are up early.", "Mist on the water again this morning."];

/// People talk of the weather when more than this is falling, 0–1. Same value as the
/// `0.3` beside `fall` in `smallTalk`.
const FALLING_FROM: f64 = 0.3;

/// People talk of the night when there is less daylight than this, 0–1. Same value as
/// the `0.3` beside `day` in `smallTalk`.
const NIGHT_BELOW: f64 = 0.3;

/// Early morning is after this hour. Same value as the `5` in `smallTalk`.
const MORNING_AFTER: f64 = 5.0;

/// Early morning is before this hour. Same value as the `8` in `smallTalk`.
const MORNING_BEFORE: f64 = 8.0;

/// One person in this many remarks on the early hour: those whose number is even. Same
/// value as the `% 2` in `smallTalk`.
const EARLY_RISERS: f64 = 2.0;

/// The line of a list that belongs to a speaker: `pick` in small-talk.js. `None` where
/// the JavaScript reads past the list and gets `undefined`, which is when `who` is not
/// a finite number.
fn pick(who: f64, lines: &[&'static str]) -> Option<&'static str> {
  #[expect(
    clippy::cast_precision_loss,
    reason = "a list of lines is a dozen long at most, far below where a double skips"
  )]
  let count = lines.len() as f64;

  element(lines, round(who).abs() % count)
}

/// Chooses what someone says when spoken to. The same person gives the same remark until
/// the weather or the time of day gives them something else to talk about.
///
/// `who` is any number that tells this person from the next. `trade` is their post or
/// calling, if they have one, such as `guard`, `innkeeper`, `trader`, `traveller`,
/// `farmhand`, `angler`, `miller`, `lightkeeper`, `keeper` or `lord`; someone at their
/// post talks about their work, and any other calling talks as anyone does.
///
/// `None` where the JavaScript answers `undefined`: when `who` is not a finite number.
pub fn small_talk(who: f64, air: &Air, trade: Option<&str>) -> Option<&'static str> {
  let of_the_trade = trade.and_then(|trade| BY_TRADE.iter().find(|(calling, _)| *calling == trade));

  if let Some((_, lines)) = of_the_trade {
    return pick(who, lines);
  }

  if air.fall > FALLING_FROM {
    return pick(who, &RAIN);
  }

  if air.day < NIGHT_BELOW {
    return pick(who, &NIGHT);
  }

  if air.hour > MORNING_AFTER && air.hour < MORNING_BEFORE && round(who) % EARLY_RISERS == 0.0 {
    return pick(who, &MORNING);
  }

  pick(who, &REMARKS)
}
