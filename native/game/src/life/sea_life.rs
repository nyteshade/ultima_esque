//! The ships at sea near the avatar, each riding the swell on its course.

use models::Vec3;
use render::{LooseThing, ModelId, narrow};
use rules::people::ShipCourses;
use world::{Manifest, WorldSampler};

use super::life_moment::LifeMoment;
use crate::land::{about, after};

/// The ships at sea near the avatar.
pub struct SeaLife<'world> {
  /// The rule that sails them.
  ships: ShipCourses<'world>,
  /// The points astern of the ships that should spread a wake ring this frame, in meters
  /// east and south, kept from frame to frame so that no frame allocates one.
  wakes: Vec<[f64; 2]>,
}

/// A turn of `heading` about the vertical, then a tip of `pitch` about the thing's own x
/// and a roll of `roll` about its own z: three.js's `rotation` in the order `YXZ`, as a
/// unit quaternion of single precision.
#[must_use]
pub fn turned_yxz(heading: f64, pitch: f64, roll: f64) -> [f32; 4] {
  after(
    about(Vec3::Y, heading),
    after(about(Vec3::X, pitch), about(Vec3::Z, roll)),
  )
  .map(narrow)
}

impl<'world> SeaLife<'world> {
  /// No ships out yet.
  #[must_use]
  pub fn new(manifest: &'world Manifest, sampler: &'world WorldSampler<'world>) -> Self {
    Self {
      ships: ShipCourses::new(manifest, sampler),
      wakes: Vec::new(),
    }
  }

  /// Sails every ship on by the moment's frame and gives each as a thing drawn from
  /// `cog`, the ship's model.
  pub fn step(&mut self, moment: &LifeMoment, cog: ModelId) -> Vec<LooseThing> {
    // The wakes the ships leave are rings on the water, which `WaterMarks` spreads.
    self.wakes.clear();
    self.wakes.extend(self.ships.step(
      moment.dt,
      [moment.avatar[0], moment.avatar[1]],
      moment.wind,
      &moment.sea,
    ));

    self
      .ships
      .ships()
      .iter()
      .map(|ship| LooseThing {
        model: cog,
        place: [ship.px, ship.py, ship.pz],
        turn: turned_yxz(ship.heading, ship.pitch, ship.roll),
        scale: 1.0,
        tint: [1.0; 3],
        leaf_tint: [1.0; 3],
        level: None,
      })
      .collect()
  }

  /// The points astern of the ships under way that should spread a wake ring this frame,
  /// in meters east and south, as the last [`SeaLife::step`] left them.
  #[must_use]
  pub fn wakes(&self) -> &[[f64; 2]] {
    &self.wakes
  }
}
