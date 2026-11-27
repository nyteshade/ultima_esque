//! A branching coral: `coral_a`.

use crate::detail::{Detail, Lod};
use crate::math::{Frame, Vec3};
use crate::mesh::{Paint, Shading, Surface};
use crate::model::Model;
use crate::number::{nearest, real};
use crate::prop::{Prop, PropSize};
use crate::shape::{cone, lump, tube};

use super::dice::Dice;
use super::mix::mixed;
use super::parts::Parts;
use super::thinning::rung;

/// The size of the coral: a staghorn coral (Acropora cervicornis), a thicket of
/// cylindrical branches that fork again and again. A colony stands 0.3–2 m; 1.0 m at
/// the catalog's 0.6–1.6 gives 0.6–1.6 m. (The browser version's stood 1.6 m.)
pub(super) const SIZE: PropSize = PropSize {
  reference_height: 1.0,
  real_range: (0.3, 2.0),
  catalog_scale: (0.6, 1.6),
};

/// Colour of the living coral. Same value as `coral_a` in
/// `renderer/models/props/index.js`.
const PINK: [u8; 3] = [0xe8, 0x69, 0x7a];

/// Colour of a growing tip: a staghorn's last few centimetres have no algae in them yet
/// and are nearly white.
const TIP: [u8; 3] = [0xf7, 0xdc, 0xd2];

/// Colour of the dead rock the colony stands on: old reef limestone.
const ROCK: [u8; 3] = [0x8f, 0x8a, 0x7c];

/// How many main branches leave the base, least and most.
const MAINS: (usize, usize) = (4, 7);

/// How many times a main branch forks before its tips.
const FORKS: usize = 4;

/// Length of a main branch's first piece, in metres before the colony is fitted to its
/// height, and radius of its foot: a staghorn's branches are 1–4 cm through.
const FIRST: (f64, f64) = (0.24, 0.03);

/// How much shorter and thinner each fork's branches are than the one they leave.
const SHORTER: f64 = 0.85;

/// See [`SHORTER`].
const THINNER: f64 = 0.86;

/// How far a branch turns from the one it leaves, in radians, least and most: a
/// staghorn forks at 50–90° between its two branches.
const FORK_ANGLE: (f64, f64) = (0.45, 0.9);

/// How strongly a new branch is pulled toward the light, as a share of its direction.
const UPWARD: f64 = 0.45;

/// How far a main branch leans from upright, in radians, least and most.
const MAIN_LEAN: (f64, f64) = (0.4, 1.2);

/// One fork in this many throws a third branch.
const THIRD_IN: usize = 4;

/// Sides round a branch up close.
const SIDES: usize = 7;

/// How far each point of a branch's skin is pushed in or out, as a share of its
/// distance from the middle of the branch: the knobbly skin of crowded corallites.
const KNOBBLY: f64 = 0.1;

/// Corallites drawn to each metre of branch up close: the little tubes each polyp
/// sits in, a staghorn's are 1–2 mm across and here 6 mm so they show.
const NUBS_PER_METRE: f64 = 70.0;

/// Radius and height of a corallite, in metres.
const NUB: (f64, f64) = (0.004, 0.009);

/// How many generations of forks are left off on each of the seven rungs of detail,
/// their length added to the branches that carried them. On the horizon the colony is
/// one lump and this is not used.
const PRUNED: [usize; 7] = [0, 0, 0, 1, 2, 3, 0];

/// How much thicker a branch that has lost its forks is drawn for each generation left
/// off: its two thinner branches together showed 2 × [`THINNER`] of its width, less the
/// half of them that crossed one another in so dense a thicket.
const PRUNED_SWELL: f64 = 1.35;

/// The share of pale tip in the colour of a branch that stands for its lost forks: the
/// last generation is all tip and the one before it living, in lengths as 1 to 1.2.
const PRUNED_TIP: f64 = 0.45;

/// How bright a branch standing for its lost forks is against them: its few flat sides
/// catch less of the sun than their many round ones, by a tenth, measured.
const PRUNED_TONE: f64 = 1.1;

/// The rock under the colony: radius and height in metres, and how lumpy it is.
const BASE: (f64, f64, f64) = (0.3, 0.1, 0.25);

/// Sets a branching coral's draws apart from every other prop's. Any fixed number
/// serves.
const SALT: i32 = 811;

/// One straight piece of branch.
#[derive(Debug, Clone, Copy)]
struct Piece {
  /// Where it starts.
  from: Vec3,
  /// Where it ends.
  to: Vec3,
  /// Its radius where it starts, in metres.
  radius: f64,
  /// How many forks lie beyond it: none for a tip.
  beyond: usize,
}

/// Grows a branch from `from` along `toward` and everything that forks from it.
fn grow(
  pieces: &mut Vec<Piece>,
  dice: &mut Dice,
  from: Vec3,
  toward: Vec3,
  size: (f64, f64),
  beyond: usize,
) {
  let to = from + toward * size.0;

  pieces.push(Piece {
    from,
    to,
    radius: size.1,
    beyond,
  });

  if beyond == 0 {
    return;
  }

  let branches = if dice.below(THIRD_IN) == 0 { 3 } else { 2 };
  let axis = toward.cross(dice.direction()).unit_or(toward.any_square());

  for branch in 0..branches {
    // The branches of a fork leave to opposite sides of the one that carries them.
    let side = toward.turned_about(
      axis.turned_about(
        toward,
        std::f64::consts::TAU * real(branch) / real(branches),
      ),
      dice.between(FORK_ANGLE.0, FORK_ANGLE.1),
    );
    let lit = (side + Vec3::Y * UPWARD).unit_or(side);
    let shrink = dice.between(SHORTER * SHORTER, 1.0);

    grow(
      pieces,
      dice,
      to,
      lit,
      (size.0 * SHORTER * shrink, size.1 * THINNER),
      beyond - 1,
    );
  }
}

/// A staghorn coral: main branches rising from a rock, each forking into two or three
/// again and again toward the light, tapering, knobbly with corallites, paler at the
/// tips.
pub(super) fn coral_branch(prop: &Prop, detail: Detail) -> Model {
  let mut dice = Dice::new(prop.seed(), SALT);
  let mut parts = Parts::new();
  let mut pieces = Vec::new();
  let mains = MAINS.0 + dice.below(MAINS.1 - MAINS.0 + 1);
  let start = dice.angle();

  for main in 0..mains {
    let turn = start + std::f64::consts::TAU * (real(main) + dice.unit()) / real(mains);
    let lean = dice.between(MAIN_LEAN.0, MAIN_LEAN.1);
    let toward = Vec3::Y * lean.cos() + Vec3::Z.turned_y(turn) * lean.sin();

    grow(
      &mut pieces,
      &mut dice,
      Vec3::Z.turned_y(turn) * (BASE.0 * FOOT_SPREAD),
      toward,
      FIRST,
      FORKS,
    );
  }

  if detail.lod == Lod::Horizon {
    // On the horizon the thicket is one lump of its colour, as big as its branches reach.
    let reach = pieces.iter().fold(Vec3::ZERO, |most, piece| {
      Vec3::new(
        most.x.max(piece.to.x.abs()),
        most.y.max(piece.to.y),
        most.z.max(piece.to.z.abs()),
      )
    });
    let hull = lump(1.0, 0, 0.0, prop.seed()).placed(
      &Frame::IDENTITY
        .scaled(Vec3::new(reach.x, reach.y / 2.0, reach.z) * HULL_FILL)
        .moved(Vec3::Y * (reach.y / 2.0)),
    );

    parts.solid(
      hull,
      Paint::linear(mixed(PINK, TIP, PRUNED_TIP * HULL_FILL), Surface::Stone).shaded(UNDERSIDE),
      Shading::Round,
      false,
    );

    return parts
      .grown_to(SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD));
  }

  let pruned = PRUNED.get(rung(detail)).copied().unwrap_or(0);
  let living = Paint::new(PINK, Surface::Stone).shaded(UNDERSIDE);
  let pale = Paint::new(TIP, Surface::Stone);
  // A branch standing for its lost forks takes the colour they and their pale tips
  // blur to.
  let blurred = Paint::linear(mixed(PINK, TIP, PRUNED_TIP), Surface::Stone)
    .toned(PRUNED_TONE)
    .shaded(UNDERSIDE);
  let sides = detail.sides(SIDES);
  let mut nubs = Dice::new(prop.seed(), SALT + 1);

  for piece in pieces.iter().filter(|piece| piece.beyond >= pruned) {
    let last = piece.beyond == pruned;
    let along = (piece.to - piece.from).unit_or(Vec3::Y);
    let length = (piece.to - piece.from).length();
    // A branch that has lost its forks reaches as far as they did.
    let reach = if last && pruned > 0 {
      length * (1.0 + SHORTER * PRUNED_REACH)
    } else {
      length
    };
    let thick = if last {
      piece.radius * PRUNED_SWELL.powi(i32::try_from(pruned).unwrap_or(0))
    } else {
      piece.radius
    };
    let end = piece.from + along * reach;
    let path = if detail.lod != Lod::Near {
      // Farther off a piece is one straight taper.
      vec![(piece.from, thick), (end, thick * THINNER)]
    } else if last {
      // A tip is blunt: it narrows a little and is rounded off.
      vec![
        (piece.from, thick),
        (piece.from + along * (reach - thick), thick * THINNER),
        (end, thick * TIP_BLUNT),
      ]
    } else {
      vec![
        (piece.from, thick),
        (piece.from.lerp(end, HALFWAY), thick * (1.0 + THINNER) / 2.0),
        (end + along * (thick * THINNER), thick * THINNER),
      ]
    };
    let skin = tube(&path, sides);
    let skin = if detail.lod == Lod::Near {
      skin.roughened(piece.from.lerp(end, HALFWAY), KNOBBLY, prop.seed())
    } else {
      skin
    };

    // Only a true tip is pale: a branch standing in for its lost forks is mostly living.
    let tip = last && pruned == 0;

    let paint = if tip {
      pale
    } else if last {
      blurred
    } else {
      living
    };

    parts.solid(skin, paint, Shading::Round, false);

    if detail.lod != Lod::Near {
      continue;
    }

    let coarser = detail.coarsening() * detail.coarsening();

    for _ in 0..nearest(length * NUBS_PER_METRE * detail.quality / coarser) {
      let share = nubs.unit();
      let out = along.cross(nubs.direction()).unit_or(along.any_square());
      let radius = piece.radius * (1.0 - (1.0 - THINNER) * share);
      let foot = piece.from + along * (length * share) + out * (radius * NUB_SUNK);
      // A corallite points out of the branch and a little toward its tip.
      let facing = (out + along * NUB_FORWARD).unit_or(out);

      parts.solid(
        cone(NUB.0, NUB.1, NUB_SIDES).placed(&Frame::along(facing, foot)),
        if tip { pale } else { living },
        Shading::Soft,
        false,
      );
    }
  }

  let rock = lump(1.0, detail.cuts(BASE_CUTS), BASE.2, prop.seed())
    .placed(&Frame::IDENTITY.scaled(Vec3::new(BASE.0, BASE.1, BASE.0)));

  parts.solid(
    rock,
    Paint::new(ROCK, Surface::Stone).shaded(UNDERSIDE),
    Shading::Round,
    false,
  );
  parts.grown_to(SIZE.reference_height * dice.between(1.0 - HEIGHT_SPREAD, 1.0 + HEIGHT_SPREAD))
}

/// How far from the middle of the rock the main branches leave it, as a share of its
/// radius.
const FOOT_SPREAD: f64 = 0.3;

/// How much darker the underside is than the top.
const UNDERSIDE: f64 = 0.3;

/// How far past its own end a branch that has lost its forks is drawn, as a share of
/// the length of the first branch it carried: the two generations left off reach
/// 1 + [`SHORTER`] of that along their own lines and about two thirds of it along this
/// one.
const PRUNED_REACH: f64 = 1.2;

/// Radius of a tip's rounded end, as a share of the branch's.
const TIP_BLUNT: f64 = 0.45;

/// The share of the way along a piece of branch at which its middle lies.
const HALFWAY: f64 = 0.5;

/// How far below a branch's skin a corallite's foot starts, as a share of the radius
/// there, so no gap shows under it on the knobbly skin.
const NUB_SUNK: f64 = 0.8;

/// How far a corallite leans toward its branch's tip, as a share.
const NUB_FORWARD: f64 = 0.5;

/// Sides of a corallite.
const NUB_SIDES: usize = 3;

/// How many times the rock's ball is cut up close.
const BASE_CUTS: u32 = 2;

/// How much one coral's height differs from another's, as a share either way.
const HEIGHT_SPREAD: f64 = 0.08;

/// The size of the lump a thicket is on the horizon, as a share of the box its branches
/// reach: a thicket fills the middle of its box and thins toward the corners.
const HULL_FILL: f64 = 0.65;
