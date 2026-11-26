//! A village's people at work in its fields: what each wears, which way each faces, and
//! how each bends to the hoe. Mirrors `renderer/farmhand-work.js`. Where they stand is
//! `farmhands_of`.

use world::js_number::{max, sin};

use crate::figure_look::{FigureLook, Hat};

/// The colours a farmhand's smock and cloak are picked from, as sRGB bytes. Same colours
/// as `SMOCKS` in farmhand-work.js: `#8a7a4a`, `#7a6a52`, `#6a7a5a`, `#9a8a6a`.
pub const SMOCKS: [[u8; 3]; 4] = [
  [0x8a, 0x7a, 0x4a],
  [0x7a, 0x6a, 0x52],
  [0x6a, 0x7a, 0x5a],
  [0x9a, 0x8a, 0x6a],
];

/// How many smock colours there are: the length of [`SMOCKS`].
const SMOCK_COUNT: u32 = 4;

/// The colour of every farmhand's hose. Same colour as `FARMHAND_HOSE` in
/// farmhand-work.js: `#4a3f34`.
pub const FARMHAND_HOSE: [u8; 3] = [0x4a, 0x3f, 0x34];

/// The cloak is picked by the farmhand's number with this many of its low bits dropped,
/// so it differs from the smock. Same value as the `>>> 3` in `farmhandLook`.
const CLOAK_SHIFT: u32 = 3;

/// One farmhand in this many wears a skirt. Same value as `SKIRT_EVERY`.
const SKIRT_EVERY: u32 = 3;

/// The slimmest farmhand's girth. Same value as `GIRTH_SLIM` in farmhand-work.js.
const GIRTH_SLIM: f64 = 0.95;

/// How many girths there are. Same value as `GIRTHS` in farmhand-work.js.
const GIRTHS: u32 = 5;

/// The step from one girth to the next. Same value as `GIRTH_STEP` in farmhand-work.js.
const GIRTH_STEP: f64 = 0.05;

/// A farmhand's number picks one of this many facings: a full turn in hundredths of a
/// radian, to the whole number below. Same value as `FACINGS` in farmhand-work.js.
const FACINGS: u32 = 628;

/// A facing is this many to the radian. Same value as `FACINGS_PER_RADIAN`.
const FACINGS_PER_RADIAN: f64 = 100.0;

/// How far apart in their stroke two farmhands of one village are, in radians. Same value
/// as `BEAT_APART` in farmhand-work.js.
pub const BEAT_APART: f64 = 1.7;

/// How fast the hoe rises and falls, in radians of the stroke a second. Same value as
/// `STROKE_RATE` in farmhand-work.js.
const STROKE_RATE: f64 = 1.9;

/// How far a farmhand leans standing, in radians. Same value as `LEAN_STANDING`.
const LEAN_STANDING: f64 = 0.12;

/// How much farther a farmhand leans at full stroke, in radians. Same value as
/// `LEAN_STROKE` in farmhand-work.js.
const LEAN_STROKE: f64 = 0.3;

/// The hoe a farmhand holds, in the figure's own frame. Mirrors `HOE` in
/// farmhand-work.js.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hoe {
  /// Where its middle is held: to the figure's side, up and forward, in meters.
  pub held_at: [f64; 3],
  /// How far it is tipped forward, in radians.
  pub tilt: f64,
  /// Its length, in meters.
  pub length: f64,
  /// Its thickness, as a radius in meters.
  pub radius: f64,
}

/// Every farmhand's hoe. Same values as `HOE` in farmhand-work.js.
pub const HOE: Hoe = Hoe {
  held_at: [0.22, 0.95, 0.42],
  tilt: 0.9,
  length: 1.5,
  radius: 0.018,
};

/// How far through a stroke of the hoe a farmhand is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HoeStroke {
  /// The stroke: 0 standing to 1 at its lowest.
  pub stroke: f64,
  /// How far the figure leans forward, in radians.
  pub lean: f64,
}

/// One of the smock colours, by a number.
fn smock(pick: u32) -> [u8; 3] {
  let [first, second, third, fourth] = SMOCKS;

  match pick % SMOCK_COUNT {
    0 => first,
    1 => second,
    2 => third,
    _ => fourth,
  }
}

/// Says what a farmhand looks like. `key` is the farmhand's own number, the whole number
/// `farmhands_of` gives as a bystander's `key` (`world::js_number::to_uint32` of it).
pub fn farmhand_look(key: u32) -> FigureLook {
  FigureLook {
    tunic: smock(key),
    hose: FARMHAND_HOSE,
    cloak: smock(key >> CLOAK_SHIFT),
    hat: Hat::Straw,
    hair: None,
    skirt: key.is_multiple_of(SKIRT_EVERY),
    girth: Some(GIRTH_SLIM + f64::from(key % GIRTHS) * GIRTH_STEP),
    height: None,
  }
}

/// The way a farmhand faces, in radians about the vertical, from 0 up to 6.27, by the
/// farmhand's own number.
pub fn farmhand_heading(key: u32) -> f64 {
  f64::from(key % FACINGS) / FACINGS_PER_RADIAN
}

/// Says how far through a stroke of the hoe a farmhand is at the frame's time, in
/// seconds: bend to the stroke, straighten, and stand a moment before the next. `index`
/// is which of the village's farmhands this is, from 0, as `farmhands_of` lists them.
pub fn hoe_stroke(seconds: f64, index: u32) -> HoeStroke {
  let stroke = max(
    0.0,
    sin(seconds * STROKE_RATE + f64::from(index) * BEAT_APART),
  );

  HoeStroke {
    stroke,
    lean: LEAN_STANDING + LEAN_STROKE * stroke * stroke,
  }
}
