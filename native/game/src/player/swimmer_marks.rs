//! The marks the avatar leaves in the water.

use rules::avatar::AvatarState;
use rules::water_surface::Sea;
use rules::{
  BUBBLE_COUNT, BubbleStream, Collision, RippleRings, ShownBubble, ShownRing, Swimmer,
  SwimmerRings, is_wading,
};
use world::rng::Mulberry32;
use world::{World, WorldSampler};

/// How far above the avatar's feet its head is, where a diver's bubbles leave, in meters.
/// Same value as the `+ 0.6` in `bubbles(dt, target.x, avatar.altitude + 0.6, …)` in
/// outdoor-life.js.
const HEAD_HEIGHT: f64 = 0.6;

/// Seed of the draws that scatter a diver's bubbles. The browser version draws them with
/// `Math.random`, so no two dives are alike; a fixed seed here makes a screenshot or a
/// bench the same every run. Any number would do: this one is "bubbles" as near as
/// hexadecimal digits spell it.
const BUBBLE_SEED: u32 = 0x0b0b_b1e5;

/// The rings a swimmer spreads on the water and the bubbles a diver breathes out, moved on
/// one frame at a time as `update` in outdoor-life.js moves them. Fish that rise and rain
/// that pocks the water leave rings too, in phases 7 and 6.
#[derive(Debug, Clone)]
pub(super) struct SwimmerMarks {
  /// The rings on the water.
  rings: RippleRings,
  /// When the avatar starts a ring.
  strokes: SwimmerRings,
  /// The bubbles a diver breathes out.
  stream: BubbleStream,
  /// The source of the bubbles' scatter.
  random: Mulberry32,
  /// Every bubble as the last frame left it.
  bubbles: [ShownBubble; BUBBLE_COUNT],
}

impl SwimmerMarks {
  /// No marks yet, for `avatar` as it has just been set down in `world`, whose sea is
  /// `sea` at this moment. The rule of its rings starts knowing whether it is afloat, so
  /// that being set down afloat is not taken for breaking the surface.
  pub(super) fn new(
    avatar: &AvatarState,
    world: &World,
    sampler: &WorldSampler<'_>,
    collision: &Collision,
    sea: &Sea,
  ) -> Self {
    let sea_level_meters = world.manifest.sea_level * world.manifest.tile_size_meters;
    let mut stream = BubbleStream::new(sea_level_meters);
    // A frame of no length with nobody diving shows every bubble as spent, and draws no
    // number.
    let bubbles = stream.step(0.0, [0.0, sea_level_meters, 0.0], false, sea, &mut || 0.0);
    let mut marks = Self {
      rings: RippleRings::new(),
      strokes: SwimmerRings::default(),
      stream,
      random: Mulberry32::new(BUBBLE_SEED),
      bubbles,
    };

    // A frame of no length tells the rule how the avatar starts; the rings it would start
    // for that are not started.
    marks.strokes.step(
      0.0,
      &Swimmer::from(avatar),
      marks.wading(avatar, world, sampler, collision, sea),
    );

    marks
  }

  /// Whether `avatar` is in the water's surface, where `sea` has it at this moment:
  /// swimming at it or wading in the shallows, with nothing over the water to stand on.
  fn wading(
    &self,
    avatar: &AvatarState,
    world: &World,
    sampler: &WorldSampler<'_>,
    collision: &Collision,
    sea: &Sea,
  ) -> bool {
    let tile = world.manifest.tile_size_meters;

    // The ground under the avatar, and what there is to stand on there: the ground, a
    // bridge's deck or a floe of sea ice.
    is_wading(
      &Swimmer::from(avatar),
      sampler.height_at(avatar.x, avatar.y) * tile,
      collision.ground_at(sampler, sea, avatar.x, avatar.y) * tile,
      world.manifest.sea_level * tile + sea.rise_at(avatar.x * tile, avatar.y * tile),
    )
  }

  /// Moves the marks on by a frame of `dt` seconds, after `avatar` has moved through `sea`:
  /// a ring with every stroke of a swimmer or a wader and a burst when the surface is
  /// broken, each spreading and fading; and a diver's bubbles, rising from its head to
  /// where the surface now is.
  pub(super) fn step(
    &mut self,
    dt: f64,
    avatar: &AvatarState,
    world: &World,
    sampler: &WorldSampler<'_>,
    collision: &Collision,
    sea: &Sea,
  ) {
    let tile = world.manifest.tile_size_meters;
    let (east, south) = (avatar.x * tile, avatar.y * tile);
    let random = &mut self.random;

    self.bubbles = self.stream.step(
      dt,
      [east, avatar.altitude + HEAD_HEIGHT, south],
      avatar.submerged,
      sea,
      &mut || random.next_f64(),
    );

    let wading = self.wading(avatar, world, sampler, collision, sea);

    for size in self.strokes.step(dt, &Swimmer::from(avatar), wading) {
      self.rings.emit(east, south, size);
    }

    // Round the swimmer, so that each ring is at its copy nearest them when they cross
    // the map's seam.
    self.rings.update_near(
      dt,
      [east, south],
      [
        f64::from(world.manifest.width_tiles) * tile,
        f64::from(world.manifest.height_tiles) * tile,
      ],
    );
  }

  /// Every ring as it now shows. A spent ring has no glow.
  pub(super) fn rings(&self) -> Vec<ShownRing> {
    self.rings.shown().collect()
  }

  /// Every bubble as it now shows. A spent bubble has no radius.
  pub(super) fn bubbles(&self) -> &[ShownBubble] {
    &self.bubbles
  }
}
