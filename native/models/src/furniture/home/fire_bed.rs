//! The fire on a hearth: split logs laid crosswise on the firedogs over a bed of
//! glowing embers and pale ash, and where its flames stand. The flames themselves are
//! the renderer's, drawn at the hearth's light.

use world::rng::Mulberry32;

use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::number::{index, real};
use crate::shape::{lump, prism};

use super::super::kit::Kit;
use super::super::palette::{dark_wood, ember, pale_wood, soot};
use super::fireplace::{DOG_HEIGHT, FIREBACK, HEARTHSTONE, JAMB_DEPTH, fire_z, opening_of};

/// Height of the flames of a hearth fire burning well, in metres: a forearm and a half
/// over the embers, licking up past the top log.
const FLAMES: f64 = 0.45;

/// Width of the fire bed, as a share of the fireplace's opening: the length of the
/// lower logs, which leaves a hand and more between their ends and the jambs.
const BED_SHARE: f64 = 0.72;

/// Colour of the ash on a hearth: wood ash's pale grey darkened by the charcoal mixed
/// in it.
const ASH: [u8; 3] = [0x7a, 0x75, 0x6e];

/// How far the colour of the ash wanders, as a share: the white of burnt-out ash
/// against the grey of the charcoal still in it.
const ASH_MOTTLE: f64 = 0.25;

/// Height of the bed of ash at its middle, in metres: a few days' ash, raked under the
/// fire, as a cottager leaves it to keep the fire in overnight.
const ASH_DEPTH: f64 = 0.03;

/// The share of the firebox's depth the bed of ash covers.
const ASH_SHARE: f64 = 0.85;

/// How much wider than the fire bed the ash spreads, as a share of the bed's width.
const ASH_SPREAD: f64 = 1.15;

/// How lumpy the bed of ash is, as a share of its size: raked, not levelled.
const ASH_LUMPS: f64 = 0.2;

/// How many times the ash's ball is cut finer up close: twice, 320 faces.
const ASH_CUTS: u32 = 2;

/// How many embers lie on the ash under the logs, up close.
const EMBERS: usize = 70;

/// The smallest and largest radius of an ember, in metres: the coals of oak and ash
/// logs, from a thumb to a small fist.
const EMBER: (f64, f64) = (0.014, 0.034);

/// How bright the dullest ember is beside the brightest: those at the edge of the
/// bed, filmed over with ash.
const DULL_EMBER: f64 = 0.3;

/// How angular an ember is, as a share of its size.
const EMBER_LUMPS: f64 = 0.35;

/// How many times an ember's ball is cut finer up close: none, 20 faces.
const EMBER_CUTS: u32 = 0;

/// The share of the bed's width and of the ash's depth the embers spread over.
const EMBER_SPREAD: (f64, f64) = (0.85, 0.7);

/// Thickness of the bark on a split log, in metres: oak bark at fifty years.
const BARK: f64 = 0.012;

/// How many straight pieces the round of a halved log is drawn in, up close.
const ROUND_PIECES: usize = 8;

/// How deep the charred black of a log's end runs, in metres, and how much wider than
/// the log it is: the end has burnt to a crust that stands a little proud.
const CHAR: (f64, f64) = (0.025, 1.02);

/// How far the glowing underside of a log shows below it, in metres, and how much of
/// its width and length glows: the face that lies on the embers burns through first.
const GLOW_SEAM: (f64, f64, f64) = (0.008, 0.75, 0.85);

/// How dark the split faces of a burning log are beside fresh-split wood: scorched
/// brown-black.
const SCORCHED: f64 = 0.32;

/// How dark the bark of a burning log is beside fresh bark: charred nearly black.
const CHARRED: f64 = 0.38;

/// The seed of the ash and the embers. Any fixed number serves.
const SEED: u32 = 0x6669_7265;

/// One split log of the fire.
struct Split {
  /// Radius of the round it was split from, in metres.
  radius: f64,
  /// True for a quarter of the round, false for a half.
  quartered: bool,
  /// How far it is turned from lying straight across the firedogs, in degrees,
  /// clockwise seen from above.
  turn: f64,
  /// How far from the middle of the fire it lies, toward the room, in metres.
  out: f64,
  /// How far its underside lies above the firedogs' bar, in metres: on the bar, or
  /// laid on the logs under it.
  rest: f64,
  /// Its length, as a share of the fire bed's width.
  length: f64,
  /// How much higher its east end lies than its west, in metres, where it rests on
  /// another log.
  lift: f64,
}

/// The logs: a halved and a quartered log across the dogs, and two more laid
/// crosswise over them, one on the other, so the air draws up between.
const LOGS: [Split; 4] = [
  Split {
    radius: 0.075,
    quartered: false,
    turn: 4.0,
    out: -0.08,
    rest: 0.0,
    length: 1.0,
    lift: 0.0,
  },
  Split {
    radius: 0.07,
    quartered: true,
    turn: -3.0,
    out: 0.075,
    rest: 0.0,
    length: 0.95,
    lift: 0.0,
  },
  Split {
    radius: 0.065,
    quartered: true,
    turn: 28.0,
    out: 0.0,
    rest: 0.07,
    length: 0.8,
    lift: 0.03,
  },
  Split {
    radius: 0.06,
    quartered: false,
    turn: -33.0,
    out: 0.01,
    rest: 0.135,
    length: 0.72,
    lift: 0.02,
  },
];

/// The flame of the fire in a fireplace `width` metres wide: its width and height, in
/// metres, and its foot, on the embers at the middle of the fire.
pub(in crate::furniture) fn fire_flame(width: f64) -> ([f64; 2], Vec3) {
  (
    [opening_of(width) * BED_SHARE, FLAMES],
    Vec3::new(0.0, HEARTHSTONE + ASH_DEPTH, fire_z()),
  )
}

/// The fire in an opening `opening` metres wide: the bed of ash, the embers on it and
/// the split logs on the firedogs.
pub(in crate::furniture) fn fire_bed(kit: &mut Kit, opening: f64) {
  let bed = opening * BED_SHARE;
  let z = fire_z();
  let ash_depth = (JAMB_DEPTH - FIREBACK) * ASH_SHARE;
  let (half_width, half_depth) = (bed * ASH_SPREAD / 2.0, ash_depth / 2.0);

  kit.solid(
    lump(1.0, kit.detail.cuts(ASH_CUTS), ASH_LUMPS, SEED)
      .bent(|point| {
        Vec3::new(
          point.x * half_width,
          point.y * ASH_DEPTH,
          point.z * half_depth,
        )
      })
      .moved(Vec3::new(0.0, HEARTHSTONE, z)),
    &Paint::new(ASH, Surface::Stone).mottled(ASH_MOTTLE),
    Shading::Round,
  );
  embers(kit, bed, ash_depth);

  for log in &LOGS {
    split_log(kit, log, bed, z);
  }
}

/// The embers on the ash, brightest at the heart of the bed.
fn embers(kit: &mut Kit, bed: f64, ash_depth: f64) {
  let z = fire_z();
  let (reach_x, reach_z) = (bed * EMBER_SPREAD.0 / 2.0, ash_depth * EMBER_SPREAD.1 / 2.0);

  if !kit.shows(EMBER.1) {
    // From far off the embers blur to one glowing bed, of their mean brightness.
    kit.block(
      &ember().toned(f64::midpoint(DULL_EMBER, 1.0)),
      [reach_x * 2.0, EMBER.1, reach_z * 2.0],
      Vec3::new(0.0, HEARTHSTONE + ASH_DEPTH / 2.0, z),
    );

    return;
  }

  let mut rng = Mulberry32::new(SEED);

  for at in 0..kit.detail.count(EMBERS) {
    let (x, deep) = (rng.next_f64() * 2.0 - 1.0, rng.next_f64() * 2.0 - 1.0);
    let off_middle = (x * x + deep * deep).min(1.0);
    let radius = EMBER.0 + (EMBER.1 - EMBER.0) * rng.next_f64();
    let bright = DULL_EMBER + (1.0 - DULL_EMBER) * (1.0 - off_middle) * rng.next_f64().sqrt();
    let shape = lump(
      radius,
      kit.detail.cuts(EMBER_CUTS),
      EMBER_LUMPS,
      SEED + index(at),
    )
    .moved(Vec3::new(
      x * reach_x,
      HEARTHSTONE + ASH_DEPTH * (1.0 - off_middle),
      z + deep * reach_z,
    ));

    kit.solid(shape, &ember().toned(bright), Shading::Flat);
  }
}

/// The cross-section of a split log of `radius`, (side, up) with its foot at the
/// origin, the round drawn in `pieces`: a half lying on its split face, or a quarter
/// lying on one of its two. `bark` takes that much off the round, for the bark laid on
/// it.
fn section(radius: f64, quartered: bool, pieces: usize, bark: f64) -> Vec<(f64, f64)> {
  let round = radius - bark;

  if quartered {
    let corner = -radius / 2.0;
    let mut outline = vec![(corner, 0.0)];

    outline.extend((0..=pieces).map(|piece| {
      let angle = std::f64::consts::FRAC_PI_2 * real(piece) / real(pieces);

      (corner + round * angle.cos(), round * angle.sin())
    }));

    outline
  } else {
    (0..=pieces)
      .map(|piece| {
        let angle = std::f64::consts::PI * real(piece) / real(pieces);

        (round * angle.cos(), round * angle.sin())
      })
      .collect()
  }
}

/// The bark on the round of a split log: a band from `radius` less [`BARK`] out to
/// `radius`, (side, up) as [`section`].
fn bark_band(radius: f64, quartered: bool, pieces: usize) -> Vec<(f64, f64)> {
  let (corner, sweep) = if quartered {
    (-radius / 2.0, std::f64::consts::FRAC_PI_2)
  } else {
    (0.0, std::f64::consts::PI)
  };
  let arc = |reach: f64, piece: usize| {
    let angle = sweep * real(piece) / real(pieces);

    (corner + reach * angle.cos(), reach * angle.sin())
  };
  let mut outline: Vec<(f64, f64)> = (0..=pieces).map(|piece| arc(radius, piece)).collect();

  outline.extend((0..=pieces).rev().map(|piece| arc(radius - BARK, piece)));

  outline
}

/// One split log laid on the fire whose bed is `bed` metres wide, its middle `z`.
fn split_log(kit: &mut Kit, log: &Split, bed: f64, z: f64) {
  let turn = log.turn.to_radians();
  let length = bed * log.length;
  let along = Vec3::new(turn.cos(), 0.0, turn.sin());
  let foot = Vec3::new(0.0, HEARTHSTONE + DOG_HEIGHT + log.rest, z + log.out);
  let rise = Vec3::Y * (log.lift / 2.0);
  let (west, east) = (
    foot - along * (length / 2.0) - rise,
    foot + along * (length / 2.0) + rise,
  );
  let axis = (east - west).unit_or(Vec3::X);
  let pieces = (kit.fair_sides(ROUND_PIECES) / if log.quartered { 2 } else { 1 }).max(2);
  let near = kit.shows(log.radius);
  let bark = if near { BARK } else { 0.0 };
  let split_wood = kit.grained(&pale_wood().toned(SCORCHED), axis);

  kit.solid(
    prism(
      &section(log.radius, log.quartered, pieces, bark),
      west,
      east,
      Vec3::Y,
    ),
    &split_wood,
    Shading::Flat,
  );

  if !near {
    return;
  }

  kit.solid(
    prism(
      &bark_band(log.radius, log.quartered, pieces),
      west,
      east,
      Vec3::Y,
    ),
    &kit.grained(&dark_wood().on(Surface::Bark).toned(CHARRED), axis),
    Shading::Soft,
  );

  // The charred ends, standing a hair proud of the log.
  let charred: Vec<(f64, f64)> = section(log.radius, log.quartered, pieces, 0.0)
    .into_iter()
    .map(|(side, up)| (side * CHAR.1, up * CHAR.1))
    .collect();

  for (end, inward) in [(west, axis), (east, -axis)] {
    kit.solid(
      prism(
        &charred,
        end - inward * (CHAR.1 - 1.0) * log.radius,
        end + inward * CHAR.0,
        Vec3::Y,
      ),
      &soot(),
      Shading::Flat,
    );
  }

  // The underside, burning through.
  let seam: Vec<(f64, f64)> = section(log.radius, log.quartered, pieces, bark)
    .into_iter()
    .map(|(side, up)| (side * GLOW_SEAM.1, up * GLOW_SEAM.1))
    .collect();
  let (middle, half) = ((west + east) * 0.5, axis * (length * GLOW_SEAM.2 / 2.0));
  let down = Vec3::Y * GLOW_SEAM.0;

  kit.solid(
    prism(&seam, middle - half - down, middle + half - down, Vec3::Y),
    &ember(),
    Shading::Flat,
  );
}
