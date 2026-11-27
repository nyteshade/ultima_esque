//! The level of detail a thing on the land is drawn with, and how it changes.

use render::{
  Camera, Frustum, GONE_BELOW_PIXELS, LEVEL_FADE_SECONDS, LevelFade, PlacedThing, ThingLevels,
  ViewScale,
};

/// The picture the models' levels were worked out for: 2234 pixels high through 60 degrees.
fn modelled_view() -> ViewScale {
  ViewScale::new(2234.0, 60.0_f64.to_radians())
}

#[test]
fn in_the_picture_the_models_were_built_for_each_level_takes_over_at_its_own_distance() {
  let levels = ThingLevels::new(ThingLevels::STOCK_DETAIL);
  let view = modelled_view();

  // `models::LodChain::rung_from_metres`: 15, 30, 60, 120, 240 and 480 m.
  for (distance, level) in [
    (1.0, 0),
    (14.0, 0),
    (16.0, 1),
    (29.0, 1),
    (31.0, 2),
    (59.0, 2),
    (61.0, 3),
    (119.0, 3),
    (121.0, 4),
    (239.0, 4),
    (241.0, 5),
    (479.0, 5),
    (481.0, 6),
    (5000.0, 6),
  ] {
    assert_eq!(
      levels.level(1.0, distance, &view, None),
      level,
      "{distance} m"
    );
  }
}

#[test]
fn a_larger_copy_a_taller_picture_or_more_detail_keeps_each_level_further_off() {
  let stock = ThingLevels::new(1.0);
  let view = modelled_view();

  // Twice the size, twice the distance (the first change is at 15 m).
  assert_eq!(stock.level(2.0, 29.0, &view, None), 0);
  assert_eq!(stock.level(2.0, 31.0, &view, None), 1);
  // Twice the pixels, twice the distance.
  let tall = ViewScale::new(4468.0, 60.0_f64.to_radians());

  assert_eq!(stock.level(1.0, 29.0, &tall, None), 0);
  assert_eq!(stock.level(1.0, 31.0, &tall, None), 1);
  // Twice the detail, twice the distance; half, half.
  assert_eq!(ThingLevels::new(2.0).level(1.0, 29.0, &view, None), 0);
  assert_eq!(ThingLevels::new(0.5).level(1.0, 8.0, &view, None), 1);
  // A detail that is no number above zero is the stock one.
  for nonsense in [0.0, -1.0, f64::NAN, f64::INFINITY] {
    assert_eq!(ThingLevels::new(nonsense), stock, "{nonsense}");
  }
}

#[test]
fn a_thing_near_a_change_keeps_the_level_it_has() {
  let levels = ThingLevels::new(1.0);
  let view = modelled_view();

  // Just past 15 m a thing drawn at the finest level stays there until a quarter further
  // (`DetailChooser::COARSER_ONLY_UNDER`), and comes back at 15 m itself.
  assert_eq!(levels.level(1.0, 16.0, &view, Some(0)), 0);
  assert_eq!(levels.level(1.0, 19.0, &view, Some(0)), 1);
  assert_eq!(levels.level(1.0, 16.0, &view, Some(1)), 1);
  assert_eq!(levels.level(1.0, 14.0, &view, Some(1)), 0);
}

#[test]
fn a_thing_is_gone_where_it_is_two_pixels_wide() {
  let view = modelled_view();
  let beyond = ThingLevels::gone_beyond(1.0, &view);

  assert!((view.pixels(1.0, beyond) - GONE_BELOW_PIXELS).abs() < 1e-9);
  // An eight-meter tree is still there at the two kilometers the view reaches; a tuft a
  // third of a meter wide is gone within a few hundred.
  assert!(ThingLevels::gone_beyond(8.0, &view) > 2240.0);
  assert!(ThingLevels::gone_beyond(0.35, &view) < 400.0);
}

#[test]
fn a_thing_first_seen_is_at_its_level_at_once_and_one_in_sight_dissolves_to_the_next() {
  let mut fade = LevelFade::default();
  let frame_seconds = 1.0 / 60.0;

  // Never drawn: nothing holds its level, and it is at the level asked whole.
  assert_eq!(fade.previous(1), None);

  let first = fade.step(2, 1, frame_seconds);

  assert_eq!((first.level, first.shown, first.leaving), (2, 1.0, None));
  assert_eq!(fade.previous(2), Some(2));

  // In sight and asked for another level: both show, sharing its pixels, until the new
  // one is whole after a third of a second.
  let mut frame = 2;
  let mut draw = fade.step(1, frame, frame_seconds);

  assert_eq!((draw.level, draw.leaving), (1, Some(2)));
  assert!(draw.shown > 0.0 && draw.shown < 0.1);

  let mut frames = 1;

  while draw.leaving.is_some() {
    frame += 1;
    frames += 1;
    draw = fade.step(1, frame, frame_seconds);
  }

  assert_eq!((draw.level, draw.shown), (1, 1.0));
  // Twenty frames at sixty a second, give or take the last step's rounding.
  let expected = LEVEL_FADE_SECONDS / frame_seconds;

  assert!(
    (f64::from(frames) - expected).abs() <= 1.0,
    "{frames} frames"
  );

  // Out of sight for a frame, it starts afresh: no dissolve from a level nobody saw.
  let back = fade.step(3, frame + 5, frame_seconds);

  assert_eq!((back.level, back.shown, back.leaving), (3, 1.0, None));
}

#[test]
fn the_view_holds_a_ball_that_reaches_into_it_and_not_one_behind_the_camera() {
  // At the origin, 10 m up, looking north and level.
  let camera = Camera::new(0.0, 10.0, 0.0, 0.0, 0.0);
  let frustum = Frustum::new(&camera, 16.0 / 9.0);

  assert!(frustum.intersects_ball([0.0, 10.0, -50.0], 1.0));
  // Behind the camera.
  assert!(!frustum.intersects_ball([0.0, 10.0, 50.0], 1.0));
  // Far off to the east of a northward view, out of it; but a ball wide enough reaches in.
  assert!(!frustum.intersects_ball([200.0, 10.0, -50.0], 1.0));
  assert!(frustum.intersects_ball([200.0, 10.0, -50.0], 190.0));
  // Every ball a box holds is in view when the box's middle is: the two tests agree.
  assert!(frustum.intersects_box([-1.0, 9.0, -51.0], [1.0, 11.0, -49.0]));
}

#[test]
fn a_turn_about_the_vertical_is_the_quaternion_three_js_makes() {
  let quarter = PlacedThing::turned_about_vertical(std::f64::consts::FRAC_PI_2);
  let half_root = std::f32::consts::FRAC_1_SQRT_2;

  assert!(quarter[0] == 0.0 && quarter[2] == 0.0);
  assert!((quarter[1] - half_root).abs() < 1e-6 && (quarter[3] - half_root).abs() < 1e-6);
  assert_eq!(
    PlacedThing::turned_about_vertical(0.0),
    [0.0, 0.0, 0.0, 1.0]
  );
}

#[test]
fn a_packed_vertex_keeps_its_colour_to_a_part_in_eighty_and_its_normal_to_half_a_degree() {
  use models::{Surface, Vertex};
  use render::ThingVertex;

  let vertex = Vertex {
    position: [1.5, -2.25, 3.0],
    normal: [0.6, 0.8, 0.0],
    color: [0.05, 0.5, 1.4],
    surface: Surface::Leaf,
    wind: 0.5,
    along: [0.0, 1.0, 0.0],
  };
  let packed = ThingVertex::of(&vertex);

  assert_eq!(size_of::<ThingVertex>(), 24);
  assert_eq!(packed.position, vertex.position);
  assert_eq!(packed.surface_along[0], Surface::Leaf.id());

  for (kept, was) in packed.unpacked_color().iter().zip(vertex.color) {
    assert!((kept - was).abs() <= was / 80.0, "{kept} for {was}");
  }

  let [x, y, z, wind] = packed.normal_wind.map(|part| f32::from(part) / 127.0);

  assert!((x - 0.6).abs() < 0.005 && (y - 0.8).abs() < 0.005 && z == 0.0);
  assert!((wind - 0.5).abs() < 0.005);
  // What is brighter than the store holds is the brightest it holds, and nothing is
  // darker than black.
  let glare = ThingVertex::of(&Vertex {
    color: [100.0, -1.0, f32::NAN.max(0.0)],
    ..vertex
  });

  assert_eq!(glare.unpacked_color(), [4.0, 0.0, 0.0]);
}

#[test]
fn a_packed_vertex_keeps_the_way_its_part_runs_to_half_a_degree_and_none_as_none() {
  use models::{Surface, Vertex};
  use render::ThingVertex;

  let lying = Vertex {
    position: [0.0; 3],
    normal: [0.0, 1.0, 0.0],
    color: [0.3; 3],
    surface: Surface::Wood,
    wind: 0.0,
    // A board laid east and a little south, leaning down toward its end.
    along: [0.8, -0.36, 0.48],
  };
  let packed = ThingVertex::of(&lying);
  let along = packed.unpacked_along();

  assert_eq!(packed.surface_along[0], Surface::Wood.id());

  for (kept, was) in along.iter().zip(lying.along) {
    assert!((kept - was).abs() <= 0.5 / 127.0, "{kept} for {was}");
  }

  // Signed parts survive the unsigned bytes they travel in, both ends of the range.
  let ends = ThingVertex::of(&Vertex {
    along: [-1.0, 1.0, -0.5],
    ..lying
  });

  assert_eq!(ends.unpacked_along()[0], -1.0);
  assert_eq!(ends.unpacked_along()[1], 1.0);
  assert!((ends.unpacked_along()[2] + 0.5).abs() <= 0.5 / 127.0);
  assert_eq!(
    ThingVertex::of(&Vertex {
      along: [0.0; 3],
      ..lying
    })
    .unpacked_along(),
    [0.0; 3]
  );
}
