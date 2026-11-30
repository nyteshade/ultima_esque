//! The outside of a wall laid piece by piece: stones in courses, or boards.

use crate::detail::Detail;
use crate::mesh::{Mesh, Paint, Shading};

use super::building_plan::BuildingPlan;
use super::building_style::STONE_HOUSE_WALL;
use super::lay::{
  Coursing, Tones, between, fine_share, is_stand_in, pieces_are_laid, pillow, vary,
};
use super::materials::{WallBuild, laid_block};
use super::opening::{Fill, WallRef};
use super::plinth::PLINTH_HEIGHT;
use super::shutters::SHUTTER_GREEN;
use super::timber_frame::{FRAME_SHARE, STUD, STUD_SHARE};
use super::wall_panel::WallPanel;
use super::wall_side::WallSide;
use super::window_mesh::GLASS;

/// How one kind of wall is laid: the size of its pieces and how they sit.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Bond {
  /// The least and greatest height of a course, in metres.
  heights: (f64, f64),
  /// The least and greatest length of a piece, in metres.
  lengths: (f64, f64),
  /// How far the least and the most prominent piece stands proud of the joints, in
  /// metres.
  proud: (f64, f64),
  /// How far a piece's edges fall back to the joint, in metres.
  inset: f64,
  /// How much darker and lighter than the wall's paint a piece may be, as factors.
  tones: (f64, f64),
}

/// Coursed rubble, as cottages and town houses are built of: stones as they come from
/// the quarry, 5 to 10 inches high and 9 to 22 long, laid to rough courses with their
/// faces left as split, an inch or so out of true.
const RUBBLE: Bond = Bond {
  heights: (0.13, 0.26),
  lengths: (0.22, 0.56),
  proud: (0.012, 0.034),
  inset: 0.014,
  tones: (0.84, 1.1),
};

/// Ashlar, as castles and great halls are built of: squared blocks 10 to 15 inches high
/// and 16 to 36 long, dressed flat with fine joints.
const ASHLAR: Bond = Bond {
  heights: (0.25, 0.38),
  lengths: (0.4, 0.9),
  proud: (0.008, 0.016),
  inset: 0.009,
  tones: (0.88, 1.08),
};

/// Weatherboards or hewn logs: 8 to 9 inches high, in lengths of 8 to 14 feet, each
/// edge rounded off and standing proud of the shadow between two boards.
const BOARDS: Bond = Bond {
  heights: (0.2, 0.23),
  lengths: (2.4, 4.3),
  proud: (0.016, 0.024),
  inset: 0.012,
  tones: (0.84, 1.1),
};

/// How deep a piece's bed lies behind the wall's face, in metres: enough to stay in a
/// round tower's wall, whose face between two of its corners lies up to 2 cm inside
/// the true circle the pieces follow.
const BEDDING: f64 = 0.025;

/// How much darker than a wall's pieces its joints and the shadows between its boards
/// are, as a factor: recessed mortar reads as two thirds of the stone's tone.
pub(super) const JOINT_TONE: f64 = 0.66;

/// The least and greatest length of a stone in a round tower's wall, in metres: a
/// stone half a metre long with a flat face lies within 8 mm of a 4 m tower's curve.
const ROUND_STONE: (f64, f64) = (0.28, 0.5);

/// How much prouder a round tower's stones stand than a straight wall's, in metres:
/// the 8 mm the middle of the longest falls behind the curve.
const ROUND_LIFT: f64 = 0.008;

/// Colour of an open doorway or an arrow loop seen from far off: the dark of the room
/// behind it. Same value as the sooted firebox in `furniture/home/hearth.rs`.
const LOOP_DARK: [u8; 3] = [0x15, 0x12, 0x0f];

/// Mixed into a plan's seed for the lift and tone of each piece of wall.
const PIECE_PLACE: (usize, usize) = (40_009, 80_021);

impl Bond {
  /// The tone a wall laid this way has taken as a whole, as a factor on its paint: the
  /// mean tone of its pieces over the part of the wall their faces fill, and the tone
  /// of the joints over the rest. A joint's share is the strip each piece's edge falls
  /// back over, along its length and its height. A level that does not lay the wall
  /// piece by piece paints it this tone, so the wall does not change colour where the
  /// levels change.
  fn mean_tone(&self) -> f64 {
    let mean = |range: (f64, f64)| f64::midpoint(range.0, range.1);
    let joints = (self.inset / mean(self.heights) + self.inset / mean(self.lengths)).min(1.0);

    mean(self.tones) * (1.0 - joints) + JOINT_TONE * joints
  }
}

impl BuildingPlan {
  /// The paint of the outside of the walls as a level that does not lay them piece by
  /// piece shows them: the wall's paint at the tone the laid wall has as a whole; and,
  /// for a timber frame too far off for its timbers to be drawn, the panels' colour
  /// mixed with the timbers' by the share of the wall the timbers cover.
  ///
  /// `side` names one wall of a rectangular building, whose own openings then colour
  /// it; `None` takes all the walls together.
  pub(super) fn wall_paint_from_afar(&self, detail: Detail, side: Option<WallSide>) -> Paint {
    let made = &self.materials;
    let wall = if made.build == WallBuild::Framed && !detail.shows(STUD / 2.0) {
      // Too far for the studs: their share of the wall goes into the panels' colour;
      // on the horizon's stand-in, which draws no timber, all the frame's share does.
      let share = if !is_stand_in(detail) {
        STUD_SHARE
      } else {
        FRAME_SHARE
      };

      rules::color::lerp(made.wall.color, made.timber.color, share)
    } else {
      self
        .bond()
        .map_or(made.wall, |bond| made.wall.toned(bond.mean_tone()))
        .color
    };

    if !is_stand_in(detail) {
      return Paint {
        color: wall,
        ..made.wall
      };
    }

    // The stand-in for the horizon has no openings: what its doors, windows and
    // shutters cover of the walls goes into the walls' colour, each by its area.
    let (half_width, half_depth) = self.footprint.half_extent();
    let girth = match side {
      Some(side) if side.runs_along_x() => half_width * 2.0,
      Some(_) => half_depth * 2.0,
      None if self.footprint.is_round() => std::f64::consts::TAU * half_width,
      None => (half_width + half_depth) * 4.0,
    };
    let walls = girth * self.eaves();
    let mut mixed = wall.map(|channel| channel * walls);
    let mut covered = 0.0;

    for opening in &self.openings {
      let on_side = side.is_none_or(|side| opening.wall == WallRef::Outer(side));

      if matches!(opening.wall, WallRef::Partition(_)) || !on_side {
        continue;
      }

      let area = opening.width * opening.height;
      let (color, shuttered) = match opening.fill {
        Fill::Door(_) => (made.door.color, false),
        Fill::Window(fill) => (
          rules::color::srgb_to_linear(if fill.glazed { GLASS } else { LOOP_DARK }),
          fill.shutters,
        ),
        Fill::Open => (rules::color::srgb_to_linear(LOOP_DARK), false),
      };
      let shutters = rules::color::srgb_to_linear(SHUTTER_GREEN);

      for (paint, size) in [
        (color, area),
        (shutters, if shuttered { area } else { 0.0 }),
      ] {
        for channel in 0..3 {
          mixed[channel] += (paint[channel] - wall[channel]) * size;
        }

        covered += size;
      }
    }

    Paint {
      color: if covered < walls {
        mixed.map(|channel| channel / walls)
      } else {
        wall
      },
      ..made.wall
    }
  }

  /// A seed for everything laid piece by piece in the fabric, from what the plan is and
  /// how large: the same plan is always the same building, and two cottages of
  /// different sizes do not share a pattern of stones.
  pub(super) fn fabric_seed(&self) -> u32 {
    let (half_width, half_depth) = self.footprint.half_extent();
    let millimetres = |metres: f64| crate::number::index(crate::number::nearest(metres * 1000.0));

    world::rng::hash_ints(&[
      crate::number::hashable(millimetres(half_width)),
      crate::number::hashable(millimetres(half_depth)),
      crate::number::hashable(millimetres(self.eaves())),
      crate::number::hashable(crate::number::index(self.openings.len())),
    ])
  }

  /// How the building's walls are laid, or `None` for walls rendered smooth (mud brick),
  /// filled between timbers (a frame) or of courses too fine to lay one by one (brick,
  /// whose courses the renderer draws as grain).
  fn bond(&self) -> Option<Bond> {
    match self.materials.build {
      WallBuild::Stone if self.wall_thickness > STONE_HOUSE_WALL => Some(ASHLAR),
      WallBuild::Stone => Some(RUBBLE),
      WallBuild::Timber => Some(BOARDS),
      WallBuild::Framed | WallBuild::MudBrick | WallBuild::Brick => None,
    }
  }

  /// True when the walls are drawn piece by piece at this level of detail, so that what
  /// lies behind the pieces is the joints between them.
  pub(super) fn walls_are_laid(&self, detail: Detail) -> bool {
    self.bond().is_some() && pieces_are_laid(detail)
  }

  /// The outside of every wall laid piece by piece: each stone or board a block of its
  /// own size, tone and lift, set in courses that run round the whole building and
  /// broken round every opening and its dressings. Empty where the walls are not laid
  /// in pieces or the pieces are too small to see.
  pub(super) fn masonry(&self, panels: &[WallPanel], detail: Detail) -> Mesh {
    let mut mesh = Mesh::new();
    let Some(bond) = self.bond().filter(|_| self.walls_are_laid(detail)) else {
      return mesh;
    };
    let seed = self.fabric_seed();
    let fine = fine_share(detail);
    for (at, panel) in panels.iter().enumerate() {
      let mut tones = Tones::new(bond.tones);
      let blocked = self.dressed_holes(panel);
      let run = |low: f64, high: f64| panel.run_at(low, high);
      // Round a tower a long stone's straight face would sink behind the curve of the
      // wall, so its stones are cut shorter and stand a little prouder.
      let (lengths, lift) = if panel.side.is_some() {
        (bond.lengths, 0.0)
      } else {
        (
          (
            bond.lengths.0.min(ROUND_STONE.0),
            bond.lengths.1.min(ROUND_STONE.1),
          ),
          ROUND_LIFT,
        )
      };
      let coursing = Coursing {
        rise: (PLINTH_HEIGHT, panel.peak()),
        heights: bond.heights,
        lengths,
        seed,
        pieces_seed: seed.wrapping_add(crate::number::index(at + 1)),
        blocked: &blocked,
        run: &run,
      };

      for piece in coursing.lay() {
        let chance = |what: usize| vary(seed, piece.course * 4 + at, piece.place + what);
        let block = pillow(
          &panel.face,
          &piece,
          bond.inset,
          between(bond.proud, chance(PIECE_PLACE.0)) + lift,
          BEDDING,
          chance(0) < fine,
        );

        tones.put(&block, chance(PIECE_PLACE.1));
      }

      // Boards and logs are grained along the wall they are laid in, taken at the
      // middle of its run.
      let middle = f64::midpoint(panel.run.0, panel.run.1);
      let way =
        panel.face.at(middle + 1.0, PLINTH_HEIGHT, 0.0) - panel.face.at(middle, PLINTH_HEIGHT, 0.0);

      tones.paint(
        &mut mesh,
        &laid_block(&self.materials.wall).along(way),
        Shading::Flat,
      );
    }

    mesh
  }
}
