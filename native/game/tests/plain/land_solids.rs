//! Where the land is solid to someone walking: the outlines of what is drawn, and nothing
//! else.

use std::f64::consts::FRAC_PI_2;
use std::sync::{Arc, LazyLock};

use game::{Land, LandSolids, ModelBook, Walker};
use models::{Collider, ColliderShape, LodChain, Model, PROP_VARIANTS, PropSpecies};
use render::{ChunkCoord, ChunkThings, ModelId, PlacedThing, RenderError, ThingSource};

use crate::meridian::meridian;
use crate::places::{chunk_meters, chunks_across, map_meters};

/// How far either side of an outline's edge a walker is stood to find the edge, in
/// meters: a hundredth of a millimeter. A prop's place is kept in single precision,
/// which across a 320 m chunk is good to 0.03 mm, and the outline is worked out in double
/// from it.
pub(crate) const EDGE: f64 = 1e-5;

/// The avatar as the solids meet it.
pub(crate) const AVATAR: Walker = Walker::AVATAR;

/// Meridian's land, with its models built once for every test here.
pub(crate) static LAND: LazyLock<Arc<Land>> =
  LazyLock::new(|| Arc::new(Land::new(meridian(), 1.0)));

/// Meridian's land as a source of things.
fn land() -> Arc<dyn ThingSource> {
  Arc::<Land>::clone(&LAND)
}

/// The solids of Meridian's land.
pub(crate) fn solids() -> LandSolids {
  LandSolids::new(&meridian(), land(), None)
}

/// Which prop species and which individual a thing is drawn from, by its model's number
/// in the book; `None` for anything that is not a prop.
pub(crate) fn prop_of(thing: &PlacedThing) -> Option<(PropSpecies, u32)> {
  (thing.model.0 < ModelBook::prop_count()).then(|| {
    (
      PropSpecies::ALL[usize::try_from(thing.model.0 / PROP_VARIANTS).unwrap()],
      thing.model.0 % PROP_VARIANTS,
    )
  })
}

/// The radius of a round collider, and for a rectangle that of the circle round it.
pub(crate) fn radius_of(collider: &Collider) -> f64 {
  match collider.shape {
    ColliderShape::Round { radius } => radius,
    ColliderShape::Rect {
      half_width,
      half_depth,
    } => half_width.hypot(half_depth),
  }
}

/// A source that stands the same things in one chunk and nothing anywhere else.
struct OneChunk {
  /// The chunk.
  chunk: ChunkCoord,
  /// What stands in it.
  things: ChunkThings,
}

impl ThingSource for OneChunk {
  fn chunk(&self, chunk: ChunkCoord) -> Result<ChunkThings, RenderError> {
    Ok(if chunk == self.chunk {
      self.things.clone()
    } else {
      ChunkThings::default()
    })
  }
}

/// One thing of model 0, whose only outline is `collider`, standing in `chunk`.
fn one_thing(chunk: ChunkCoord, collider: Collider, thing: PlacedThing) -> LandSolids {
  let model = Model {
    colliders: vec![collider],
    ..Model::new()
  };
  let chain = LodChain::of_levels([model.clone(), model.clone(), model.clone(), model]);

  LandSolids::new(
    &meridian(),
    Arc::new(OneChunk {
      chunk,
      things: ChunkThings {
        things: vec![thing],
        models: vec![(ModelId(0), Arc::new(chain))],
      },
    }),
    None,
  )
}

/// A thing of model 0 at a place in its chunk, turned about the vertical and scaled.
fn thing_at(place: [f32; 3], turn: f64, scale: f32) -> PlacedThing {
  PlacedThing {
    model: ModelId(0),
    place,
    turn: PlacedThing::turned_about_vertical(turn),
    scale,
    tint: [1.0; 3],
    leaf_tint: [1.0; 3],
    phase: 0.0,
    casts_shadow: true,
  }
}

#[test]
fn an_outline_is_turned_scaled_and_set_down_as_its_thing_is() {
  // A wall two meters east of its model's middle, two meters long east to west and one
  // deep, from the model's ground up to 3 m; drawn at twice the size, a quarter turn
  // round (which carries the model's east to the north), at 100 m, 100 m, 50 m up.
  let chunk = ChunkCoord { cx: 5, cy: 7 };
  let solids = one_thing(
    chunk,
    Collider::rect(2.0, 0.0, 1.0, 0.5, 3.0),
    thing_at([100.0, 50.0, 100.0], FRAC_PI_2, 2.0),
  );
  let (west, north) = (5.0 * chunk_meters() + 100.0, 7.0 * chunk_meters() + 100.0);
  let stopped =
    |east: f64, south: f64, feet: f64| solids.first_hit(west + east, north + south, feet, &AVATAR);

  // Its middle is now 4 m north; it runs 4 m north to south and 2 m east to west.
  assert!(stopped(0.0, -4.0, 50.0).unwrap().is_some());
  assert!(
    stopped(0.0, -4.0 - 2.0 - AVATAR.radius + EDGE, 50.0)
      .unwrap()
      .is_some()
  );
  assert!(
    stopped(0.0, -4.0 - 2.0 - AVATAR.radius - EDGE, 50.0)
      .unwrap()
      .is_none()
  );
  assert!(
    stopped(1.0 + AVATAR.radius - EDGE, -4.0, 50.0)
      .unwrap()
      .is_some()
  );
  assert!(
    stopped(1.0 + AVATAR.radius + EDGE, -4.0, 50.0)
      .unwrap()
      .is_none()
  );
  // Where it would be unturned, or unscaled, there is nothing.
  assert!(stopped(4.0, 0.0, 50.0).unwrap().is_none());
  assert!(stopped(2.0, 0.0, 50.0).unwrap().is_none());

  // The way out of it is the shortest: east from just inside its east face.
  let hit = stopped(1.0, -4.0, 50.0).unwrap().unwrap();

  assert!((hit.way_out[0] - AVATAR.radius).abs() < EDGE && hit.way_out[1].abs() < EDGE);
  assert_eq!(hit.thing, Some(0));
}

#[test]
fn what_is_lower_than_a_knee_is_stepped_over_and_what_is_above_the_head_walked_under() {
  let chunk = ChunkCoord { cx: 2, cy: 2 };
  // A beam from 2 m to 2.4 m above its model's ground, standing on ground 10 m up.
  let beam = Collider {
    base: 2.0,
    height: 0.4,
    ..Collider::rect(0.0, 0.0, 3.0, 0.2, 0.0)
  };
  let solids = one_thing(chunk, beam, thing_at([50.0, 10.0, 50.0], 0.0, 1.0));
  let under = |feet: f64| {
    solids
      .first_hit(
        2.0 * chunk_meters() + 50.0,
        2.0 * chunk_meters() + 50.0,
        feet,
        &AVATAR,
      )
      .unwrap()
      .is_some()
  };

  // The avatar is 1.75 m tall: under a beam at 2 m it walks; on a bank 0.3 m higher its
  // head meets it; from a floor above the beam's top less a knee (0.5 m) it steps over.
  assert!(!under(10.0));
  assert!(!under(10.0 + 2.0 - 1.75 - EDGE));
  assert!(under(10.0 + 2.0 - 1.75 + EDGE));
  assert!(under(11.0));
  assert!(under(10.0 + 2.4 - 0.5 - EDGE));
  assert!(!under(10.0 + 2.4 - 0.5 + EDGE));
}

#[test]
fn a_thing_at_the_maps_seam_stops_a_walker_on_either_side_of_it_and_on_any_copy_of_the_map() {
  // A boulder 1 m through, its middle 0.2 m inside the map's west edge and its north.
  let solids = one_thing(
    ChunkCoord { cx: 0, cy: 0 },
    Collider::round(0.0, 0.0, 0.5, 1.5),
    thing_at([0.2, 0.0, 0.2], 0.0, 1.0),
  );
  let reach = 0.5 + AVATAR.radius;
  let map = map_meters();
  let stopped = |east: f64, south: f64| solids.first_hit(east, south, 0.0, &AVATAR).unwrap();

  // From the far side of the seam: the last chunk east, the last south, and the corner.
  for (east, south) in [
    (0.2 - reach + EDGE, 0.2),
    (0.2, 0.2 - reach + EDGE),
    (0.2 - 0.5, 0.2 - 0.5),
  ] {
    assert!(east < 0.0 || south < 0.0);

    // The place itself, and the same place on the copies of the map around.
    for (copies_east, copies_south) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (-2.0, 3.0)] {
      assert!(
        stopped(east + copies_east * map, south + copies_south * map).is_some(),
        "not stopped at {east}, {south} on copy {copies_east}, {copies_south}"
      );
    }
  }

  assert!(stopped(0.2 - reach - EDGE, 0.2).is_none());
  assert!(stopped(map + 0.2 - reach - EDGE, 0.2).is_none());
  assert!(stopped(0.2, map + 0.2 + reach + EDGE).is_none());

  // The real map: a thing of its first column of chunks, the first from the north that
  // has one with an outline, stops a walker a whole map east and a whole map west of
  // where it is drawn.
  let real = self::solids();
  let (chunk, outline) = (0..chunks_across().1)
    .map(|cy| ChunkCoord { cx: 0, cy })
    .find_map(|chunk| {
      // Built where it is asked for: these solids are made to wait.
      let outlines = real.chunk(chunk, chunk).unwrap().unwrap();

      outlines
        .outlines()
        .iter()
        .find(|outline| outline.thing.is_some())
        .copied()
        .map(|outline| (chunk, outline))
    })
    .expect("the first column of chunks has a solid thing");
  let things = LAND.chunk(chunk).unwrap();
  let feet = f64::from(things.things[usize::try_from(outline.thing.unwrap()).unwrap()].place[1]);
  let (east, south) = (
    outline.collider.x,
    f64::from(chunk.cy) * chunk_meters() + outline.collider.z,
  );

  for copy in [-1.0, 0.0, 1.0] {
    assert!(
      real
        .first_hit(east + copy * map, south, feet, &AVATAR)
        .unwrap()
        .is_some()
    );
  }
}

#[test]
fn outlines_are_worked_out_near_the_walker_and_let_go_behind_it() {
  let solids = solids();

  assert_eq!(solids.chunks_held(), 0);
  solids.first_hit(1755.0, 1790.0, 0.0, &AVATAR).unwrap();
  // The walker's own chunk and the eight round it.
  assert_eq!(solids.chunks_held(), 9);

  // Walking east across four chunks: never more than the five-by-five round the walker.
  for meters in 0..128 {
    solids
      .first_hit(1755.0 + f64::from(meters) * 10.0, 1790.0, 0.0, &AVATAR)
      .unwrap();
    assert!(solids.chunks_held() <= 25);
  }

  // And across the seam, by way of the map's far edge.
  solids.first_hit(-5.0, 1790.0, 0.0, &AVATAR).unwrap();
  solids.first_hit(5.0, 1790.0, 0.0, &AVATAR).unwrap();
  assert!(solids.chunks_held() <= 25);
}
