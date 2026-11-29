//! Everyone inside an inn at eight in the evening stands on the floor of the storey they
//! are in: the tap room's guests and its keeper below, the residents in their chambers
//! above, and the garret's sleepers over all. Nobody's feet are a storey out, and no
//! corner of anyone's model reaches down through the floor under them.

use models::{LifeKind, Vec3, rest_offsets};
use render::LivingPose;

use super::meridian::meridian;
use super::tap_room_setup::{EVENING, as_the_screenshot_draws, the_inn};

/// How near a person's feet must be to the floor of the storey they are in, in metres.
const ON_THE_FLOOR: f64 = 0.05;

/// How far below that floor any corner of their model may reach, in metres: the cloth of a
/// boot's sole, and no more.
const BELOW_THE_FLOOR: f64 = 0.02;

/// A matrix's columns, as plain numbers: where it puts a point.
fn placed_by(matrix: &[f32; 16], at: [f64; 3]) -> [f64; 3] {
  let [x, y, z] = at;

  [
    f64::from(matrix[0]) * x
      + f64::from(matrix[4]) * y
      + f64::from(matrix[8]) * z
      + f64::from(matrix[12]),
    f64::from(matrix[1]) * x
      + f64::from(matrix[5]) * y
      + f64::from(matrix[9]) * z
      + f64::from(matrix[13]),
    f64::from(matrix[2]) * x
      + f64::from(matrix[6]) * y
      + f64::from(matrix[10]) * z
      + f64::from(matrix[14]),
  ]
}

/// The lowest corner of a person's model as the frame draws it, in metres above sea level:
/// every corner of every piece they wear, blended between the two bones it follows as the
/// shader blends them, and stretched by their own size.
fn lowest_corner(thing: &render::Living) -> f64 {
  let model = LifeKind::Person.model(1.0, 0);
  let rest = rest_offsets(&model.bones);
  let matrices: Vec<[f32; 16]> = render::rest_matrices(&model.bones, &thing.pose)
    .iter()
    .map(|matrix| matrix.to_cols_array())
    .collect();
  let mut lowest = f64::MAX;

  for vertex in &model.rungs[0].mesh.vertices {
    // A piece the person does not wear is not drawn, so it cannot show through a floor.
    if vertex.piece != 0 && thing.pieces & (1 << (vertex.piece - 1)) == 0 {
      continue;
    }

    let bone = usize::from(vertex.bone);
    let other = usize::from(vertex.bone_b);
    let offset = rest.get(bone).copied().unwrap_or_default();
    let [x, y, z] = vertex.position;
    let at_rest = [
      f64::from(x) + f64::from(render::narrow(offset.x)),
      f64::from(y) + f64::from(render::narrow(offset.y)),
      f64::from(z) + f64::from(render::narrow(offset.z)),
    ];
    let share = f64::from(f32::from(vertex.weight_b) / 255.0);
    let a = placed_by(&matrices[bone], at_rest);
    let b = placed_by(&matrices[other], at_rest);
    let height = (a[1] * (1.0 - share) + b[1] * share) * thing.size[1] + thing.at[1];

    lowest = lowest.min(height);
  }

  lowest
}

#[test]
fn everyone_inside_the_inn_stands_on_the_floor_of_their_own_storey() {
  let (land, at, _guests) = as_the_screenshot_draws(EVENING);
  let stood = the_inn(&land, at);
  let game::Subject::Building { plan, .. } = &stood.subject else {
    unreachable!("an inn is a building");
  };
  let world = meridian();
  let sampler = world::WorldSampler::new(&world).expect("the world's grids");
  let tile = world.manifest.tile_size_meters;
  let solids = game::land_solids(&world, Some(&land));
  let mut options = super::tap_room_setup::options(EVENING);
  options.at = Some(at);
  let camera = render::Camera::new(at.0 * tile, 3.0, at.1 * tile, 0.0, 0.0);
  let view = game::BenchFrame {
    camera,
    figure: None,
    follows: None,
    water: game::FrameWater::unmarked(0.0, 0.0),
    gate: game::GateFrame::default(),
  };
  let clock = rules::day_clock::DayClock::at_hour(EVENING);
  let aspect = 3456.0 / 2234.0;
  let mut weather = game::WeatherRun::new(
    &options.weather,
    &game::Standpoint::of(&world, &view, aspect).expect("a standpoint"),
  );
  let mut smoke = game::ChimneySmoke::new(Some(std::sync::Arc::clone(&land)));
  let mut hearths = game::HearthSmoke::new(Some(std::sync::Arc::clone(&land)));
  game::weather_ahead(&world, &clock, &view, aspect, 0.0, &mut weather).expect("the weather ahead");
  let (air, _) = game::weather_frame(
    &world,
    &clock,
    &view,
    aspect,
    0.0,
    &mut weather,
    (&mut smoke, &mut hearths),
  )
  .expect("the weather");
  let mut life = game::LifeRun::new(&world, &sampler, Some(std::sync::Arc::clone(&land)), solids);
  let moment =
    game::LifeMoment::of(&world, 0.1, &clock, &view, &weather.now(), &air).expect("the moment");

  for _ in 0..200 {
    life.step(&moment).expect("a step of life");
  }

  let floors: Vec<f64> = (0..plan.storeys.len())
    .map(|storey| stood.y + plan.floor_level(storey))
    .collect();
  let (half_width, half_depth) = plan.footprint.half_extent();
  let mut inside = 0;

  for (index, thing) in life.living().iter().enumerate() {
    let local = (Vec3::new(thing.at[0], 0.0, thing.at[2]) - Vec3::new(stood.x, 0.0, stood.z))
      .turned_y(-stood.turn);

    if local.x.abs() > half_width || local.z.abs() > half_depth {
      continue;
    }

    if !matches!(thing.pose, LivingPose::Figure(_)) {
      continue;
    }

    inside += 1;
    let lowest = lowest_corner(thing);
    // The storey they are in: the highest whose floor is at or below the lowest corner of
    // their model. A sleeper lies on a bed above the floor, so their own origin is not
    // their feet and only the corner is measured.
    let storey = floors
      .iter()
      .rposition(|&floor| floor <= lowest + ON_THE_FLOOR)
      .unwrap_or(0);
    let floor = floors[storey];
    // A person lying in bed is drawn flat, a quarter turn back: their origin is the middle
    // of their body, not their soles.
    let lying = thing.turn[1].abs() > std::f64::consts::FRAC_PI_4;
    // A sitter's thighs are on a seat and their shins hang, so their origin is the seat's
    // height less the drop into it, not their soles either.
    let seated = matches!(&thing.pose, LivingPose::Figure(pose) if pose.body_lift < -0.4);

    println!(
      "person {index} at {:.2},{:.2}: feet {:.3} m, storey {storey}'s floor {floor:.3} m, \
       lowest corner {lowest:.3} m{}",
      local.x,
      local.z,
      thing.at[1],
      if lying { " (lying)" } else { "" }
    );

    if !lying && !seated {
      assert!(
        (thing.at[1] - floor).abs() <= ON_THE_FLOOR,
        "person {index} at {:.2},{:.2} has its feet at {:.3} m, not on storey {storey}'s \
         floor at {floor:.3} m",
        local.x,
        local.z,
        thing.at[1]
      );
    }

    // A person at rest stands on the floor: no corner of their model reaches through it.
    // A sitter's shins hang from a seat and a sleeper lies on a bed, so neither is at rest
    // on the floor, and only their own origin is measured above.
    if !lying && !seated {
      assert!(
        lowest >= floor - BELOW_THE_FLOOR,
        "person {index} at {:.2},{:.2} reaches down to {lowest:.3} m, {:.3} m below \
         storey {storey}'s floor at {floor:.3} m",
        local.x,
        local.z,
        floor - lowest
      );
    }
  }

  assert!(
    inside >= 10,
    "only {inside} people were found inside the inn at {EVENING}:00"
  );
}
