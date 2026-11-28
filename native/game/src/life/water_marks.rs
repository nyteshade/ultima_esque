//! The rings fish, rain and ships leave on the water.

use rules::outdoor_life::{FishRises, RISE_RINGS, Rain, RainRings, WAKE_SIZE, fish_can_rise};
use rules::sea_ice::sea_ice_at;
use rules::{RippleRings, ShownRing};
use world::rng::Mulberry32;
use world::wrap::nearest_wrapped_delta;
use world::{Manifest, WorldSampler};

use super::life_moment::LifeMoment;

/// How far from the camera a ship's wake ring is made, in meters. A wake ring grows to
/// nine meters across; at this distance it is a few pixels wide and the haze has all but
/// hidden it. Ships are kept within sixty tiles of the avatar (`HORIZON` in
/// `ship_courses.rs`), so this is what decides which of them leave a ring that is drawn.
const WAKE_REACH: f64 = 150.0;

/// Ice over more than this share of the water bears weight, so no fish rises through it
/// and no drop marks it. Same value as `BEARING_ICE` in `collision/footing_at.rs`.
const BEARING_ICE: f64 = 0.5;

/// Seed of the draws that place fish and drops. The browser draws them with
/// `Math.random`, so no two runs are alike; a fixed seed here makes a screenshot or a
/// bench the same every run. Any number would do: this one is "rings" as near as
/// hexadecimal digits spell it.
const SEED: u32 = 0x0002_19e5;

/// The rings fish, rain and ships leave on the water near the avatar, moved on one frame
/// at a time as `update` in `renderer/outdoor-life.js` moves them.
///
/// The rings go into a [`RippleRings`] of their own, beside the one a swimmer's strokes
/// fill (`player/swimmer_marks.rs`): the two are stepped by different owners, and a heavy
/// shower alone asks for all [`rules::RING_COUNT`] of them.
#[derive(Debug, Clone)]
pub struct WaterMarks {
  /// The rings on the water.
  rings: RippleRings,
  /// When and where a fish rises.
  fish: FishRises,
  /// The rings rain leaves.
  rain: RainRings,
  /// The source of the draws that place fish and drops.
  random: Mulberry32,
  /// Every ring as the last frame left it, kept to be handed out without allocating.
  shown: Vec<ShownRing>,
}

impl Default for WaterMarks {
  fn default() -> Self {
    Self::new()
  }
}

impl WaterMarks {
  /// No rings on the water yet.
  #[must_use]
  pub fn new() -> Self {
    Self {
      rings: RippleRings::new(),
      fish: FishRises::new(),
      rain: RainRings::new(),
      random: Mulberry32::new(SEED),
      shown: Vec::with_capacity(rules::RING_COUNT),
    }
  }

  /// Moves the marks on by the moment's frame: a fish rises now and then on any water
  /// near the avatar, rain pocks any water near it, and each ship under way leaves a ring
  /// astern of itself. `wakes` are the points astern of the ships that should spread a
  /// ring this frame, in meters east and south, as `ShipCourses::step` gives them.
  ///
  /// A ring is made only where there is water: the ground there is under the sea and
  /// nothing bears weight on it, which is the rule [`fish_can_rise`] states and the rain
  /// rule asks for itself.
  pub fn step(
    &mut self,
    moment: &LifeMoment,
    manifest: &Manifest,
    sampler: &WorldSampler<'_>,
    wakes: &[[f64; 2]],
  ) {
    let tile = manifest.tile_size_meters;
    let sea_level = manifest.sea_level * tile;
    let map = [
      f64::from(manifest.width_tiles) * tile,
      f64::from(manifest.height_tiles) * tile,
    ];
    let [ax, az] = moment.avatar_meters(tile);
    let [cx, _, cz] = moment.camera;
    let sea = &moment.sea;
    let ground_at = |x: f64, z: f64| sampler.height_at(x / tile, z / tile) * tile;
    // What there is to stand on: the ground, or the top of a floe of sea ice where one
    // lies over the water. The same rule `Collision::footing_at` follows, without its
    // bridge decks: a ring under a bridge's deck is hidden by the deck anyway.
    let footing_at = |x: f64, z: f64| {
      let ground = ground_at(x, z);

      if ground < sea_level && sea_ice_at(x, z, map[0], map[1]) > BEARING_ICE {
        sea_level + sea.rise_at(x, z)
      } else {
        ground
      }
    };
    let Self {
      rings,
      fish,
      rain,
      random,
      shown,
    } = self;
    let mut draw = || random.next_f64();

    // A fish rises now and then on any water near by, and leaves a ring or two. They rise
    // most in the calm of morning and evening, and not at all through ice.
    if let Some([fx, fz]) = fish.step(moment.dt, [ax, az], moment.day, moment.wind, &mut draw)
      && fish_can_rise(ground_at(fx, fz), footing_at(fx, fz), sea_level)
    {
      for size in RISE_RINGS {
        rings.emit(fx, fz, size);
      }
    }

    // Rain pocks any water near the avatar with small rings.
    let falling = Rain {
      avatar: [ax, az],
      fall: moment.fall,
      freezing: moment.freezing,
      sea: sea_level,
    };

    for ring in rain.step(moment.dt, &falling, ground_at, &mut draw) {
      rings.emit(ring.x, ring.z, ring.size);
    }

    // Each ship under way leaves a ring astern of itself, if it is near enough the camera
    // to be seen.
    for &[wx, wz] in wakes {
      let away = nearest_wrapped_delta(wx, cx, map[0]).hypot(nearest_wrapped_delta(wz, cz, map[1]));

      if away <= WAKE_REACH && fish_can_rise(ground_at(wx, wz), footing_at(wx, wz), sea_level) {
        rings.emit(wx, wz, WAKE_SIZE);
      }
    }

    // Round the camera, so that each ring is at its copy nearest it when the camera
    // crosses the map's seam.
    rings.update_near(moment.dt, [cx, cz], map);
    shown.clear();
    shown.extend(rings.shown());
  }

  /// Every ring as it now shows. A spent ring has no glow.
  #[must_use]
  pub fn rings(&self) -> &[ShownRing] {
    &self.shown
  }
}
