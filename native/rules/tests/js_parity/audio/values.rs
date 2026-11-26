//! What the audio tests share: how a fixture's filters, scenes and written draws are
//! read, and how a rule's answer is written as the JavaScript value it stands for.

use fixture_support::JsValue;
use rules::audio::{BurstPlan, FilterShape, SoundScene, Underfoot, Voice, WildlifeCall};

/// Every shape of filter, to find one by the name the JavaScript writes.
const FILTER_SHAPES: [FilterShape; 3] = [
  FilterShape::Lowpass,
  FilterShape::Highpass,
  FilterShape::Bandpass,
];

/// The filter shape a fixture names.
pub(super) fn filter_shape(name: &JsValue) -> FilterShape {
  FILTER_SHAPES
    .into_iter()
    .find(|shape| shape.name() == name.text())
    .unwrap_or_else(|| panic!("no filter shape is called {name:?}"))
}

/// The kind of ground a fixture names.
pub(super) fn underfoot(name: &JsValue) -> Underfoot {
  Underfoot::ALL
    .into_iter()
    .find(|surface| surface.name() == name.text())
    .unwrap_or_else(|| panic!("no ground is called {name:?}"))
}

/// A number that a fixture may leave out, as JavaScript's `undefined`.
pub(super) fn optional(value: &JsValue) -> Option<f64> {
  (!value.is_missing()).then(|| value.number())
}

/// A scene as a fixture writes it. Where the JavaScript leaves `frogs` or `chorus` out
/// there are no frogs and no chorus.
pub(super) fn scene(heard: &JsValue) -> SoundScene {
  let frogs = heard.field("frogs");

  SoundScene {
    speed: heard.field("speed").number(),
    on_foot: heard.field("onFoot").boolean(),
    surface: underfoot(heard.field("surface")),
    rain: heard.field("rain").number(),
    wind: heard.field("wind").number(),
    surf: heard.field("surf").number(),
    underwater: heard.field("underwater").boolean(),
    sheltered: heard.field("sheltered").boolean(),
    day: heard.field("day").number(),
    life: heard.field("life").number(),
    fire: heard.field("fire").number(),
    frogs: !frogs.is_missing() && frogs.boolean(),
    chorus: optional(heard.field("chorus")).unwrap_or(0.0),
  }
}

/// Draws a fixture wrote out, handed to a rule one at a time in place of `Math.random`:
/// `scriptedDraws` in `tools/fixtures/scripted-draws.mjs`.
pub(super) struct WrittenDraws {
  /// The draws, in the order they are given out.
  draws: Vec<f64>,
  /// How many have been given out.
  taken: usize,
}

impl WrittenDraws {
  /// The draws of one case.
  pub(super) fn read(draws: &JsValue) -> Self {
    Self {
      draws: draws.list().iter().map(JsValue::number).collect(),
      taken: 0,
    }
  }

  /// The next draw. A rule that asks for more than the case lists has taken draws the
  /// JavaScript did not.
  pub(super) fn next(&mut self) -> f64 {
    let draw = *self
      .draws
      .get(self.taken)
      .unwrap_or_else(|| panic!("the rule took more than {} draws", self.draws.len()));

    self.taken += 1;

    draw
  }

  /// How many draws the rule took, as the fixture records it.
  pub(super) fn taken(&self) -> JsValue {
    JsValue::from(u32::try_from(self.taken).unwrap())
  }
}

/// One burst of noise as the JavaScript writes it.
pub(super) fn burst(plan: &BurstPlan) -> JsValue {
  JsValue::object([
    ("type", plan.filter.name().into()),
    ("frequency", plan.frequency.into()),
    ("q", plan.q.into()),
    ("level", plan.level.into()),
    ("seconds", plan.seconds.into()),
    ("offset", plan.offset.into()),
    ("duration", plan.duration.into()),
  ])
}

/// One animal's call as the JavaScript writes it: a whistle that slides says where to.
pub(super) fn call(call: &WildlifeCall) -> JsValue {
  let tones = call
    .tones
    .iter()
    .map(|tone| match tone.slide_to {
      Some(slide_to) => JsValue::object([
        ("start", tone.start.into()),
        ("frequency", tone.frequency.into()),
        ("slideTo", slide_to.into()),
      ]),
      None => JsValue::object([
        ("start", tone.start.into()),
        ("frequency", tone.frequency.into()),
      ]),
    })
    .collect();

  JsValue::object([
    ("pan", call.pan.into()),
    ("level", call.level.into()),
    ("tones", tones),
  ])
}

/// An animal's voice as the JavaScript writes it.
pub(super) fn voice(voice: &Voice) -> JsValue {
  JsValue::object([
    ("wave", voice.wave.name().into()),
    ("attack", voice.attack.into()),
    ("fade", voice.fade.into()),
    ("fadeTo", voice.fade_to.into()),
    ("stop", voice.stop.into()),
  ])
}

/// Requires each named figure of a fixture's `constants` to be the port's, bit for bit.
pub(super) fn assert_figures(constants: &JsValue, figures: &[(&str, f64)]) {
  for &(name, value) in figures {
    assert_eq!(
      value.to_bits(),
      constants.field(name).number().to_bits(),
      "{name}"
    );
  }
}
