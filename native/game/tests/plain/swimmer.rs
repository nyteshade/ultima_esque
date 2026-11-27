//! The marks the avatar leaves in the water, and the water's clock, over Meridian.

use game::{Options, Player, pose_for_picture, start_player};
use rules::tide_height::tide_at;
use rules::water_surface::Sea;

use super::meridian::meridian;
use super::places::{at_sea, on_land, tile_meters};

/// A screenshot's command line set down in the open sea, with `more` asked after it.
fn at_sea_line(more: &str) -> String {
  let (x, y) = at_sea();

  format!("--view third --at {x},{y}{more}")
}

/// A screenshot's command line set down on level open country, with `more` asked after it.
fn ashore_line(more: &str) -> String {
  let (x, y) = on_land();

  format!("--view third --at {x},{y}{more}")
}

/// The open sea the swimmer is set down in, in meters east and south.
fn sea_meters() -> (f64, f64) {
  let (x, y) = at_sea();

  (x * tile_meters(), y * tile_meters())
}

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// How far below the sea's surface a swimmer's feet are, in meters. Same value as
/// `FLOAT_DEPTH` in avatar.js.
const FLOAT_DEPTH: f64 = 0.55;

/// The hour a command line that names none is drawn at, as `DEFAULT_HOUR` in options.rs.
const DEFAULT_HOUR: f64 = 10.0;

/// How far a length of time may be from what a few hundred additions of a frame give.
const TOLERANCE: f64 = 1e-9;

/// The player a screenshot's command line gives, after everything it asks of the avatar.
fn posed(line: &str) -> Player {
  let asked = Options::from_arguments(line.split_whitespace().map(str::to_owned)).unwrap();
  let mut player = start_player(&asked, &meridian(), None, ASPECT).unwrap();

  pose_for_picture(&mut player, &asked).unwrap();

  player
}

#[test]
fn set_down_in_the_sea_the_avatar_is_afloat_at_once_and_has_left_nothing_on_the_water() {
  let world = meridian();

  // At high water, at low water and between: wherever the sea's surface stands there, it
  // is afloat in it.
  for hour in [13.5, 7.5, 10.0] {
    let (x, y) = at_sea();
    let player = Player::new(world.clone(), None, x, y, ASPECT, tide_at(hour)).unwrap();
    let (east, south) = sea_meters();
    let surface = Sea::of(&world.manifest, 0.0, tide_at(hour)).rise_at(east, south);

    // Afloat, feet 0.55 m under the surface, without having come up from the bed.
    assert!(player.avatar().swimming && !player.avatar().submerged);
    assert!(
      (player.avatar().altitude - (surface - FLOAT_DEPTH)).abs() < 1e-9,
      "hour {hour}: feet at {}, the surface at {surface}",
      player.avatar().altitude
    );
  }

  let player = Player::new(
    world.clone(),
    None,
    at_sea().0,
    at_sea().1,
    ASPECT,
    tide_at(13.5),
  )
  .unwrap();
  let water = player.water();

  // The water the frame is drawn with has the tide the avatar floats in.
  assert_eq!(water.tide_meters.to_bits(), tide_at(13.5).to_bits());
  assert!(water.rings.iter().all(|ring| ring.glow == 0.0));
  assert!(water.bubbles.iter().all(|bubble| bubble.radius == 0.0));

  // On land it stands where the ground is, as before.
  let ashore = Player::new(
    meridian(),
    None,
    on_land().0,
    on_land().1,
    ASPECT,
    tide_at(13.5),
  )
  .unwrap();

  assert!(!ashore.avatar().swimming && ashore.avatar().altitude > 0.0);
}

#[test]
fn a_swimmer_spreads_a_ring_with_every_stroke_and_a_walker_on_dry_land_leaves_none() {
  let treading = posed(&at_sea_line("")).water();
  let swimming = posed(&at_sea_line(" --yaw 90 --walk 3")).water();
  let ashore = posed(&ashore_line(" --walk 1")).water();
  let (east, south) = sea_meters();
  let glowing =
    |water: &game::FrameWater| water.rings.iter().filter(|ring| ring.glow > 0.0).count();

  // Treading water starts a ring every two seconds; a ring lasts 2.6.
  assert!(glowing(&treading) <= 2, "{} rings", glowing(&treading));
  // Swimming starts 2.2 a second: five or six are spreading at once.
  assert!(
    (5..=6).contains(&glowing(&swimming)),
    "{} rings",
    glowing(&swimming)
  );
  assert_eq!(glowing(&ashore), 0);

  // The rings are where the swimmer was, in meters, strung out behind it eastward, the
  // older the wider.
  let mut behind: Vec<_> = swimming
    .rings
    .iter()
    .filter(|ring| ring.glow > 0.0)
    .collect();

  behind.sort_by(|a, b| a.x.total_cmp(&b.x));

  for pair in behind.windows(2) {
    assert!(pair[0].radius > pair[1].radius && pair[0].glow < pair[1].glow);
  }

  assert!(
    behind
      .iter()
      .all(|ring| ring.x > east && (ring.z - south).abs() < 2.0)
  );
  // Nobody is under the water, so there are no bubbles in it.
  assert!(swimming.bubbles.iter().all(|bubble| bubble.radius == 0.0));
}

#[test]
fn the_waters_clock_is_the_time_the_avatars_frames_add_up_to() {
  // Two seconds of standing, then a second and a half of walking, in steps of 1/120 s.
  let water = posed(&ashore_line(" --walk 1.5")).water();

  assert!((water.seconds - 3.5).abs() < TOLERANCE, "{}", water.seconds);
  // Being set down takes no time.
  assert_eq!(
    Player::new(
      meridian(),
      None,
      at_sea().0,
      at_sea().1,
      ASPECT,
      tide_at(DEFAULT_HOUR)
    )
    .unwrap()
    .water()
    .seconds
    .to_bits(),
    0.0_f64.to_bits()
  );
}

#[test]
fn a_diver_goes_under_and_breathes_out_bubbles_that_rise_and_two_dives_are_the_same() {
  let diver = posed(&at_sea_line(" --dive 0.65"));
  let (east, south) = sea_meters();
  let water = diver.water();
  let rising: Vec<_> = water
    .bubbles
    .iter()
    .filter(|bubble| bubble.radius > 0.0)
    .collect();

  assert!(diver.avatar().submerged && diver.avatar().swimming);
  let sea = Sea::of(&meridian().manifest, water.seconds, water.tide_meters);
  let surface = sea.rise_at(east, south);

  // Two thirds of a second at 2.4 m a second, from 0.55 m under the surface.
  assert!(
    diver.avatar().altitude < surface - 1.9,
    "{}",
    diver.avatar().altitude
  );
  // Breath comes in bursts of five, 0.09 s apart; the first of them have reached the top.
  assert!((3..=5).contains(&rising.len()), "{} bubbles", rising.len());

  for bubble in &rising {
    // Between the diver's head and the surface, within the diver's reach of where it is.
    assert!(
      bubble.y < sea.rise_at(bubble.x, bubble.z) && bubble.y > diver.avatar().altitude,
      "{}",
      bubble.y
    );
    assert!((bubble.x - east).abs() < 1.0 && (bubble.z - south).abs() < 1.0);
    assert!(
      bubble.radius > 0.015 && bubble.radius < 0.08,
      "{}",
      bubble.radius
    );
  }

  // Going under broke the surface: a burst of rings is spreading above.
  assert!(water.rings.iter().filter(|ring| ring.glow > 0.0).count() >= 3);
  // The bubbles are scattered by a seeded draw, so the same dive gives the same picture.
  assert_eq!(posed(&at_sea_line(" --dive 0.65")).water(), water);
  // A swimmer who has not dived has breathed out none.
  assert!(
    posed(&at_sea_line(""))
      .water()
      .bubbles
      .iter()
      .all(|bubble| bubble.radius == 0.0)
  );
}
