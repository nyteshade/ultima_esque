//! Smoke from the fires inside rooms: a hearth near the camera sends up puffs, and open
//! country has none.

use std::sync::{Arc, LazyLock};

use game::{HearthSmoke, Land, Standing, Subject};
use models::{BuildingKind, Vec3};
use render::Camera;

use crate::meridian::meridian;
use crate::places;

/// Meridian's land, with its models built once for every test here.
static LAND: LazyLock<Arc<Land>> = LazyLock::new(|| Arc::new(Land::new(meridian(), 1.0)));

/// The weather's clock at the moment of the test, in seconds: any moment serves, since a
/// puff's place is a rule of the clock and the smoke shows at every hour.
const SECONDS: f64 = 12.0;

/// How hard the wind blows, 0–1: a breeze, so the puffs lean a little.
const WIND: f64 = 0.3;

/// How high above a room's floor the camera stands, in meters: an eye's height.
const EYE: f64 = 1.6;

/// How far above the sea the ground of the open country stands, in meters: the camera's
/// height there, so that it looks over the fields as a walker does.
const OPEN_EYE: f64 = 2.0;

/// How far from the camera a puff may be, in meters: the hearth's own reach (30 m) and the
/// farthest the wind carries a puff in its life (17 m, `puff_at`'s drift in a gale) and a
/// little for its sway.
const PUFF_REACH: f64 = 50.0;

/// The inn nearest the map's corner, with where it stands.
fn an_inn() -> (Arc<Land>, Standing) {
  let land = Arc::clone(&LAND);
  let stood = (0..meridian().manifest.landmarks.len())
    .filter_map(|index| land.site(index).ok())
    .flat_map(|site| site.standings.clone())
    .find(|stood| {
      matches!(&stood.subject, Subject::Building { plan, .. } if plan.kind == BuildingKind::Inn)
    })
    .expect("the world has an inn");

  (land, stood)
}

/// The map's size in meters, east and south.
fn map_meters() -> (f64, f64) {
  let manifest = &meridian().manifest;
  let tile = manifest.tile_size_meters;

  (
    f64::from(manifest.width_tiles) * tile,
    f64::from(manifest.height_tiles) * tile,
  )
}

#[test]
fn standing_in_an_inn_at_night_there_is_smoke_from_its_hearth() {
  let (land, stood) = an_inn();
  let Subject::Building { plan, .. } = &stood.subject else {
    unreachable!("an inn is a building");
  };
  // The middle of the inn's largest ground-floor room, where its hearth stands.
  let room = plan
    .rooms
    .iter()
    .filter(|room| room.storey == 0)
    .max_by(|a, b| {
      ((a.east - a.west) * (a.south - a.north))
        .total_cmp(&((b.east - b.west) * (b.south - b.north)))
    })
    .expect("the inn has a room");
  let middle = Vec3::new(
    f64::midpoint(room.west, room.east),
    0.0,
    f64::midpoint(room.north, room.south),
  )
  .turned_y(stood.turn);
  let (east, south) = (stood.x + middle.x, stood.z + middle.z);
  let tile = meridian().manifest.tile_size_meters;

  // The inn's models are built first, as the chunk builder's threads build them: the smoke
  // takes only what is built.
  land.markers_near(east / tile, south / tile, 60.0).unwrap();

  let camera = Camera::new(east, stood.y + plan.floor_level(0) + EYE, south, 0.0, 0.0);
  let mut smoke = HearthSmoke::new(Some(Arc::clone(&land)));

  smoke.step(&camera, map_meters(), SECONDS, WIND).unwrap();

  assert!(
    !smoke.puffs().is_empty(),
    "no smoke from the inn's hearth at {east},{south}"
  );
  // Every puff rises from a fire in the room, so it is within a few meters of the camera
  // and above the floor.
  let floor = stood.y + plan.floor_level(0);

  for puff in smoke.puffs() {
    assert!(
      puff.at[1] >= floor,
      "a puff at {} is under the floor at {floor}",
      puff.at[1]
    );
    assert!(
      (puff.at[0] - east).hypot(puff.at[2] - south) < PUFF_REACH,
      "a puff at {:?} is beyond the reach",
      puff.at
    );
  }
}

#[test]
fn standing_in_an_open_field_there_is_no_smoke() {
  let land = Arc::clone(&LAND);
  let (x, y) = places::on_land();
  let tile = meridian().manifest.tile_size_meters;
  let camera = Camera::new(x * tile, OPEN_EYE, y * tile, 0.0, 0.0);
  let mut smoke = HearthSmoke::new(Some(land));

  smoke.step(&camera, map_meters(), SECONDS, WIND).unwrap();

  assert!(
    smoke.puffs().is_empty(),
    "{} puffs of smoke in open country",
    smoke.puffs().len()
  );
}
