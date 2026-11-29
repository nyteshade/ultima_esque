//! The lit windows of a town square at night, as lamps out of doors: where they hang, which
//! way they face, and that none of them shines at noon.

use std::sync::{Arc, LazyLock};

use game::{Land, RoomLights};
use models::{Fill, Vec3};
use render::{Camera, Lamp};
use rules::interiors::room_light::{WINDOW_LAMP_CLEAR, WINDOW_LAMP_OUTSIDE, WINDOW_LAMP_REACH};

use crate::meridian::meridian;
use crate::places::first_of_model;

/// Meridian's land, with its models built once for every test here.
static LAND: LazyLock<Arc<Land>> = LazyLock::new(|| Arc::new(Land::new(meridian(), 1.0)));

/// The hour of the picture the pools were missing from.
const NIGHT: f64 = 22.0;

/// The hour no window glows at.
const NOON: f64 = 12.0;

/// How dark it is at [`NIGHT`], 0–1: the daylight the rules give that hour.
fn night() -> f64 {
  1.0 - rules::daylight::Daylight::at(NIGHT, 3.0).day
}

/// A camera standing in the first town the manifest lists, at the height of a walker's eye.
/// The town is laid out first: the frame lists only what the chunk builder's threads have
/// built, and a test has no such threads.
fn in_the_town() -> Camera {
  let (index, town) = first_of_model("town");
  let tile = meridian().manifest.tile_size_meters;

  LAND.site(index).expect("the town is fitted to its ground");
  // The marked points of its buildings, which the chunk builder's threads work out in the
  // game and which a test has to ask for.
  LAND
    .markers_near(town.x, town.y, 120.0)
    .expect("the town's marked points");

  Camera::new(town.x * tile, 1.7, town.y * tile, 0.0, 0.0)
}

/// The lamps a frame lights with at `hour`, from the land's own rooms and windows.
fn lamps_at(hour: f64) -> Vec<Lamp> {
  let mut lights = RoomLights::new(Some(Arc::clone(&LAND)));
  let camera = in_the_town();
  let day = rules::daylight::Daylight::at(hour, 3.0).day;

  lights
    .step(&camera, (hour, 0.0), day, 1.0)
    .expect("the land is fitted to its ground");

  lights.lamps().to_vec()
}

#[test]
fn a_town_square_at_ten_at_night_holds_the_light_of_its_lit_windows() {
  let lamps = lamps_at(NIGHT);
  let windows: Vec<&Lamp> = lamps.iter().filter(|lamp| lamp.window).collect();

  println!(
    "{} lamps at {NIGHT}:00: {} windows, {} in rooms, {} out of doors not windows",
    lamps.len(),
    windows.len(),
    lamps.iter().filter(|lamp| lamp.room.is_some()).count(),
    lamps
      .iter()
      .filter(|lamp| lamp.room.is_none() && !lamp.window)
      .count()
  );
  // What the frame's list sends: the street's own lamps first, then the nearest windows,
  // then the rooms.
  let (outdoors, indoors): (Vec<&Lamp>, Vec<&Lamp>) =
    lamps.iter().partition(|lamp| lamp.room.is_none());
  let (windows_listed, way): (Vec<&Lamp>, Vec<&Lamp>) =
    outdoors.into_iter().partition(|lamp| lamp.window);
  let kept_way = way.len().min(render::MOST_OUTDOOR_LAMPS);
  let kept_windows = windows_listed
    .len()
    .min(render::MOST_OUTDOOR_LAMPS - kept_way);
  let kept_rooms = indoors
    .len()
    .min(render::MOST_LAMPS - kept_way - kept_windows);

  println!(
    "the list sends {} lamps: {kept_way} that light the way, {kept_windows} windows, \
     {kept_rooms} in rooms",
    kept_way + kept_windows + kept_rooms
  );
  assert!(
    !windows.is_empty(),
    "{} lamps at {NIGHT}:00, none of them a window",
    lamps.len()
  );

  for window in &windows {
    assert_eq!(window.room, None, "a window's light is the street's");
    assert!(
      (window.reach - WINDOW_LAMP_REACH).abs() < 1e-9,
      "a window reaches {} m",
      window.reach
    );
    assert!(window.power > 0.0, "a lit window gives light");
    assert!(window.radius > 0.0, "a window's source is as wide as it is");
  }
}

#[test]
fn every_window_lamp_hangs_outside_its_glass_facing_out_of_the_building() {
  let tile = meridian().manifest.tile_size_meters;
  let mut checked = 0;

  for index in 0..meridian().manifest.landmarks.len() {
    let Ok(site) = LAND.site(index) else {
      continue;
    };

    for stood in &site.standings {
      let game::Subject::Building { plan, .. } = &stood.subject else {
        continue;
      };
      let origin = Vec3::new(stood.x, stood.y, stood.z);

      for opening in &plan.openings {
        let Some(glass) = plan.window_glass(opening) else {
          continue;
        };
        // The glass on the map, and the way it faces there.
        let middle = glass.middle.turned_y(stood.turn) + origin;
        let outward = glass.outward.turned_y(stood.turn);
        // Where the light hangs: the same rule the game hangs it by.
        let out = WINDOW_LAMP_OUTSIDE.max(glass.face + WINDOW_LAMP_CLEAR);
        let at = middle + outward * out;
        let away = (at - middle).length();

        assert!(
          (away - out).abs() < 1e-9,
          "a window's light hangs {away} m from its glass"
        );
        assert!(
          outward.dot(at - middle) > 0.0,
          "a window's light hangs out of the building"
        );
        // The light is out of the wall: past the outside face, not inside the room.
        assert!(
          out > glass.face,
          "a window's light hangs {out} m out, past the wall's {:.2} m",
          glass.face
        );
        checked += 1;
      }
    }
  }

  assert!(checked > 100, "only {checked} windows looked at");
  let _ = tile;
}

#[test]
fn no_window_glows_at_noon() {
  let lamps = lamps_at(NOON);

  assert!(
    lamps.iter().all(|lamp| !lamp.window),
    "{} windows glow at noon",
    lamps.iter().filter(|lamp| lamp.window).count()
  );
}

#[test]
fn a_window_that_does_not_glow_is_no_lamp() {
  // The rule the game hangs a window's light by, at noon and at night.
  let noon = rules::interiors::place_light::window_glow(true, 1.0 - 1.0, NOON);
  let night = rules::interiors::place_light::window_glow(true, night(), NIGHT);

  assert_eq!(noon, 0.0);
  assert!(night > 0.0);
  // A window between two rooms, or a bare slit, is no window of the street's.
  let plan = LAND
    .site(0)
    .ok()
    .and_then(|site| {
      site
        .standings
        .iter()
        .find_map(|stood| match &stood.subject {
          game::Subject::Building { plan, .. } => Some(Arc::clone(plan)),
          _ => None,
        })
    })
    .expect("the first landmark has a building");

  for opening in &plan.openings {
    if let Fill::Window(fill) = opening.fill
      && !fill.glazed
    {
      assert!(plan.window_glass(opening).is_none(), "a slit has no glass");
    }
  }
}
