//! The travellers on the roads, their pack mules and their camps for the night.

use models::{LifeKind, LifePiece, Species};
use render::{Lamp, Living, LivingPose};
use rules::character::{Stance, seated_at};
use rules::color::srgb_to_linear;
use rules::people::{
  ASLEEP_LEAN, ASLEEP_LIFT, FIRE_LIGHT_COLOR, FIRE_LIGHT_DECAY, FIRE_LIGHT_REACH, RoadWalkers,
};
use rules::wildlife::{GRAZER_LEGS, MULE_NECK, leg_swing};
use world::{Manifest, WorldSampler};

use super::figure_gaits::FigureGaits;
use super::life_moment::LifeMoment;
use super::look::Look;
use super::wild_life::beast_bones;

/// The ground a traveller stands on, in tiles at a place in tiles.
type Ground<'world> = Box<dyn Fn(f64, f64) -> f64 + 'world>;

/// A pack mule's coat and belly, as sRGB bytes. Same values as `loadPackMule` in
/// pack-mule.js: `#6b5a48` and `#8a7a66`.
const MULE_COAT: [u8; 3] = [0x6b, 0x5a, 0x48];
/// See [`MULE_COAT`].
const MULE_BELLY: [u8; 3] = [0x8a, 0x7a, 0x66];

/// How wide and how tall a campfire's flames are at full blaze, in metres: the browser's
/// flame is a cone 0.2 m in radius and 0.6 m tall (campfire.js), stretched each frame by
/// `flame_size`.
const FLAME: [f64; 2] = [0.4, 0.6];

/// How large a campfire's glow is, as the radius of the ball its light falls off from, in
/// metres: the bed of embers under the logs.
const FIRE_SOURCE: f64 = 0.2;

/// A dye of no colour of its own.
const UNDYED: [f64; 4] = [1.0, 1.0, 1.0, 0.0];

/// Every traveller's number starts here, so that the figures' gaits are told apart from
/// the townsfolk's and the farmhands'.
pub(super) const TRAVELLER_NUMBERS: u64 = 1 << 40;

/// Where a camp's fire burns this frame, and how: what the run hangs a camp, a flame and
/// a light on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CampFire {
  /// The fire's place, in metres east, up and south.
  pub at: [f64; 3],
  /// How large its flame is, as shares of the model's width, height and depth.
  pub flame: [f64; 3],
  /// How bright its light is, in three.js's units for a point light.
  pub light: f64,
}

/// The travellers on the roads near the avatar.
pub struct RoadLife<'world> {
  /// The rule that walks them.
  walkers: RoadWalkers<'world, Ground<'world>>,
}

impl<'world> RoadLife<'world> {
  /// Nobody on the roads yet.
  #[must_use]
  pub fn new(manifest: &'world Manifest, sampler: &'world WorldSampler<'world>) -> Self {
    let ground: Ground<'world> = Box::new(move |x, y| sampler.height_at(x, y));

    Self {
      walkers: RoadWalkers::new(manifest, sampler, ground),
    }
  }

  /// The traveller within speaking distance of a place, in tiles, if there is one awake.
  #[must_use]
  pub fn near(&self, x: f64, y: f64) -> Option<rules::Spot> {
    self.walkers.near(x, y)
  }

  /// Moves everyone on the roads on by the moment's frame; adds each traveller and mule
  /// to `living` and each fire's light and flames to `lamps`, and gives the camps' fires.
  pub fn step(
    &mut self,
    moment: &LifeMoment,
    gaits: &mut FigureGaits,
    living: &mut Vec<Living>,
    lamps: &mut Vec<Lamp>,
  ) -> Vec<CampFire> {
    let mut fires = Vec::new();

    self.walkers.update(
      moment.dt,
      [moment.avatar[0], moment.avatar[1]],
      moment.day,
      moment.abed,
      moment.fall,
    );

    for walker in self.walkers.walkers() {
      // By the fire there is no seat: a camper sits on the ground, knees drawn up.
      let stance = if walker.seated && !walker.asleep {
        Stance::SittingOnGround
      } else {
        Stance::Ground
      };
      let look = Look::of_figure(&walker.look, true, walker.id).with(&[LifePiece::Kit]);
      let pose = gaits.pose(
        TRAVELLER_NUMBERS + walker.id,
        moment.dt,
        walker.speed,
        stance,
        moment.wind,
      );
      let height = if walker.asleep {
        walker.py + ASLEEP_LIFT
      } else if walker.seated {
        seated_at(walker.py, look.height)
      } else {
        walker.py
      };

      living.push(Living {
        kind: LifeKind::Person,
        variant: look.variant,
        at: [walker.px, height, walker.pz],
        turn: [
          walker.turn,
          if walker.asleep { ASLEEP_LEAN } else { 0.0 },
          0.0,
        ],
        size: look.size(),
        pose: LivingPose::Figure(pose),
        dyes: look.dyes,
        pieces: look.pieces,
      });

      if let Some(mule) = &walker.mule {
        let legs: [f64; GRAZER_LEGS] = std::array::from_fn(|leg| {
          #[expect(clippy::cast_precision_loss, reason = "a leg's number is under four")]
          let index = leg as f64;

          leg_swing(mule.stride, index, mule.swing)
        });
        let [coat, belly] = [MULE_COAT, MULE_BELLY].map(|srgb| {
          let [red, green, blue] = srgb_to_linear(srgb);

          [red, green, blue, 0.0]
        });

        living.push(Living {
          kind: LifeKind::Beast(Species::Mule),
          variant: 0,
          at: [mule.px, mule.py, mule.pz],
          turn: [mule.turn, 0.0, 0.0],
          size: [1.0; 3],
          pose: LivingPose::Bones(beast_bones(legs, MULE_NECK, 0.0)),
          dyes: [coat, belly, UNDYED, UNDYED, UNDYED, UNDYED, UNDYED],
          pieces: LifePiece::mask(&[LifePiece::Pack]),
        });
      }

      if let Some(fire) = walker.fire.filter(|fire| fire.burning) {
        let at = [fire.x, fire.y, fire.z];
        let [red, green, blue] = srgb_to_linear(FIRE_LIGHT_COLOR);
        let [width, height, _] = fire.flame;

        // The fire's flames are the lamp's own, as a hearth's are drawn (`flame/`).
        lamps.push(Lamp {
          at,
          color: [red, green, blue],
          power: fire.light,
          reach: FIRE_LIGHT_REACH,
          decay: FIRE_LIGHT_DECAY,
          radius: FIRE_SOURCE,
          flame: [FLAME[0] * width, FLAME[1] * height],
          room: None,
          facing: None,
          window: false,
        });
        fires.push(CampFire {
          at,
          flame: fire.flame,
          light: fire.light,
        });
      }
    }

    fires
  }
}
