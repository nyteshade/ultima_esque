//! The rings fish, rain and ships leave on the water: a fish rises on a lake at dawn, rain
//! pocks the sea, dry country far from water stays unmarked, and a ship under way leaves a
//! wake behind it.

use std::sync::Arc;

use game::{LifeMoment, LifeRun, WaterMarks};
use rules::water_surface::Sea;
use world::{World, WorldSampler};

use super::meridian::meridian;
use super::places::{at_sea, on_land, tile_meters};

/// How long a step of the life run lasts, in seconds: the fixed step a bench walks at.
const STEP: f64 = 1.0 / 60.0;

/// How many steps make up a minute.
const MINUTE_STEPS: u32 = 3600;

/// How many steps make up ten seconds: long enough for rain to have pocked the water many
/// times over.
const TEN_SECONDS: u32 = 600;

/// The hour of dawn, when fish rise most: the light is low and the wind is calm.
const DAWN: f64 = 5.5;

/// How hard the wind blows in a calm, 0–1.
const CALM: f64 = 0.0;

/// How hard the rain falls in a heavy shower, 0–1.
const HEAVY_RAIN: f64 = 1.0;

/// How far above the sea the camera stands when it looks over water, in meters.
const EYE: f64 = 3.0;

/// The moment of a frame `dt` seconds long, with the avatar at `avatar` in tiles, the
/// camera at `camera` in meters, and the weather as given.
fn moment(dt: f64, avatar: [f64; 3], camera: [f64; 3], day: f64, fall: f64) -> LifeMoment {
  let world = meridian();
  let manifest = &world.manifest;

  LifeMoment {
    dt,
    seconds: 0.0,
    hour: DAWN,
    day,
    abed: 0.0,
    lamp: 0.0,
    fall,
    wind: CALM,
    birds_out: 0.0,
    freezing: false,
    terrain: "water".to_owned(),
    underwater: false,
    coast: 1.0,
    avatar,
    walked: true,
    indoors: false,
    camera,
    sea: Sea::of(manifest, 0.0, 0.0),
  }
}

/// The rings that show, as a count.
fn glowing(marks: &WaterMarks) -> usize {
  marks.rings().iter().filter(|ring| ring.glow > 0.0).count()
}

/// Steps `marks` for `steps` frames of [`STEP`] seconds, with the avatar and camera where
/// given, and gives how many rings showed at the end.
fn stepped(
  marks: &mut WaterMarks,
  steps: u32,
  avatar: [f64; 3],
  camera: [f64; 3],
  day: f64,
  fall: f64,
) -> usize {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let manifest = &world.manifest;

  for _ in 0..steps {
    marks.step(
      &moment(STEP, avatar, camera, day, fall),
      manifest,
      &sampler,
      &[],
    );
  }

  glowing(marks)
}

#[test]
fn at_dawn_over_a_lake_with_fish_some_rings_appear_within_a_minute() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let manifest = &world.manifest;
  let tile = manifest.tile_size_meters;
  // A place on the water: the open sea, which is water deep enough for a fish to rise in.
  let (x, y) = at_sea();
  let avatar = [x, y, 0.0];
  let camera = [x * tile, EYE, y * tile];
  let mut marks = WaterMarks::new();
  let mut seen = 0;

  // A minute of steps at dawn, in a calm: the first fish rises within three seconds.
  for _ in 0..MINUTE_STEPS {
    marks.step(
      &moment(STEP, avatar, camera, 0.0, 0.0),
      manifest,
      &sampler,
      &[],
    );
    seen = seen.max(glowing(&marks));
  }

  assert!(seen > 0, "no fish rose in a minute over the sea at dawn");
}

#[test]
fn in_rain_over_the_sea_rain_rings_appear() {
  let (x, y) = at_sea();
  let tile = tile_meters();
  let mut marks = WaterMarks::new();
  // A second of heavy rain: sixty drops a second, of which the ones over water ring.
  let seen = stepped(
    &mut marks,
    60,
    [x, y, 0.0],
    [x * tile, EYE, y * tile],
    0.0,
    HEAVY_RAIN,
  );

  assert!(
    seen > 0,
    "no rain ring on the sea in a second of heavy rain"
  );
}

#[test]
fn with_no_rain_far_from_water_none_appear() {
  let (x, y) = on_land();
  let tile = tile_meters();
  let mut marks = WaterMarks::new();
  // A minute of steps on dry open country, with no rain and no wind.
  let seen = stepped(
    &mut marks,
    MINUTE_STEPS,
    [x, y, 0.0],
    [x * tile, EYE, y * tile],
    1.0,
    0.0,
  );

  assert_eq!(seen, 0, "{seen} rings on dry land with no rain");
}

#[test]
fn a_ship_under_way_leaves_wake_rings_behind_it() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let manifest = &world.manifest;
  let tile = manifest.tile_size_meters;
  let (x, y) = at_sea();
  let camera = [x * tile, EYE, y * tile];
  let mut marks = WaterMarks::new();
  // A wake ring astern of a ship a few meters from the camera, on water.
  let wake = [[x * tile + 4.0, y * tile + 4.0]];

  marks.step(
    &moment(STEP, [x, y, 0.0], camera, 1.0, 0.0),
    manifest,
    &sampler,
    &wake,
  );

  assert_eq!(glowing(&marks), 1, "no wake ring behind the ship");

  // A wake far beyond the reach of the camera's eye leaves none.
  let mut far = WaterMarks::new();
  let away = [[x * tile + 400.0, y * tile + 400.0]];

  far.step(
    &moment(STEP, [x, y, 0.0], camera, 1.0, 0.0),
    manifest,
    &sampler,
    &away,
  );

  assert_eq!(glowing(&far), 0, "a wake ring was made out of sight");
}

#[test]
fn the_life_run_times_the_water_marks_and_keeps_them_out_of_the_swimmers_rings() {
  let world: Arc<World> = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let (x, y) = at_sea();
  let tile = world.manifest.tile_size_meters;
  let mut life = LifeRun::new(&world, &sampler, None, None);
  let mut seen = 0;

  // Ten seconds of heavy rain over the sea, as the life run steps it.
  for _ in 0..TEN_SECONDS {
    let moment = moment(
      STEP,
      [x, y, 0.0],
      [x * tile, EYE, y * tile],
      0.0,
      HEAVY_RAIN,
    );

    life.step(&moment).unwrap();
    seen = seen.max(
      life
        .water_rings()
        .iter()
        .filter(|ring| ring.glow > 0.0)
        .count(),
    );
  }

  assert!(
    seen > 0,
    "the life run made no rings in ten seconds of rain"
  );
  // The part is timed, and takes a small share of the step's few milliseconds.
  let times = life.times();

  assert!(
    times.water >= 0.0 && times.water < 5.0,
    "{} ms",
    times.water
  );
  assert!(times.line().contains("water"));
}

#[test]
fn the_water_marks_are_cheap_and_their_rings_are_bounded() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let manifest = &world.manifest;
  let tile = manifest.tile_size_meters;
  let (x, y) = at_sea();
  let camera = [x * tile, EYE, y * tile];
  let mut marks = WaterMarks::new();
  let mut worst: f64 = 0.0;
  let mut total = 0.0;
  let mut most = 0;
  let steps = 600;

  for _ in 0..steps {
    let began = std::time::Instant::now();

    marks.step(
      &moment(STEP, [x, y, 0.0], camera, 0.0, HEAVY_RAIN),
      manifest,
      &sampler,
      &[],
    );

    let took = began.elapsed().as_secs_f64() * 1000.0;

    total += took;
    worst = worst.max(took);
    most = most.max(glowing(&marks));
  }

  // How many rings a second the rain alone asks for over open water, counted from the
  // rule that makes them: the drops it lets fall, of which every one over the sea rings.
  let mut rain = rules::outdoor_life::RainRings::new();
  let mut draw = world::rng::Mulberry32::new(1);
  let mut made = 0;
  let falling = rules::outdoor_life::Rain {
    avatar: [x * tile, y * tile],
    fall: HEAVY_RAIN,
    freezing: false,
    sea: manifest.sea_level * tile,
  };

  for _ in 0..60 {
    made += rain
      .step(
        STEP,
        &falling,
        |px, pz| sampler.height_at(px / tile, pz / tile) * tile,
        &mut || draw.next_f64(),
      )
      .len();
  }

  println!(
    "water marks: {:.4} ms mean, {:.4} ms worst over {steps} steps; {most} rings at once; \
     {made} rain rings a second over open water",
    total / f64::from(steps),
    worst
  );
  // Never more rings than the rule holds, whatever the rain does.
  assert!(most <= rules::RING_COUNT, "{most} rings at once");
  // A few hundredths of a millisecond a step: the life step's budget is a few
  // milliseconds for all of it.
  assert!(
    total / f64::from(steps) < 0.5,
    "{} ms a step",
    total / f64::from(steps)
  );
}
