//! Tests of the furniture.

use models::{Detail, Extent, Lod, MarkerKind, Model, Modelled, Piece, Standing};

use crate::furniture_pieces::{GREEN, SAMPLE_PIECES, SIZED_PIECES, pieces};
use crate::support::assert_sound;

/// How far outside its room a piece may reach, in metres: a millimetre, which covers
/// the rounding of a vertex to `f32` and nothing a walker could notice.
const ROOM_SLACK: f64 = 1e-3;

/// The most triangles the stand-in for the horizon may have: a hundred, the second
/// pass's budget for a single thing there. (The first pass held every piece to forty,
/// which a long table's top and a post for each of its trestles cannot keep to without
/// filling in the open space under it.)
const MOST_ON_THE_HORIZON: usize = 100;

/// A piece at one level of detail.
fn built(piece: &Piece, lod: Lod) -> Model {
  piece.model(Detail::stock(lod))
}

/// The highest point of a piece up close, in metres.
fn top_of(piece: &Piece) -> f64 {
  built(piece, Lod::Near)
    .bounds()
    .expect("a piece has corners")
    .max[1]
}

#[test]
fn every_piece_at_every_level_is_a_sound_mesh_with_something_in_it() {
  let mut checked = 0;

  for piece in pieces() {
    for lod in Lod::ALL {
      let model = built(&piece, lod);

      assert_sound(&format!("{} {piece:?} at {lod:?}", piece.name()), &model);
      assert!(model.triangle_count() > 0, "{piece:?} at {lod:?} is empty");
      checked += 1;
    }
  }

  assert_eq!(Piece::SAMPLES.len(), SAMPLE_PIECES, "sample pieces");
  assert_eq!(
    checked,
    (SAMPLE_PIECES + SIZED_PIECES) * 4,
    "models checked"
  );
}

#[test]
fn a_piece_never_gains_triangles_as_it_gets_farther_away() {
  for piece in pieces() {
    let counts = piece.lods(1.0).triangle_counts();

    assert!(
      counts.windows(2).all(|pair| pair[0] >= pair[1]),
      "{piece:?}: {counts:?} rises"
    );
    assert!(counts[0] > counts[3], "{piece:?}: {counts:?} does not fall");
    assert!(
      counts[3] <= MOST_ON_THE_HORIZON,
      "{piece:?}: {} triangles on the horizon",
      counts[3]
    );
  }
}

#[test]
fn every_piece_keeps_inside_the_room_it_is_given() {
  for piece in pieces() {
    let Extent {
      half_width,
      half_depth,
      height,
      ..
    } = piece.extent();

    for lod in Lod::ALL {
      let bounds = built(&piece, lod).bounds().expect("a piece has corners");
      let inside = bounds.min[0] >= -half_width - ROOM_SLACK
        && bounds.max[0] <= half_width + ROOM_SLACK
        && bounds.min[1] >= -ROOM_SLACK
        && bounds.max[1] <= height + ROOM_SLACK
        && bounds.min[2] >= -half_depth - ROOM_SLACK
        && bounds.max[2] <= half_depth + ROOM_SLACK;

      assert!(
        inside,
        "{piece:?} at {lod:?}: {bounds:?} outside {half_width} x {height} x {half_depth}"
      );
    }
  }
}

#[test]
fn a_piece_fills_most_of_the_room_it_is_given() {
  for piece in Piece::SAMPLES {
    let extent = piece.extent();
    let size = built(&piece, Lod::Near)
      .bounds()
      .expect("a piece has corners")
      .size();

    // A sconce and a banner hang high on the wall, and a candle or a place setting is
    // given a table's elbow room; everything else reaches at least three quarters of
    // each measure it is given.
    if matches!(extent.standing, Standing::Wall | Standing::Top) {
      continue;
    }

    assert!(
      size[0] >= extent.half_width * 1.5,
      "{piece:?} is {} m wide",
      size[0]
    );
    assert!(
      size[2] >= extent.half_depth * 1.5,
      "{piece:?} is {} m deep",
      size[2]
    );
    assert!(
      size[1] >= extent.height * 0.75,
      "{piece:?} is {} m tall",
      size[1]
    );
  }
}

#[test]
fn only_what_stands_on_the_floor_blocks_a_walker() {
  for piece in pieces() {
    let extent = piece.extent();
    let model = built(&piece, Lod::Near);

    if extent.standing == Standing::Floor {
      assert_eq!(
        model.colliders,
        vec![piece.collider().expect("a floor piece is solid")]
      );
      assert!(model.colliders[0].blocks(0.0, 0.0, 0.0));
    } else {
      assert!(model.colliders.is_empty(), "{piece:?} should not block");
      assert!(piece.collider().is_none());
    }
  }
}

#[test]
fn every_flame_is_a_light_with_its_size_and_a_glow_has_none() {
  let flames = |piece: &Piece| -> Vec<([f64; 2], [f64; 3])> {
    built(piece, Lod::Near)
      .markers
      .iter()
      .filter_map(|marker| match marker.kind {
        MarkerKind::Light { flame, .. } => Some((flame, [marker.at.x, marker.at.y, marker.at.z])),
        _ => None,
      })
      .collect()
  };
  // Each piece, how many flames it shows, and the least and most a flame may be tall:
  // a candle's 3 to 6 cm, a torch's hand and a half, a fire's 0.2 to 0.5 m.
  let burning = [
    (
      Piece::Hearth {
        width: 1.8,
        height: 2.6,
      },
      1,
      (0.4, 0.5),
    ),
    (Piece::Candle, 1, (0.03, 0.04)),
    (Piece::CandleStand, 1, (0.03, 0.07)),
    (Piece::Chandelier { chain: 1.0 }, 8, (0.03, 0.06)),
    (Piece::Sconce { lit: true }, 1, (0.15, 0.2)),
    (Piece::Brazier, 1, (0.2, 0.4)),
    (Piece::Lantern, 1, (0.3, 0.4)),
    (Piece::Forge { height: 2.6 }, 1, (0.15, 0.25)),
  ];

  for (piece, count, (least, most)) in burning {
    let lit = flames(&piece);

    assert_eq!(lit.len(), count, "{piece:?} flames");

    for ([width, height], at) in lit {
      assert!(
        width > 0.0 && width <= height * 2.0 + 0.5,
        "{piece:?} flame {width} wide"
      );
      assert!(
        (least..=most).contains(&height),
        "{piece:?} flame {height} tall"
      );
      assert!(at[1] > 0.0, "{piece:?} flame stands at {at:?}");
    }
  }

  // A hearth's fire stands on its embers in the middle of the fire bed, inside the
  // fireplace (whose back is at -0.45, its jambs' faces at +0.17), on the middle line.
  let hearth = flames(&Piece::Hearth {
    width: 1.8,
    height: 2.6,
  });

  for ([_, _], [x, y, z]) in hearth {
    assert!(x.abs() < 1e-6, "the hearth's fire is {x} m off its middle");
    assert!(
      (0.05..0.15).contains(&y),
      "the hearth's fire stands {y} m up"
    );
    assert!(
      (-0.33..0.17).contains(&z),
      "the hearth's fire is at {z} m, outside its firebox"
    );
  }

  // The altar's crystal and the mushrooms glow with no flame; the altar's two candles
  // burn.
  let glow = flames(&Piece::Mushrooms);

  assert_eq!(glow.len(), 1, "the mushrooms' glow");
  assert_eq!(glow[0].0, [0.0; 2], "the mushrooms show no flame");

  let altar = flames(&Piece::Altar);

  assert_eq!(altar.len(), 3, "the altar's crystal and candles");
  assert_eq!(altar[0].0, [0.0; 2], "the crystal");
}

#[test]
fn everything_that_burns_or_glows_carries_its_light_at_every_level() {
  let lit = |piece: &Piece, lod: Lod| {
    built(piece, lod)
      .markers
      .iter()
      .find_map(|marker| match marker.kind {
        MarkerKind::Light { color, power, .. } => Some((color, power)),
        _ => None,
      })
  };
  let burning = [
    (
      Piece::Hearth {
        width: 1.8,
        height: 2.6,
      },
      [0xff, 0x9a, 0x4a],
      13.0,
    ),
    (Piece::Candle, [0xff, 0xc2, 0x7a], 1.6),
    (Piece::Brazier, [0xff, 0xb0, 0x66], 6.0),
    (Piece::Sconce { lit: true }, [0xff, 0xb0, 0x66], 5.0),
    (Piece::Altar, [0x7f, 0xe9, 0xff], 10.0),
    (Piece::Mushrooms, [0x8d, 0xff, 0xd0], 3.5),
  ];

  for (piece, color, power) in burning {
    for lod in Lod::ALL {
      assert_eq!(
        lit(&piece, lod),
        Some((color, power)),
        "{piece:?} at {lod:?}"
      );
    }
  }

  assert!(lit(&Piece::Lantern, Lod::Near).is_some_and(|(_, power)| power > 13.0));
  assert_eq!(lit(&Piece::Sconce { lit: false }, Lod::Near), None);
  assert_eq!(
    lit(
      &Piece::Table {
        width: 1.6,
        depth: 0.8
      },
      Lod::Near
    ),
    None
  );
}

#[test]
fn furniture_is_the_size_people_are() {
  let close = |a: f64, b: f64| (a - b).abs() < ROOM_SLACK;

  assert!(
    close(
      top_of(&Piece::Table {
        width: 1.6,
        depth: 0.8
      }),
      0.75
    ),
    "table top"
  );
  assert!(
    close(top_of(&Piece::Bench { width: 1.5 }), 0.45),
    "bench seat"
  );
  assert!(close(top_of(&Piece::Stool), 0.45), "stool seat");
  assert!(close(top_of(&Piece::Barrel), 0.95), "barrel");
  assert!(
    close(
      top_of(&Piece::Pillar {
        height: 5.5,
        radius: 0.3
      }),
      5.5
    ),
    "pillar"
  );
  assert!(
    close(
      top_of(&Piece::Hearth {
        width: 2.2,
        height: 3.0
      }),
      3.0
    ),
    "chimney breast"
  );

  let bed = built(&Piece::Bed { blanket: GREEN }, Lod::Near);
  let size = bed.bounds().expect("a bed has corners").size();

  assert!(
    close(size[2], 1.95) && close(size[0], 0.95),
    "bed is {size:?}"
  );
  // The headboard is at the north end and someone lies on the mattress, knee-high.
  let lying = bed
    .markers
    .iter()
    .find(|marker| marker.kind == MarkerKind::Bed)
    .expect("a place to lie");

  assert!(
    lying.at.y > 0.4 && lying.at.y < 0.6,
    "lying at {}",
    lying.at.y
  );
  assert!(
    bed
      .solid
      .vertices
      .iter()
      .any(|v| v.position[1] > 0.85 && v.position[2] < -0.9)
  );
  assert!(
    !bed
      .solid
      .vertices
      .iter()
      .any(|v| v.position[1] > 0.6 && v.position[2] > 0.0)
  );
}

#[test]
fn the_keeper_stands_behind_the_counter_on_its_north_side() {
  let counter = Piece::Counter { width: 3.0 };
  let model = built(&counter, Lod::Near);
  let post = model
    .markers
    .iter()
    .find(|marker| marker.kind == MarkerKind::Post)
    .expect("a post");

  assert!(
    post.at.z < -counter.extent().half_depth,
    "post at z {}",
    post.at.z
  );
  assert!(post.at.z > -counter.extent().half_depth - 0.8);
  // The serving top is at elbow height; mugs and a keg stand on it.
  assert!(
    model
      .solid
      .vertices
      .iter()
      .any(|v| (f64::from(v.position[1]) - 1.0).abs() < ROOM_SLACK)
  );
}

#[test]
fn what_hangs_on_a_wall_has_its_back_against_it_and_is_out_of_reach() {
  for piece in [Piece::Sconce { lit: true }, Piece::Banner { color: GREEN }] {
    let bounds = built(&piece, Lod::Near).bounds().expect("corners");

    assert!(
      (bounds.min[2] + piece.extent().half_depth).abs() < ROOM_SLACK,
      "{piece:?} back at {}",
      bounds.min[2]
    );
    // Nothing of it is low enough to walk into: the avatar is 1.75 m tall.
    assert!(
      bounds.min[1] > 1.75,
      "{piece:?} hangs down to {}",
      bounds.min[1]
    );
  }
}

#[test]
fn the_same_piece_is_built_the_same_way_every_time() {
  for piece in pieces() {
    assert_eq!(
      built(&piece, Lod::Near),
      built(&piece, Lod::Near),
      "{piece:?}"
    );
  }
}
