//! A landmark's facing, the ground it covers and its gate, as the manifest holds them.

use std::f64::consts::{FRAC_PI_2, FRAC_PI_4};

use world::{Facing, Gate, Landmark};

use crate::tiny_world::TinyWorld;

/// A town as `tools/precompute` writes one: at true scale, its gate looking east.
const TOWN: &str = r#"{
  "kind": "town", "model": "town", "name": "Testby", "x": 1.5, "y": 0.5,
  "rotation": 1.5707963267948966, "facing": "east", "height": 0.2,
  "widthTiles": 12.38, "depthTiles": 10.38, "footprintTiles": 12.38, "riseTiles": 1.714,
  "gate": { "x": 6.69, "y": 0.5, "widthTiles": 0.298 },
  "collisionRadiusTiles": 0, "visibleFromTiles": 96, "tiles": 1
}"#;

/// The town, read.
fn town() -> Landmark {
  serde_json::from_str(TOWN).unwrap()
}

#[test]
fn a_landmark_reads_its_facing_its_ground_and_its_gate_and_writes_them_back() {
  let town = town();

  assert_eq!(town.facing, Facing::East);
  assert_eq!(town.rotation.to_bits(), FRAC_PI_2.to_bits());
  assert_eq!((town.width_tiles, town.depth_tiles), (12.38, 10.38));
  assert_eq!(
    town.gate,
    Some(Gate {
      x: 6.69,
      y: 0.5,
      width_tiles: 0.298
    })
  );

  let again: Landmark = serde_json::from_str(&serde_json::to_string(&town).unwrap()).unwrap();

  assert_eq!(again, town);
}

#[test]
fn a_lone_landmark_has_no_gate_and_writes_none() {
  let shrine: Landmark = serde_json::from_str(
    &TOWN
      .replace(
        r#""gate": { "x": 6.69, "y": 0.5, "widthTiles": 0.298 },"#,
        "",
      )
      .replace(r#""facing": "east""#, r#""facing": "north-west""#),
  )
  .unwrap();

  assert_eq!(shrine.gate, None);
  assert_eq!(shrine.facing, Facing::NorthWest);
  assert!(!serde_json::to_string(&shrine).unwrap().contains("gate"));
}

#[test]
fn a_landmark_without_a_facing_or_with_one_that_is_no_compass_word_is_refused() {
  assert!(serde_json::from_str::<Landmark>(&TOWN.replace(r#""facing": "east","#, "")).is_err());
  assert!(serde_json::from_str::<Landmark>(&TOWN.replace("\"east\"", "\"up\"")).is_err());
  assert!(serde_json::from_str::<Landmark>(&TOWN.replace(r#""widthTiles": 12.38,"#, "")).is_err());
  assert!(
    serde_json::from_str::<Landmark>(&TOWN.replace("\"widthTiles\": 0.298", "\"wide\": 1"))
      .is_err()
  );
}

#[test]
fn the_eight_facings_are_an_eighth_of_a_turn_apart_and_named_as_the_javascript_names_them() {
  let names = [
    "south",
    "south-east",
    "east",
    "north-east",
    "north",
    "north-west",
    "west",
    "south-west",
  ];

  for (at, (facing, name)) in Facing::ALL.into_iter().zip(names).enumerate() {
    assert_eq!(usize::from(facing.eighths()), at);
    assert_eq!(
      facing.turn().to_bits(),
      (f64::from(facing.eighths()) * FRAC_PI_4).to_bits()
    );
    assert_eq!(
      serde_json::to_string(&facing).unwrap(),
      format!("\"{name}\"")
    );
    assert_eq!(facing.is_cardinal(), at % 2 == 0);

    // A step that way is the sine and cosine of its turn, to the nearest whole tile.
    let (east, south) = facing.step();

    assert_eq!(f64::from(east), facing.turn().sin().round());
    assert_eq!(f64::from(south), facing.turn().cos().round());
  }
}

#[test]
fn a_place_that_faces_east_or_west_lies_with_its_depth_along_the_maps_x() {
  let mut town = town();

  assert_eq!(town.half_extent_on_map(), (5.19, 6.19));

  for (facing, halves) in [
    (Facing::West, (5.19, 6.19)),
    (Facing::South, (6.19, 5.19)),
    (Facing::North, (6.19, 5.19)),
    (Facing::SouthEast, (6.19, 5.19)),
  ] {
    town.facing = facing;
    assert_eq!(town.half_extent_on_map(), halves);
  }
}

#[test]
fn the_check_holds_a_landmark_to_its_facing_and_to_covering_some_ground() {
  let tiny = TinyWorld::write("landmarks");
  let mut manifest = tiny.manifest.clone();

  manifest.landmarks = vec![town()];
  assert!(manifest.check().is_ok());

  manifest.landmarks[0].rotation = 0.0;
  assert_eq!(
    manifest.check().unwrap_err().to_string(),
    "world manifest: landmarks.rotation is 0, expected the turn of its facing, 1.5707963267948966"
  );

  manifest.landmarks = vec![town()];
  manifest.landmarks[0].width_tiles = 0.0;
  assert_eq!(
    manifest.check().unwrap_err().to_string(),
    "world manifest: landmarks.widthTiles is 0, expected a number above 0"
  );

  manifest.landmarks = vec![town()];
  manifest.landmarks[0].depth_tiles = f64::NAN;
  assert_eq!(
    manifest.check().unwrap_err().to_string(),
    "world manifest: landmarks.depthTiles is NaN, expected a number above 0"
  );

  // A gate is in a wall, and walls stand square to the map.
  manifest.landmarks = vec![town()];
  manifest.landmarks[0].facing = Facing::SouthEast;
  manifest.landmarks[0].rotation = Facing::SouthEast.turn();
  assert_eq!(
    manifest.check().unwrap_err().to_string(),
    "world manifest: landmarks.facing is south-east, expected south, east, north or west for a \
     place with a gate"
  );

  manifest.landmarks[0].gate = None;
  assert!(manifest.check().is_ok());
}
