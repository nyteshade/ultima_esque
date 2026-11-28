//! What pressing E does where the avatar stands: go down into a dungeon, come back out of
//! one, or leave it to the open world's own rule.

use super::player::Player;

/// How near the way in of a dungeon level the avatar must stand to come back out, in
/// meters: the reach of the level's own door (`rules::interiors::dungeon::LevelPlan`'s
/// `WAY_REACH`).
const WAY_IN_REACH: f64 = 1.8;

/// What pressing E does where the avatar stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Use {
  /// Go down into the dungeon under the mouth at hand.
  Enter,
  /// Come back out of the dungeon the avatar is down in.
  Leave,
  /// Speak to whoever is near, or do nothing: the open world's own rule
  /// (`rules::place_rule::place_use`), which the life run carries out.
  Elsewhere,
}

impl Player {
  /// What pressing E does where the avatar stands, `hail` being who the life run would
  /// speak to if E were pressed now and how far off they are. Down in a dungeon, E at the
  /// way in comes back out. Out in the world, E at a cave or ruins mouth goes down into
  /// it, unless someone stands nearer than the mouth: the browser version's rule, which
  /// speaks to whoever is nearer of the person and the door.
  #[must_use]
  pub fn use_at(&self, hail: Option<f64>) -> Use {
    if let Some(below) = &self.below {
      let [x, _, z] = below.view.life.way_in();
      let origin = below.origin();
      let away = (below.walk.x - (x - origin[0])).hypot(below.walk.z - (z - origin[2]));

      return if away < WAY_IN_REACH {
        Use::Leave
      } else {
        Use::Elsewhere
      };
    }

    let Some(mouth) = self.mouth_at() else {
      return Use::Elsewhere;
    };
    let landmark = &self.world.manifest.landmarks[mouth];
    let tile = self.world.manifest.tile_size_meters;
    // How far the avatar stands from the mouth's own spot, which is the landmark's
    // middle: the same place `doorway_of` measures the entrance by.
    let away = (landmark.x - self.avatar.x).hypot(landmark.y - self.avatar.y) * tile;

    if hail.is_some_and(|person| person < away) {
      return Use::Elsewhere;
    }

    Use::Enter
  }

  /// The landmark whose cave or ruins mouth the avatar stands at, as its place in the
  /// manifest's list, if it stands at one: the browser version's `doorwayOf`, with a
  /// landmark enterable where it leads down into a dungeon.
  #[must_use]
  pub fn mouth_at(&self) -> Option<usize> {
    let manifest = &self.world.manifest;
    let enterable =
      |landmark: &world::Landmark| rules::interiors::DungeonStyle::under(&landmark.model).is_some();
    let found = rules::place_rule::doorway_of(
      manifest,
      enterable,
      self.avatar.x,
      self.avatar.y,
      self.avatar.flying,
    )?;

    manifest
      .landmarks
      .iter()
      .position(|landmark| std::ptr::eq(landmark, found))
  }
}
