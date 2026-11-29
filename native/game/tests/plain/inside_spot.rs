//! Where `--inside KIND` sets the avatar down: the clearest floor of the largest
//! ground-floor room of the nearest building of that kind, clear of its furniture and its
//! walls, so that the avatar's feet are not inside a barrel.

use models::{BuildingKind, BuildingPlan, Room, Vec3};

use super::meridian::meridian;
use super::tap_room_setup::AT;

/// How far the chosen spot must be from every piece of furniture's footprint and from the
/// room's walls, in metres: the avatar's own radius, so that it stands clear.
const CLEAR: f64 = 0.4;

/// How far from `--at` a building of a kind is looked for, in metres: the same reach
/// `inside_building` searches, so that every kind the default world has near the picture
/// is found.
const REACH: f64 = 4000.0;

/// How far a point is from a piece of furniture's footprint, in metres: zero inside it.
fn away_from(placed: &models::Placed, x: f64, z: f64) -> f64 {
  let extent = placed.piece.extent();
  let local = Vec3::new(x - placed.x, 0.0, z - placed.z).turned_y(-placed.turn);
  let across = (local.x.abs() - extent.half_width).max(0.0);
  let along = (local.z.abs() - extent.half_depth).max(0.0);

  across.hypot(along)
}

/// The largest ground-floor room of a plan, as `inside_building` picks it.
fn largest_ground_room(plan: &BuildingPlan) -> Option<&Room> {
  plan
    .rooms
    .iter()
    .filter(|room| room.storey == 0)
    .max_by(|a, b| {
      ((a.east - a.west) * (a.south - a.north))
        .total_cmp(&((b.east - b.west) * (b.south - b.north)))
    })
}

#[test]
fn the_avatar_is_set_down_clear_of_the_furniture_and_the_walls() {
  let world = meridian();
  let mut options = game::Options::from_arguments(std::iter::empty()).expect("the options");
  options.at = Some(AT);
  let land = game::shared_land(&world, &options).expect("the land");
  let tile = world.manifest.tile_size_meters;
  let mut checked = Vec::new();

  for kind in BuildingKind::ALL {
    let Ok(Some((x, y))) = game::inside_building(&land, kind, AT.0, AT.1) else {
      // A kind the default world has no building of near the picture: nothing to check.
      continue;
    };
    let (spot_east, spot_south) = (x * tile, y * tile);
    // The building the spot is in, and the room it is the clearest floor of.
    let mut measured = None;

    for near in land
      .sites_near(spot_east, spot_south, REACH)
      .expect("the land's sites")
    {
      for stood in &near.site.standings {
        let game::Subject::Building { plan, .. } = &stood.subject else {
          continue;
        };

        if plan.kind != kind {
          continue;
        }

        let origin = (stood.x + near.shift.0, stood.z + near.shift.1);
        let local = (Vec3::new(spot_east, 0.0, spot_south) - Vec3::new(origin.0, 0.0, origin.1))
          .turned_y(-stood.turn);
        let Some(room) = largest_ground_room(plan) else {
          continue;
        };

        if !room.holds(local.x, local.z) {
          continue;
        }

        let walls = (local.x - room.west)
          .min(room.east - local.x)
          .min(local.z - room.north)
          .min(room.south - local.z);
        let furniture = plan
          .furniture
          .iter()
          .filter(|placed| placed.storey == room.storey && room.holds(placed.x, placed.z))
          .map(|placed| away_from(placed, local.x, local.z))
          .fold(f64::MAX, f64::min);

        measured = Some((walls, furniture));
      }
    }

    let (walls, furniture) = measured.unwrap_or_else(|| {
      panic!(
        "--inside {}: the spot {x:.2},{y:.2} is in no room of a {} near the picture",
        kind.name(),
        kind.name()
      )
    });

    println!(
      "--inside {:14}: {walls:.3} m from the walls, {furniture:.3} m from the furniture",
      kind.name()
    );
    assert!(
      walls >= CLEAR,
      "--inside {}: the spot stands {walls:.3} m from a wall, not {CLEAR}",
      kind.name()
    );
    assert!(
      furniture >= CLEAR,
      "--inside {}: the spot stands {furniture:.3} m from a piece of furniture, not {CLEAR}",
      kind.name()
    );
    checked.push(kind.name());
  }

  // The default world has most of the kinds near the picture: a spot that was never
  // measured would pass this test for nothing.
  assert!(
    checked.len() >= 15,
    "only {} kinds were measured: {checked:?}",
    checked.len()
  );
}
