//! The setup the inn's guests are tested through: the screenshot's own calls to build the
//! land, the life run and the steps it takes, minus the GPU picture, and the seats of the
//! tap room the guests sit on.

use std::sync::Arc;

use game::{
  BenchFrame, FrameWater, Land, LifeMoment, LifeRun, Options, Standpoint, WeatherRun,
  inside_building, land_solids, shared_land, weather_ahead, weather_frame,
};
use models::{BuildingKind, Piece, RoomUse, Vec3};
use render::LivingPose;
use rules::day_clock::DayClock;
use rules::tide_height::tide_at;
use world::WorldSampler;

use super::meridian::meridian;

/// The hour of the evening the tap room is full, 0–24.
pub(super) const EVENING: f64 = 20.0;

/// The hour of the morning the tap room is nearly empty, 0–24.
pub(super) const MORNING: f64 = 10.0;

/// How long a step of the life run lasts, in seconds. Same value as `LIFE_STEP_SECONDS`
/// in `screenshot.rs`.
pub(super) const STEP: f64 = 0.1;

/// How many steps the screenshot takes before its picture. Same value as
/// `LIFE_AHEAD_STEPS` in `screenshot.rs`.
pub(super) const STEPS: u32 = 200;

/// How near a guest must sit to a seat's middle, in metres.
pub(super) const ON_THE_SEAT: f64 = 0.1;

/// How far a guest may face from their table, in radians: 30 degrees.
pub(super) const FACING: f64 = std::f64::consts::FRAC_PI_6;

/// Half the floor a person takes up, in metres: the browser's person's girth.
pub(super) const GIRTH: f64 = 0.25;

/// Where the reviewer's picture stands, in tiles east and south: the town with the inn.
pub(super) const AT: (f64, f64) = (537.5, 266.5);

/// The options the reviewer's picture is taken with: the avatar inside the inn at 20:00.
pub(super) fn options(hour: f64) -> Options {
  let mut options = Options::from_arguments(std::iter::empty()).expect("the default options");

  options.at = Some(AT);
  options.hour = hour;
  options.sound.inside = Some(BuildingKind::Inn);

  options
}

/// A person as the life run holds them: where they are, and which way they face.
pub(super) type Person = ([f64; 3], f64);

/// A seat of the tap room: its middle on the map, and the way a sitter on it faces.
pub(super) type Seat = ([f64; 3], f64);

/// What the screenshot's own setup leaves to draw at `hour`: the land, the inn the avatar
/// stands in, and the living things the life run holds after its steps.
pub(super) fn as_the_screenshot_draws(hour: f64) -> (Arc<Land>, (f64, f64), Vec<Person>) {
  let world = meridian();
  let mut options = options(hour);
  let land = shared_land(&world, &options).expect("the land");
  let solids = land_solids(&world, Some(&land));
  let tile = world.manifest.tile_size_meters;
  // `--inside inn`: the avatar stands in the largest ground-floor room of the nearest inn.
  let (x, y) = inside_building(&land, BuildingKind::Inn, AT.0, AT.1)
    .expect("the land's inns")
    .expect("an inn near the picture");

  options.at = Some((x, y));

  let camera = render::Camera::new(x * tile, 3.0, y * tile, 0.0, 0.0);
  let view = BenchFrame {
    camera,
    figure: None,
    follows: None,
    water: FrameWater::unmarked(0.0, tide_at(hour)),
    gate: game::GateFrame::default(),
  };
  let clock = DayClock::at_hour(hour);
  let aspect = 3456.0 / 2234.0;
  let mut weather = WeatherRun::new(
    &options.weather,
    &Standpoint::of(&world, &view, aspect).expect("a standpoint"),
  );
  let mut smoke = game::ChimneySmoke::new(Some(Arc::clone(&land)));
  let mut hearths = game::HearthSmoke::new(Some(Arc::clone(&land)));

  weather_ahead(&world, &clock, &view, aspect, 0.0, &mut weather).expect("the weather ahead");

  let (air, _) = weather_frame(
    &world,
    &clock,
    &view,
    aspect,
    0.0,
    &mut weather,
    (&mut smoke, &mut hearths),
  )
  .expect("the weather");
  let sampler = WorldSampler::new(&world).expect("the world's grids");
  let mut life = LifeRun::new(&world, &sampler, Some(Arc::clone(&land)), solids);
  let moment =
    LifeMoment::of(&world, STEP, &clock, &view, &weather.now(), &air).expect("the moment");

  for _ in 0..STEPS {
    life.step(&moment).expect("a step of life");
  }

  let guests = life
    .living()
    .iter()
    .filter(|thing| matches!(thing.pose, LivingPose::Figure(_)))
    .map(|thing| (thing.at, thing.turn[0]))
    .collect();

  (land, (x, y), guests)
}

/// The landmark the inn belongs to, as its place in the manifest's list.
pub(super) fn the_landmark(land: &Arc<Land>, stood: &game::Standing) -> usize {
  (0..meridian().manifest.landmarks.len())
    .find(|index| {
      land.site_built(*index).is_some_and(|site| {
        site
          .standings
          .iter()
          .any(|other| (other.x - stood.x).abs() < 1e-9 && (other.z - stood.z).abs() < 1e-9)
      })
    })
    .expect("the inn's landmark")
}

/// The inn the avatar stands in, as it stands on the map.
pub(super) fn the_inn(land: &Arc<Land>, at: (f64, f64)) -> game::Standing {
  let tile = meridian().manifest.tile_size_meters;
  let (east, south) = (at.0 * tile, at.1 * tile);

  land
    .sites_near(east, south, 60.0)
    .expect("the land's sites")
    .into_iter()
    .flat_map(|near| near.site.standings.clone())
    .filter(|stood| {
      matches!(&stood.subject, game::Subject::Building { plan, .. } if plan.kind == BuildingKind::Inn)
    })
    .min_by(|a, b| {
      (a.x - east)
        .hypot(a.z - south)
        .total_cmp(&(b.x - east).hypot(b.z - south))
    })
    .expect("the inn the avatar stands in")
}

/// The seats of the inn's tap room, as their middles on the map and the way a sitter
/// faces, and the middles of its tables.
pub(super) fn seats_and_tables(stood: &game::Standing) -> (Vec<Seat>, Vec<[f64; 3]>) {
  let game::Subject::Building { plan, .. } = &stood.subject else {
    unreachable!("an inn is a building");
  };
  let room = plan
    .rooms
    .iter()
    .find(|room| room.storey == 0 && room.purpose == RoomUse::TapRoom)
    .expect("the inn has a tap room");
  let inside =
    |x: f64, z: f64| (room.west..=room.east).contains(&x) && (room.north..=room.south).contains(&z);
  let floor = plan.floor_level(0);
  let on_map = |x: f64, z: f64| {
    let turned = Vec3::new(x, 0.0, z).turned_y(stood.turn);

    [stood.x + turned.x, floor, stood.z + turned.z]
  };
  let tables: Vec<[f64; 3]> = plan
    .furniture
    .iter()
    .filter(|placed| {
      placed.storey == 0
        && matches!(
          placed.piece,
          Piece::Table { .. }
            | Piece::LongTable { .. }
            | Piece::HighTable { .. }
            | Piece::BarCounter { .. }
        )
        && inside(placed.x, placed.z)
    })
    .map(|placed| on_map(placed.x, placed.z))
    .collect();
  let seats = plan
    .furniture
    .iter()
    .filter(|placed| {
      placed.storey == 0
        && matches!(
          placed.piece,
          Piece::Bench { .. } | Piece::Stool | Piece::Settle { .. } | Piece::Chair
        )
        && inside(placed.x, placed.z)
    })
    .filter_map(|placed| {
      let at = on_map(placed.x, placed.z);
      let nearest = tables
        .iter()
        .map(|table| ((table[0] - at[0]).hypot(table[2] - at[2]), table))
        .filter(|&(away, _)| away <= 1.6)
        .min_by(|a, b| a.0.total_cmp(&b.0))?;
      let turn = (nearest.1[0] - at[0]).atan2(nearest.1[2] - at[2]);

      Some((at, turn))
    })
    .collect();

  (seats, tables)
}
