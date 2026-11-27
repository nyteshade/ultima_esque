//! The avatar among the things that stand on the land: stopped by what is drawn, where
//! it is drawn, and by nothing that is not.

use std::sync::{Arc, LazyLock};

use game::{Land, LandSolids, ModelBook, Obstacles, Player, SolidOutline, Walker, land_solids};
use models::{ColliderShape, PROP_VARIANTS, PropSpecies};
use render::{ChunkCoord, ChunkThings, PlacedThing, ThingSource};
use rules::avatar::AvatarInput;
use rules::{Collision, Look};
use world::WorldSampler;

use crate::meridian::meridian;
use crate::places::{chunk_meters, forest_chunk, highest_ground, tile_meters};

/// Width over height of the display this is built on, 3456 by 2234.
const ASPECT: f64 = 3456.0 / 2234.0;

/// One frame at 120 a second.
const FRAME: f64 = 1.0 / 120.0;

/// How near its limit a distance may be and still count as kept, in meters: a micron is
/// how far clear of an outline a sliding avatar is set.
const KEPT: f64 = 2e-6;

/// The chunk these walks are in: the one the shipped forest run begins in, at a forest's
/// edge, found by find-routes.mjs's rule. Each test below counts the trunks it met, so a
/// world in which that rule finds no forest with open ground by it fails here.
fn forest() -> ChunkCoord {
  forest_chunk()
}

/// Meridian's land, with its models built once for every test here.
static LAND: LazyLock<Arc<Land>> = LazyLock::new(|| Arc::new(Land::new(meridian(), 1.0)));

/// The solids of Meridian's land.
fn solids() -> Arc<LandSolids> {
  land_solids(&meridian(), Some(&LAND)).unwrap()
}

/// Holding forward at a walk.
fn forward() -> AvatarInput {
  AvatarInput {
    intent_y: 1.0,
    ..AvatarInput::default()
  }
}

/// The species a thing is drawn from, if it is a prop.
fn species_of(thing: &PlacedThing) -> Option<PropSpecies> {
  (thing.model.0 < ModelBook::prop_count())
    .then(|| PropSpecies::ALL[usize::try_from(thing.model.0 / PROP_VARIANTS).unwrap()])
}

/// The radius of a round outline.
fn radius_of(outline: &SolidOutline) -> Option<f64> {
  match outline.collider.shape {
    ColliderShape::Round { radius } => Some(radius),
    ColliderShape::Rect { .. } => None,
  }
}

/// A trunk of the forest chunk: where it stands on the map, in meters, and its radius.
#[derive(Debug, Clone, Copy)]
struct Trunk {
  /// Meters east of the map's west edge.
  east: f64,
  /// Meters south of its north edge.
  south: f64,
  /// Its radius, in meters.
  radius: f64,
  /// How far its crown reaches from its middle, in meters.
  crown: f64,
}

/// Every tree of the forest chunk.
fn trunks(things: &ChunkThings, solids: &LandSolids) -> Vec<Trunk> {
  let trees = [
    PropSpecies::BroadleafA,
    PropSpecies::BroadleafB,
    PropSpecies::ConiferA,
    PropSpecies::ConiferB,
  ];

  solids
    .chunk(forest(), forest())
    .unwrap()
    .unwrap()
    .outlines()
    .iter()
    .filter_map(|outline| {
      let thing = &things.things[usize::try_from(outline.thing?).ok()?];
      let (_, chain) = things
        .models
        .iter()
        .find(|(id, _chain)| *id == thing.model)
        .unwrap();
      let [width, _height, depth] = chain.levels[0].bounds().unwrap().size();

      let radius = radius_of(outline)?;

      trees.contains(&species_of(thing)?).then(|| Trunk {
        east: f64::from(forest().cx) * chunk_meters() + outline.collider.x,
        south: f64::from(forest().cy) * chunk_meters() + outline.collider.z,
        radius,
        // The narrower of the model's two widths, halved: the crown reaches at least
        // that far every way.
        crown: width.min(depth) / 2.0 * f64::from(thing.scale),
      })
    })
    .collect()
}

/// Whether the avatar can walk the straight line between two places, in meters, with
/// `spare` meters to spare either side: dry open ground and no solid thing near.
fn clear_way(
  solids: &LandSolids,
  sampler: &WorldSampler<'_>,
  ground: &Collision,
  from: (f64, f64),
  to: (f64, f64),
  spare: f64,
) -> bool {
  let wide = Walker {
    radius: Walker::AVATAR.radius + spare,
    ..Walker::AVATAR
  };

  (0..=40).all(|part| {
    let share = f64::from(part) / 40.0;
    let (east, south) = (
      from.0 + (to.0 - from.0) * share,
      from.1 + (to.1 - from.1) * share,
    );
    let height = sampler.height_at(east / tile_meters(), south / tile_meters());

    height > meridian().manifest.sea_level + 0.05
      && !ground.blocked(sampler, east / tile_meters(), south / tile_meters())
      && solids
        .first_hit(east, south, height * tile_meters(), &wide)
        .unwrap()
        .is_none()
  })
}

/// A player set down at a place, in meters, with the camera behind it so that forward is
/// toward another.
fn walker_toward(solids: Option<Arc<LandSolids>>, from: (f64, f64), to: (f64, f64)) -> Player {
  let mut player = Player::new(
    meridian(),
    solids,
    from.0 / tile_meters(),
    from.1 / tile_meters(),
    ASPECT,
    0.0,
  )
  .unwrap();
  let pitch = player.rig().pitch();

  // Forward is `(-sin(yaw), -cos(yaw))`.
  player
    .rig_mut()
    .turn_to((from.0 - to.0).atan2(from.1 - to.1), pitch);
  player
    .step(0.0, &AvatarInput::default(), &Look::default())
    .unwrap();

  player
}

/// Where a player's avatar is, in meters.
fn place_of(player: &Player) -> (f64, f64) {
  (
    player.avatar().x * tile_meters(),
    player.avatar().y * tile_meters(),
  )
}

#[test]
fn walked_straight_at_a_trunk_the_avatar_goes_round_it_and_never_into_it() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let solids = solids();
  let obstacles = Obstacles::new(&world, &sampler, Some(solids.clone())).unwrap();
  let things = LAND.chunk(forest()).unwrap();
  let mut walked = 0;

  for trunk in trunks(&things, &solids) {
    let reach = trunk.radius + Walker::AVATAR.radius;
    let from = (trunk.east, trunk.south + 5.0);
    let beyond = (trunk.east, trunk.south - 5.0);
    // The ground on both sides is open, with room to go round on either hand: the way
    // from 5 m off to just short of the trunk, and the same beyond it.
    let open =
      |a: (f64, f64), b: (f64, f64)| clear_way(&solids, &sampler, obstacles.ground(), a, b, 1.5);

    if !open(from, (trunk.east, trunk.south + reach + 1.6))
      || !open(beyond, (trunk.east, trunk.south - reach - 1.6))
    {
      continue;
    }

    let mut player = walker_toward(Some(solids.clone()), from, beyond);
    let mut nearest = f64::INFINITY;

    for _ in 0..600 {
      // The checked ground ends 5 m beyond the trunk.
      if place_of(&player).1 < trunk.south - 4.5 {
        break;
      }

      player.step(FRAME, &forward(), &Look::default()).unwrap();

      let (east, south) = place_of(&player);

      nearest = nearest.min((east - trunk.east).hypot(south - trunk.south));
    }

    let (east, south) = place_of(&player);

    assert!(
      nearest >= reach - KEPT,
      "came within {nearest} m of the middle of a trunk {} m thick",
      trunk.radius * 2.0
    );
    // It came right up to the bark before it turned aside: within a stride of touching.
    assert!(
      nearest < reach + 0.1,
      "held off at {nearest} m, reach {reach} m"
    );
    assert!(
      south < trunk.south - reach,
      "stuck at {east}, {south} before a trunk at {}, {}",
      trunk.east,
      trunk.south
    );

    // On bare ground, where no trunk is drawn, the same walk goes straight through
    // where it would have stood.
    let mut unhindered = walker_toward(None, from, beyond);

    for _ in 0..600 {
      if place_of(&unhindered).1 < trunk.south - 4.5 {
        break;
      }

      unhindered
        .step(FRAME, &forward(), &Look::default())
        .unwrap();
    }

    assert!((place_of(&unhindered).0 - trunk.east).abs() < 1e-6);
    assert!(place_of(&unhindered).1 < trunk.south - reach);

    walked += 1;

    if walked == 12 {
      break;
    }
  }

  assert_eq!(walked, 12, "trunks with open ground round them");
}

#[test]
fn the_avatar_passes_straight_between_two_trees_whose_crowns_overlap() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let solids = solids();
  let obstacles = Obstacles::new(&world, &sampler, Some(solids.clone())).unwrap();
  let things = LAND.chunk(forest()).unwrap();
  let trunks = trunks(&things, &solids);
  let mut passed = 0;

  'pairs: for (index, one) in trunks.iter().enumerate() {
    for other in &trunks[index + 1..] {
      let apart = (one.east - other.east).hypot(one.south - other.south);
      let gap = apart - one.radius - other.radius;

      // The crowns overlap overhead; between the trunks there is room for the avatar
      // (0.6 m through) and no more than a stride to spare.
      if apart >= one.crown + other.crown || !(0.8..2.0).contains(&gap) {
        continue;
      }

      // Through the middle of the gap, square to the line between the trunks.
      let (across_east, across_south) = (
        (other.east - one.east) / apart,
        (other.south - one.south) / apart,
      );
      let along = one.radius + gap / 2.0;
      let middle = (
        one.east + across_east * along,
        one.south + across_south * along,
      );
      let from = (middle.0 - across_south * 4.0, middle.1 + across_east * 4.0);
      let to = (middle.0 + across_south * 4.0, middle.1 - across_east * 4.0);

      if !clear_way(&solids, &sampler, obstacles.ground(), from, to, 0.0) {
        continue;
      }

      let mut player = walker_toward(Some(solids.clone()), from, to);
      let mut strayed: f64 = 0.0;

      for _ in 0..600 {
        let (east, south) = place_of(&player);

        // The checked way ends 4 m beyond the gap.
        if (east - from.0) * across_south - (south - from.1) * across_east > 7.5 {
          break;
        }

        player.step(FRAME, &forward(), &Look::default()).unwrap();

        let (east, south) = place_of(&player);

        // How far off the straight line it is: the part of its place along the line
        // between the trunks.
        strayed =
          strayed.max(((east - middle.0) * across_east + (south - middle.1) * across_south).abs());
      }

      let (east, south) = place_of(&player);
      let gone = (east - from.0) * across_south - (south - from.1) * across_east;

      assert!(
        strayed < 1e-6,
        "turned aside by {strayed} m between two trunks {gap} m apart"
      );
      assert!(gone > 4.0 + 1.0, "went only {gone} m: not through the gap");
      passed += 1;

      if passed == 5 {
        break 'pairs;
      }
    }
  }

  assert_eq!(
    passed, 5,
    "pairs of trees with overlapping crowns walked between"
  );
}

#[test]
fn only_what_is_drawn_stops_the_avatar() {
  let world = meridian();
  let sampler = WorldSampler::new(&world).unwrap();
  let by_name = Collision::new(&world, &sampler).unwrap();
  let bare = Obstacles::new(&world, &sampler, None).unwrap();
  let landed = Obstacles::new(&world, &sampler, Some(solids())).unwrap();
  let things = LAND.chunk(forest()).unwrap();
  let trunk = trunks(&things, &solids())[0];
  let (x, y) = (trunk.east / tile_meters(), trunk.south / tile_meters());

  // In the middle of a trunk: shut where the land is drawn, open on bare ground, where
  // the browser's table of girths by model name would still have stopped the avatar.
  assert!(landed.blocked(&sampler, x, y).unwrap());
  assert!(!bare.blocked(&sampler, x, y).unwrap());
  assert!(by_name.blocked(&sampler, x, y));

  // The ground's own rules are the same on both: the sea is open to wade into, and a
  // mountain's blocked ground is shut. Along the whole row of tiles through the world's
  // highest ground.
  let mut shut = 0;
  let row = highest_ground().1.floor() + 0.5;

  for tile in 0..world.manifest.width_tiles {
    let (x, y) = (f64::from(tile) + 0.5, row);

    if sampler.blocked_at(x, y) >= 0.5 {
      assert!(bare.blocked(&sampler, x, y).unwrap() && landed.blocked(&sampler, x, y).unwrap());
      shut += 1;
    }
  }

  assert!(shut > 5, "{shut} shut tiles on the row");
}
