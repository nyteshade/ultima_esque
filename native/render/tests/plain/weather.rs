//! The weather as it is drawn: where the cloud map is read, the drops round the eye, the
//! bolt's ribbons, the aurora's curtains and rays, and the order the smoke is laid in.

use render::{
  AuroraVertex, Camera, DropInstance, PuffInstance, SceneBolt, SmokePuff, aurora_ray_texels,
  bolt_corners, cloud_map_per_meter, cloud_map_place,
};
use rules::textures::painted;
use rules::weather::{
  BOLT_POINTS, Bolt, CLOUD_DRIFT, CLOUD_TEXELS, CURTAIN_STRIPS, CURTAINS, DOWNWIND, FALL_HEIGHT,
  FALL_REACH, FallKind, RAY_TEXELS, RAYS, Rainfall, cloud_lookup, cloud_pixel, cloud_tiles,
};
use world::rng::Mulberry32;

/// How far the map runs before it wraps, east and south, in meters: Meridian's.
const MAP: (f64, f64) = (10240.0, 10240.0);

/// How large one repeat of the cloud pattern lies over that map.
fn tiles() -> [f64; 2] {
  cloud_tiles(MAP.0, MAP.1)
}

/// A camera at a place on the map, looking north.
fn camera_at(east: f64, height: f64, south: f64) -> Camera {
  Camera::new(east, height, south, 0.0, 0.0)
}

/// The texel of the painted cloud map a lookup at `place` (0–1 each way, as stored) lands
/// in.
#[expect(
  clippy::cast_possible_truncation,
  clippy::cast_sign_loss,
  reason = "a share from 0 up to 1 of the map's side, which is a whole number of texels"
)]
fn texel_at(texels: &[u8], [across, down]: [f64; 2]) -> [u8; 4] {
  let side = f64::from(CLOUD_TEXELS);
  let column = (across * side).floor() as usize;
  let row = (down * side).floor() as usize;
  let at = (row * CLOUD_TEXELS as usize + column) * 4;

  [texels[at], texels[at + 1], texels[at + 2], texels[at + 3]]
}

#[test]
fn the_cloud_map_is_read_where_the_rule_says_the_cloud_over_a_point_is() {
  let texels = painted(CLOUD_TEXELS, cloud_pixel);
  let mut random = Mulberry32::new(17);
  let mut checked = 0;

  for _ in 0..500 {
    let x = random.next_f64() * 40_000.0 - 20_000.0;
    let z = random.next_f64() * 40_000.0 - 20_000.0;
    let seconds = random.next_f64() * 5000.0;
    let place = cloud_map_place(x, z, seconds, tiles());
    let [across, down] = cloud_lookup(x, z, seconds, tiles());

    assert!((0.0..1.0).contains(&place[0]) && (0.0..1.0).contains(&place[1]));
    // The browser version reads its upside-down map at (u, v): what was painted at
    // (u, 1 - v). The map here is stored as painted and read there.
    assert!((place[0] - across.rem_euclid(1.0)).abs() < 1e-9);
    assert!((place[1] - (1.0 - down).rem_euclid(1.0)).abs() < 1e-9);

    // The texel read is the one the rule paints at that point of the pattern, unless the
    // point lies within a hair of a texel's edge.
    let side = f64::from(CLOUD_TEXELS);
    let painted_at = [place[0], place[1]].map(|share| (share * side).floor() / side);
    let near_edge = [place[0], place[1]]
      .iter()
      .any(|share| (share * side).fract() < 1e-6 || (share * side).fract() > 1.0 - 1e-6);

    if !near_edge {
      assert_eq!(
        texel_at(&texels, place),
        cloud_pixel(painted_at[0], painted_at[1])
      );
      checked += 1;
    }
  }

  assert!(checked > 490, "{checked}");
}

#[test]
fn a_meter_moves_the_lookup_as_the_rule_does_and_the_clouds_drift_downwind() {
  let [east, south] = cloud_map_per_meter(tiles());
  let [x, z] = [1234.5, -987.25];
  let here = cloud_map_place(x, z, 0.0, tiles());
  let further = cloud_map_place(x + 1.0, z + 1.0, 0.0, tiles());
  let wrapped = |share: f64| (share + 0.5).rem_euclid(1.0) - 0.5;

  assert!((wrapped(further[0] - here[0]) - east).abs() < 1e-9);
  assert!((wrapped(further[1] - here[1]) - south).abs() < 1e-9);

  // After a while the cloud that was over a point is over one downwind of it.
  let seconds = 60.0;
  let [drift_east, drift_south] = tiles().map(|tile| seconds * CLOUD_DRIFT * tile);
  let later = cloud_map_place(
    x + DOWNWIND.x * drift_east,
    z + DOWNWIND.z * drift_south,
    seconds,
    tiles(),
  );

  assert!(wrapped(later[0] - here[0]).abs() < 1e-9);
  assert!(wrapped(later[1] - here[1]).abs() < 1e-9);
}

#[test]
fn the_drops_stay_in_their_box_round_the_eye_wherever_it_is_on_the_map() {
  let mut rainfall = Rainfall::new();

  // An eye near the map's corner, many laps out and back in.
  for (east, south) in [(3.0, 5.0), (10_238.0, 10_239.0), (-51_200.5, 40_960.25)] {
    let eye = [east, 80.0, south];
    let drops = rainfall
      .update(1.0 / 60.0, eye, FallKind::Rain, 1.0, 1.0)
      .to_vec();
    let camera = camera_at(east, 80.0, south);
    let shown = DropInstance::shown(&drops, &camera, MAP);

    assert_eq!(shown.len(), drops.len());
    assert!(shown.len() > 2500);

    for drop in &shown {
      let [across, height, along] = drop.place;

      assert!(f64::from(across).abs() <= FALL_REACH && f64::from(along).abs() <= FALL_REACH);
      assert!((f64::from(height) - 80.0).abs() <= FALL_HEIGHT);
      assert!((0.0..=1.0).contains(&drop.size));
    }
  }
}

#[test]
fn the_bolts_ribbons_straddle_its_path_across_the_line_of_sight() {
  let mut random = Mulberry32::new(23);
  let bolt = Bolt::lay(2.0, &mut || random.next_f64());
  let eye = [5000.0, 40.0, 7000.0];
  let foot = bolt.foot(eye);
  let camera = camera_at(eye[0], eye[1], eye[2]);
  let corners = bolt_corners(
    &SceneBolt {
      bolt: &bolt,
      foot,
      opacity: 1.0,
    },
    &camera,
    MAP,
  );
  let toward = [bolt.bearing.sin(), bolt.bearing.cos()];

  assert_eq!(corners.len(), 2 * 2 * BOLT_POINTS);

  for (pair, point) in corners.chunks(2).zip(bolt.trunk.iter().chain(&bolt.fork)) {
    let [left, right] = [pair[0], pair[1]].map(|corner| corner.map(f64::from));
    let across = [right[0] - left[0], right[2] - left[2]];

    // As wide as the ribbon there, level, and square to the line from the eye.
    assert!(((across[0].hypot(across[1])) - 2.0 * point.half).abs() < 1e-2);
    assert!((left[1] - right[1]).abs() < 1e-3);
    assert!((across[0] * toward[0] + across[1] * toward[1]).abs() < 1e-2);
    assert!((left[1] - (foot[1] + point.height)).abs() < 1e-2);
  }
}

#[test]
fn the_aurora_hangs_its_three_curtains_far_off_and_high() {
  let corners = AuroraVertex::curtains();

  assert_eq!(corners.len(), CURTAINS.len() * CURTAIN_STRIPS as usize * 6);

  for corner in &corners {
    let [east, up, south] = corner.offset.map(f64::from);
    let away = east.hypot(south);

    // The nearest fold of the nearest curtain to the far end of the farthest.
    assert!((1500.0..3700.0).contains(&away), "{away}");
    assert!((500.0..1800.0).contains(&up), "{up}");
    assert!((corner.curtain as usize) < CURTAINS.len());
    assert!((0.0..=1.0).contains(&corner.on_picture[0]));
  }

  // Every curtain lies to the north, as the rule turns them from north.
  let north = corners
    .iter()
    .filter(|corner| corner.offset[2] < 0.0)
    .count();

  assert_eq!(north, corners.len());
}

#[test]
fn the_aurora_rays_are_clear_at_the_top_and_bottom_and_brightest_low_down() {
  let texels = aurora_ray_texels();
  let rows = RAY_TEXELS;
  let row_mean = |row: u32| {
    texels
      .chunks(RAYS as usize)
      .nth(row as usize)
      .unwrap()
      .iter()
      .map(|&byte| f64::from(byte))
      .sum::<f64>()
      / f64::from(RAYS)
  };

  assert_eq!(texels.len(), (RAYS * rows) as usize);
  assert!(row_mean(0) < 2.0, "{}", row_mean(0));
  assert!(row_mean(rows - 1) < 0.1 * row_mean(rows * 9 / 10));

  let brightest = (0..rows)
    .max_by(|a, b| row_mean(*a).total_cmp(&row_mean(*b)))
    .unwrap();

  // At nine tenths of the way down, where the stops put the ray at its own brightness.
  assert!(
    (f64::from(brightest) / f64::from(rows) - 0.9).abs() < 0.02,
    "{brightest}"
  );
}

#[test]
fn puffs_of_smoke_are_laid_farthest_first_at_their_copy_nearest_the_camera() {
  let camera = camera_at(10_230.0, 20.0, 15.0);
  let puffs = [
    SmokePuff {
      at: [10_235.0, 25.0, 15.0],
      size: 1.0,
    },
    // Across the map's east edge: 20 m east of the camera, not 10 220 m west.
    SmokePuff {
      at: [10.0, 25.0, 15.0],
      size: 2.0,
    },
    SmokePuff {
      at: [10_229.0, 21.0, 15.0],
      size: 3.0,
    },
  ];
  let shown = PuffInstance::shown(&puffs, &camera, MAP);

  assert_eq!(
    shown.iter().map(|puff| puff.size).collect::<Vec<_>>(),
    [2.0, 1.0, 3.0]
  );
  assert!((f64::from(shown[0].place[0]) - 20.0).abs() < 1e-3);
}

#[test]
fn the_clouds_over_a_place_are_the_same_a_whole_map_further_on() {
  for seconds in [0.0, 37.5, 4000.0] {
    let here = cloud_map_place(1234.5, 6789.25, seconds, tiles());
    let lapped = cloud_map_place(1234.5 + MAP.0, 6789.25 - 2.0 * MAP.1, seconds, tiles());

    for part in 0..2 {
      let gap = (here[part] - lapped[part]).abs();

      assert!(gap < 1e-6 || (1.0 - gap) < 1e-6, "{here:?} {lapped:?}");
    }
  }
}
