//! A chimney stack as a mesh: a shaft of coursed stone from the hearth through every
//! floor and the roof, flashed where it leaves the roof, corbelled out at its head, with
//! a pot.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint, Shading, Surface};
use crate::shape::{block, lathe};

use super::building_plan::BuildingPlan;
use super::chimney::{Chimney, FLUE_SIDE};
use super::lay::{
  Coursing, Face, Tones, between, fine_share, is_stand_in, loft, pieces_are_laid, pillow, vary,
};
use super::masonry::JOINT_TONE;
use super::materials::laid_block;
use super::wall_side::WallSide;

/// How far each of the two corbelled courses at the head of a stack oversails the one
/// below, in metres: an inch and a half, as far as a course can be stepped out.
const CORBEL: f64 = 0.04;

/// Height of each corbelled course, in metres.
const CORBEL_HEIGHT: f64 = 0.09;

/// Height of the flaunching, the mortar weathered up round the pot's foot, in metres.
const FLAUNCHING: f64 = 0.07;

/// Height of a chimney pot, in metres: an 18-inch pot.
const POT_HEIGHT: f64 = 0.45;

/// Outside radius of a chimney pot at its foot, in metres: it sits over the 9-inch
/// flue with an inch of clay each side.
const POT_RADIUS: f64 = FLUE_SIDE / 2.0 + 0.04;

/// How much narrower a pot is at its top than at its foot, in radius, in metres.
const POT_TAPER: f64 = 0.03;

/// Thickness of a chimney pot's wall, in metres.
const POT_WALL: f64 = 0.025;

/// How far the roll round a pot's rim stands out, in metres.
const POT_RIM: f64 = 0.015;

/// Sides of a chimney pot up close.
const POT_SIDES: usize = 14;

/// Colour of a fired clay chimney pot: terracotta, the browser version's roof tile
/// `#9c4a34` of `renderer/interiors/yard/building.js`.
const POT: [u8; 3] = [0x9c, 0x4a, 0x34];

/// Colour of lead flashing: weathered lead, a pale blue-grey.
const LEAD: [u8; 3] = [0x7c, 0x82, 0x88];

/// How far the lead flashing stands up the stack above the roof, in metres: 6 inches,
/// the upstand that keeps driven rain out.
const FLASHING_UPSTAND: f64 = 0.15;

/// Thickness of the flashing as drawn, in metres: lead is 2 mm; a centimetre and a half
/// stands clear of the stones behind it.
const FLASHING: f64 = 0.042;

/// How far below the roof's surface the flashing is carried, in metres, so no gap shows
/// under it on the steepest roof.
const FLASHING_TUCK: f64 = 0.3;

/// The least and greatest height of a course of a stack's stones, in metres: smaller
/// than a wall's, 5 to 8 inches, since a stack is built of what one man lifts on a roof.
const STACK_COURSE: (f64, f64) = (0.12, 0.2);

/// The least and greatest length of a stack's stones, in metres.
const STACK_STONE: (f64, f64) = (0.2, 0.42);

/// How far a stack's stones stand proud of its joints, least and most, in metres.
const STACK_PROUD: (f64, f64) = (0.008, 0.024);

/// How far a stack's stones' edges fall back to the joint, in metres.
const STACK_INSET: f64 = 0.01;

/// How deep a stack's stones are bedded behind its face, in metres.
const STACK_BED: f64 = 0.01;

/// How much darker and lighter than the stack's paint a stone may be, as factors.
const STACK_TONES: (f64, f64) = (0.84, 1.08);

/// Mixed into the plan's seed for a stack's stones.
const STACK_SEED: u32 = 0x7374_6b00;

impl BuildingPlan {
  /// The lowest and highest the roof's surface stands round a stack, in metres above
  /// the ground: where a gabled roof's slopes meet the stack's sides. The eaves for any
  /// other roof.
  pub(super) fn roof_round(&self, chimney: &Chimney) -> (f64, f64) {
    let Some(frame) = self.gable_frame() else {
      return (self.eaves(), self.eaves());
    };
    let across = Vec3::new(chimney.x, 0.0, chimney.z).dot(frame.across);
    let half = chimney.side / 2.0;
    let top = self.ridge_height();
    let (near, far) = ((across.abs() - half).max(0.0), across.abs() + half);

    (top - far * frame.slope(), top - near * frame.slope())
  }

  /// The chimney: a shaft from the top of the hearth's breast (the lowest ceiling) up
  /// through every floor and the roof,
  /// wide enough for a 9-inch flue inside a stone's thickness each side; where it leaves
  /// the roof, lead flashing round it; its head corbelled out in two courses under
  /// flaunching and a pot that is a real tube. The shaft ends at `chimney.top`; the
  /// corbel courses are the last of it and the pot stands above. Nearer to, the shaft's
  /// stones are laid one by one above the lowest ceiling.
  pub(super) fn chimney_mesh(&self, chimney: &Chimney, detail: Detail) -> Mesh {
    let made = &self.materials;
    let mut mesh = Mesh::new();
    let (side, top) = (chimney.side, chimney.top);
    let at = |height: f64| Vec3::new(chimney.x, height, chimney.z);
    let laid = pieces_are_laid(detail);
    let shaft = if laid {
      made.stack.toned(JOINT_TONE)
    } else {
      made
        .stack
        .toned(f64::midpoint(STACK_TONES.0, STACK_TONES.1))
    };
    let head = top - CORBEL_HEIGHT * 2.0;
    // Below the lowest ceiling the hearth's own breast is the chimney.
    let foot = self.floor_level(0) + self.headroom(0);

    mesh.add(
      &block(side, head - foot, side).moved(at(foot)),
      &shaft,
      Shading::Flat,
    );

    if !detail.shows(CORBEL) {
      // From far off the head is the shaft carried to the same height, and the pot a
      // block as wide and as tall as the pot at every rung but the stand-in for the
      // horizon: the pot is the top of the chimney's outline, which must not drop
      // between one rung and the next.
      mesh.add(
        &block(side, top - head, side).moved(at(head)),
        &made.stack,
        Shading::Flat,
      );

      if !is_stand_in(detail) || detail.shows(POT_RADIUS) {
        let pot = block(POT_RADIUS * 2.0, FLAUNCHING + POT_HEIGHT, POT_RADIUS * 2.0);

        mesh.add(
          &pot.moved(at(top)),
          &Paint::new(POT, Surface::Tile),
          Shading::Flat,
        );
      }

      return mesh;
    }

    for course in 0..2 {
      let wide = side + CORBEL * 2.0 * f64::from(course + 1);
      let step = block(wide, CORBEL_HEIGHT, wide);

      mesh.add(
        &step.moved(at(head + CORBEL_HEIGHT * f64::from(course))),
        &made.stack,
        Shading::Flat,
      );
    }

    // The flaunching slopes up from the head's edge to the pot.
    let square = |half: f64, height: f64| -> Vec<Vec3> {
      [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
        .map(|(east, south)| at(height) + Vec3::new(east * half, 0.0, south * half))
        .to_vec()
    };
    let flat = |half: f64| [(-half, -half), (half, -half), (half, half), (-half, half)];
    let flaunching = loft(
      &[
        square(side / 2.0 + CORBEL * 2.0, top),
        square(POT_RADIUS, top + FLAUNCHING),
      ],
      &flat(side / 2.0 + CORBEL * 2.0),
      &flat(POT_RADIUS),
    );
    let (outer, inner, foot) = (POT_RADIUS, POT_RADIUS - POT_WALL, top + FLAUNCHING);
    let lip = foot + POT_HEIGHT;
    let pot = lathe(
      &[
        (inner, foot),
        (outer, foot),
        (outer - POT_TAPER, lip - POT_RIM * 2.0),
        (outer - POT_TAPER + POT_RIM, lip - POT_RIM),
        (outer - POT_TAPER, lip),
        (inner - POT_TAPER, lip),
        (inner, foot),
      ],
      detail.sides(POT_SIDES),
    );

    mesh.add(&flaunching, &made.dressing, Shading::Flat);
    mesh.add(
      &pot.moved(at(0.0)),
      &Paint::new(POT, Surface::Tile),
      Shading::Soft,
    );

    let (low, high) = self.roof_round(chimney);

    if high < head {
      let lead = Paint::new(LEAD, Surface::Metal);
      let reach = side / 2.0 + FLASHING;

      if let Some(frame) = self.gable_frame() {
        // An apron that follows the roof's fall each way from the ridge: its top the
        // upstand above the roof's surface, its foot tucked under it.
        let middle = Vec3::new(chimney.x, 0.0, chimney.z);
        let (along, across) = (middle.dot(frame.along), middle.dot(frame.across));
        let surface = |at: f64| self.ridge_height() - frame.eaves - at.abs() * frame.slope();
        let mut places = vec![across - reach, across + reach];

        if across.abs() < reach {
          places.insert(1, 0.0);
        }

        let outline: Vec<(f64, f64)> = places
          .iter()
          .map(|&at| (at, surface(at) - FLASHING_TUCK))
          .chain(
            places
              .iter()
              .rev()
              .map(|&at| (at, surface(at) + FLASHING_UPSTAND)),
          )
          .collect();

        mesh.add(
          &frame.bar(&outline, along - reach, along + reach),
          &lead,
          Shading::Flat,
        );
      } else {
        let skirt = block(reach * 2.0, FLASHING_UPSTAND + FLASHING_TUCK, reach * 2.0);

        mesh.add(&skirt.moved(at(low - FLASHING_TUCK)), &lead, Shading::Flat);
      }
    }

    if laid {
      self.stack_stones(chimney, head, detail, &mut mesh);
    }

    mesh
  }

  /// A stack's stones, laid one by one in courses round its four faces from the lowest
  /// ceiling to its head.
  fn stack_stones(&self, chimney: &Chimney, head: f64, detail: Detail, mesh: &mut Mesh) {
    let mut tones = Tones::new(STACK_TONES);
    let seed = self.fabric_seed().wrapping_add(STACK_SEED);
    let half = chimney.side / 2.0;
    let foot = self.floor_level(0) + self.headroom(0);
    let fine = fine_share(detail);
    let middle = Vec3::new(chimney.x, 0.0, chimney.z);

    for (face_at, side) in WallSide::ALL.into_iter().enumerate() {
      let out = side.outward();
      let along = Vec3::Y.cross(out);
      let face = Face::flat(middle + out * half, along, Vec3::Y, out);
      let run = |_: f64, _: f64| (-half, half);
      let coursing = Coursing {
        rise: (foot, head),
        heights: STACK_COURSE,
        lengths: STACK_STONE,
        seed,
        pieces_seed: seed.wrapping_add(crate::number::index(face_at + 1)),
        blocked: &[],
        run: &run,
      };

      for piece in coursing.lay() {
        let chance = |what: usize| vary(seed, piece.course * 4 + face_at, piece.place + what);
        let stone = pillow(
          &face,
          &piece,
          STACK_INSET,
          between(STACK_PROUD, chance(1_000)),
          STACK_BED,
          chance(0) < fine,
        );

        tones.put(&stone, chance(2_000));
      }
    }

    tones.paint(mesh, &laid_block(&self.materials.stack), Shading::Flat);
  }
}
