//! Tests of the furniture.

use models::{Detail, Extent, Lod, MarkerKind, Model, Modelled, Piece, Standing};

use crate::support::assert_sound;

/// How far outside its room a piece may reach, in metres: a millimetre, which covers
/// the rounding of a vertex to `f32` and nothing a walker could notice.
const ROOM_SLACK: f64 = 1e-3;

/// The most triangles the stand-in for the horizon may have.
const MOST_ON_THE_HORIZON: usize = 40;

/// A colour for the pieces that take one.
const GREEN: [u8; 3] = [0x4a, 0x6a, 0x4a];

/// Every sample piece, and the parameterised ones again at the sizes rooms ask for.
fn pieces() -> Vec<Piece> {
  let mut all = Piece::SAMPLES.to_vec();

  all.extend([
    Piece::Hearth {
      width: 2.2,
      height: 3.0,
    },
    Piece::Hearth {
      width: 1.4,
      height: 2.4,
    },
    Piece::Table {
      width: 2.6,
      depth: 1.1,
    },
    Piece::Table {
      width: 1.2,
      depth: 0.7,
    },
    Piece::Table {
      width: 1.2,
      depth: 4.5,
    },
    Piece::Bench { width: 2.4 },
    Piece::Bench { width: 0.8 },
    Piece::Crate { side: 0.8 },
    Piece::Crate { side: 0.45 },
    Piece::Counter { width: 5.5 },
    Piece::Counter { width: 2.0 },
    Piece::Rug {
      width: 3.4,
      depth: 2.0,
      color: GREEN,
    },
    Piece::Rug {
      width: 3.0,
      depth: 9.0,
      color: GREEN,
    },
    Piece::Pillar {
      height: 8.0,
      radius: 0.5,
    },
    Piece::Pillar {
      height: 5.5,
      radius: 0.3,
    },
    Piece::Sconce { lit: false },
    Piece::Throne { color: GREEN },
    Piece::Banner { color: GREEN },
    Piece::Bed { blanket: GREEN },
  ]);
  all
}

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

  assert_eq!(Piece::SAMPLES.len(), 30, "sample pieces");
  assert_eq!(checked, 49 * 4, "models checked");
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
fn everything_that_burns_or_glows_carries_its_light_at_every_level() {
  let lit = |piece: &Piece, lod: Lod| {
    built(piece, lod)
      .markers
      .iter()
      .find_map(|marker| match marker.kind {
        MarkerKind::Light { color, power } => Some((color, power)),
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
