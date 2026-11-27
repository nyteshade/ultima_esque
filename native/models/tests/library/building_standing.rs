//! What stands in the rooms of every kind of building, over seeds and climates: each
//! thing stands where such a thing does, against its wall, on its table, under its
//! chimney.

use models::{Footprint, PARTITION_THICKNESS, Piece, Placed, Standing};

use crate::building_plans::every_plan;

/// How far a thing may stand off the wall it is said to be against, in metres: the
/// finger's gap left at a round tower's wall, and a little.
const AGAINST: f64 = 0.05;

/// Where a point given in a building's space lies in a placed piece's own: x along its
/// width, z toward its front.
fn in_piece(placed: &Placed, x: f64, z: f64) -> (f64, f64) {
  let (sin, cos) = placed.turn.sin_cos();
  let (dx, dz) = (x - placed.x, z - placed.z);

  (dx * cos - dz * sin, dx * sin + dz * cos)
}

/// True when the point (`x`, `z`) lies over a placed piece, within `slack` metres.
fn over(placed: &Placed, x: f64, z: f64, slack: f64) -> bool {
  let extent = placed.piece.extent();
  let (along, out) = in_piece(placed, x, z);

  along.abs() <= extent.half_width + slack && out.abs() <= extent.half_depth + slack
}

#[test]
fn every_hearth_stands_under_the_chimney_and_every_chimney_over_a_hearth() {
  let (mut hearths, mut chimneys) = (0, 0);

  for (name, plan) in every_plan() {
    let built: Vec<&Placed> = plan
      .furniture
      .iter()
      .filter(|placed| {
        matches!(
          placed.piece,
          Piece::Hearth { .. } | Piece::CookingHearth { .. } | Piece::Forge { .. }
        )
      })
      .collect();

    match plan.chimney {
      None => assert!(built.is_empty(), "{name}: a hearth with no chimney"),
      Some(chimney) => {
        assert!(!built.is_empty(), "{name}: a chimney with no hearth");

        for hearth in &built {
          let (along, out) = in_piece(hearth, chimney.x, chimney.z);
          let depth = hearth.piece.extent().half_depth;

          // The stack is centred on the hearth along its wall, and stands over the
          // hearth's back or in the wall behind it (an inside wall's whole thickness,
          // for hearths back to back; an outside wall's inner part).
          assert!(
            along.abs() < 0.01,
            "{name}: the stack is {along:.3} m aside"
          );
          assert!(
            out <= depth && out >= -depth - PARTITION_THICKNESS - chimney.side / 2.0,
            "{name}: the stack is {out:.3} m before the hearth's middle"
          );
          assert_eq!(hearth.storey, 0, "{name}: a hearth upstairs");
          hearths += 1;
        }

        chimneys += 1;
      }
    }
  }

  assert!(chimneys >= 9 * 7 * 6, "only {chimneys} chimneys");
  assert!(hearths > chimneys, "no hearths stand back to back");
}

#[test]
fn things_against_walls_are_against_them_and_things_on_tables_are_on_them() {
  let (mut hung, mut backed, mut topped) = (0, 0, 0);

  for (name, plan) in every_plan() {
    for placed in &plan.furniture {
      let extent = placed.piece.extent();
      let (sin, cos) = placed.turn.sin_cos();
      let back = (
        placed.x - sin * extent.half_depth,
        placed.z - cos * extent.half_depth,
      );
      let against_a_wall = match plan.footprint {
        Footprint::Rect { .. } => plan.rooms.iter().any(|room| {
          room.storey == placed.storey
            && room.holds(placed.x, placed.z)
            && [
              back.0 - room.west,
              room.east - back.0,
              back.1 - room.north,
              room.south - back.1,
            ]
            .iter()
            .any(|off| off.abs() < AGAINST)
        }),
        Footprint::Round { .. } => {
          let inside = plan.storey_radius(placed.storey) - plan.wall_thickness;
          let corner = (
            back.0 + cos * extent.half_width,
            back.1 - sin * extent.half_width,
          );

          (inside - corner.0.hypot(corner.1)).abs() < AGAINST
        }
      };
      let built_in = matches!(
        placed.piece,
        Piece::Hearth { .. }
          | Piece::CookingHearth { .. }
          | Piece::Forge { .. }
          | Piece::Shelves
          | Piece::Cupboard
          | Piece::Dresser
          | Piece::Rack
          | Piece::GrainBin
          | Piece::HayRack
          | Piece::TackPegs
          | Piece::FireTools
      );

      match extent.standing {
        Standing::Wall => {
          assert!(
            against_a_wall,
            "{name}: {:?} hangs on no wall",
            placed.piece
          );
          assert_eq!(placed.lift, 0.0, "{name}: {:?}", placed.piece);
          hung += 1;
        }
        Standing::Floor | Standing::Flat => {
          // What does not stand on the floor stands on a dais, at the height of its deck.
          let on_a_dais = plan.furniture.iter().any(|base| {
            matches!(base.piece, Piece::Dais { .. })
              && base.storey == placed.storey
              && over(base, placed.x, placed.z, 0.0)
              && (base.piece.extent().height - placed.lift).abs() < 1e-9
          });

          assert!(
            placed.lift == 0.0 || on_a_dais,
            "{name}: {:?} floats",
            placed.piece
          );

          if built_in {
            assert!(
              against_a_wall,
              "{name}: {:?} stands off the wall",
              placed.piece
            );
            backed += 1;
          }
        }
        Standing::Top if matches!(placed.piece, Piece::Chandelier { .. }) => {
          // A wheel of candles hangs from the roof, over heads.
          let ceiling = plan.headroom(placed.storey);

          assert!(
            (placed.lift + extent.height - ceiling).abs() < 1e-6 && placed.lift >= 2.2,
            "{name}: a chandelier hung at {}",
            placed.lift
          );
          topped += 1;
        }
        Standing::Top => {
          let under = plan.furniture.iter().find(|base| {
            let room = base.piece.extent();

            base.storey == placed.storey
              && room.standing == Standing::Floor
              && over(base, placed.x, placed.z, -extent.half_width.min(0.05))
          });
          let base = under.unwrap_or_else(|| panic!("{name}: {:?} on nothing", placed.piece));
          let top = base.piece.extent().height;

          // A thing on a table stands on its top; on an altar or a counter, no higher
          // than the piece reaches.
          if matches!(
            base.piece,
            Piece::Table { .. } | Piece::LongTable { .. } | Piece::HighTable { .. } | Piece::Chest
          ) {
            assert!(
              (placed.lift - base.lift - top).abs() < 1e-9,
              "{name}: {:?}",
              placed.piece
            );
          }

          assert!(
            placed.lift > 0.3 && placed.lift <= base.lift + top + 1e-9,
            "{name}: {:?} at {} on {:?}",
            placed.piece,
            placed.lift,
            base.piece
          );
          topped += 1;
        }
      }
    }
  }

  assert!(hung > 5_000, "only {hung} things hung on walls");
  assert!(backed > 3_000, "only {backed} things backed against walls");
  assert!(topped > 3_000, "only {topped} things stood on others");
}

#[test]
fn nothing_hangs_across_another_thing_on_the_same_wall() {
  let mut pairs = 0;

  for (name, plan) in every_plan() {
    let hung: Vec<&Placed> = plan
      .furniture
      .iter()
      .filter(|placed| placed.piece.extent().standing == Standing::Wall)
      .collect();

    for (at, first) in hung.iter().enumerate() {
      for second in hung.iter().skip(at + 1) {
        let together = plan.rooms.iter().any(|room| {
          room.storey == first.storey
            && first.storey == second.storey
            && room.holds(first.x, first.z)
            && room.holds(second.x, second.z)
        });

        if together {
          let reach = first.piece.extent().half_width + second.piece.extent().half_width;
          let (along, out) = in_piece(first, second.x, second.z);

          assert!(
            along.abs() >= reach - 1e-3 || out.abs() > 0.5,
            "{name}: {:?} hangs across {:?}",
            first.piece,
            second.piece
          );
          pairs += 1;
        }
      }
    }
  }

  assert!(pairs > 10_000, "only {pairs} pairs of hung things");
}
