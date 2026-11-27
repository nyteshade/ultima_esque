//! A tree's skeleton in bark.

use std::f64::consts::{PI, TAU};

use super::bark::Bark;
use super::bark_tube::{Spot, add_stem, resampled};
use super::foot::Foot;
use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Mesh, Paint};
use crate::number::{nearest, real};
use crate::prop::tree::limb::Limb;

/// How far below the ground a trunk and its roots go, in metres, so that no daylight
/// shows under a tree standing on a slope: a 20° slope falls 0.35 m across a trunk and
/// its roots two metres wide.
pub(in crate::prop::tree) const SUNK: f64 = 0.35;

/// Width of one flat side of a smooth-barked limb up close, in metres: a limb is given
/// as many sides as it takes for none to be wider. The lowest limbs are 3 m from the
/// eye, where 5 cm is one degree: a facet that narrow reads as round.
const SIDE_WIDTH: f64 = 0.05;

/// The most sides a smooth limb is given: past this it has ridges, and those set its
/// sides.
const MOST_SMOOTH_SIDES: usize = 10;

/// The most sides a stem is given, as it would be up close, once it is too far off for
/// its ridges to show: a trunk is then twelve-sided at the middle distance and six-sided
/// from far off.
const MOST_ROUND_SIDES: usize = 24;

/// A limb thinner than this at its foot, as a radius in metres, is a twig: 2 cm, the
/// growth of the last ten years or so.
const TWIG_RADIUS: f64 = 0.02;

/// A limb is skinned in pieces, a new one wherever it has thinned to this share of the
/// radius its piece began with, so that a twig is not given its trunk's sides.
const PIECE_THINS_TO: f64 = 0.6;

/// How far apart the stations of a ridged stem are, in metres: a furrow's depth
/// changes about every two hands' breadth, which is what makes ridges break and rejoin.
const RIDGE_STATION: f64 = 0.25;

/// How many stations the flare of a trunk's foot is drawn with for each of the heights
/// it falls to 1/e over: enough for its curve to read as one.
const FLARE_STATIONS: f64 = 4.0;

/// How far up the flare's own stations go, as a multiple of the height it falls to 1/e
/// over: at three it is down to a twentieth and all but gone.
const FLARE_REACH: f64 = 3.0;

/// A root's radius where it leaves the foot, as a share of the trunk's.
const ROOT_SHARE: f64 = 0.22;

/// The course of a surface root from the foot outward, as (share of its run, height of
/// its middle as a multiple of its starting radius, share of its starting radius): it
/// leaves the crest of its lobe half buried, snakes along the ground and dives.
const ROOT_COURSE: [(f64, f64, f64); 5] = [
  (0.0, 0.6, 1.0),
  (0.25, 0.2, 0.85),
  (0.5, 0.0, 0.6),
  (0.8, -0.6, 0.35),
  (1.0, -3.0, 0.0),
];

/// How far a root swings from side to side of its line, as a share of its run.
const ROOT_SWING: f64 = 0.12;

/// Sides a root has up close.
const ROOT_SIDES: usize = 10;

/// A trunk is drawn at every level of detail down to where it has thinned to this share
/// of its radius at the ground: the bole, which is what a tree is known by from afar.
const BOLE_SHARE: f64 = 0.6;

/// How far past a break a splinter's point stands and how far to one side, as
/// multiples of the limb's radius at the break.
const SPLINTER: (f64, f64) = (2.5, 0.7);

/// How far the corners of a stem of `sides` flat sides must stand out for the stem to
/// be, seen from all round, as wide as the round stem it stands for: a polygon's mean
/// width is (n / pi) sin(pi / n) of the circle its corners lie on, so a three-sided
/// stem is a fifth wider at its corners and a twelve-sided one a hundredth.
pub(in crate::prop::tree) fn full_width(sides: usize) -> f64 {
  let half_turn = PI / real(sides.max(3));

  half_turn / half_turn.sin()
}

/// What a skeleton is skinned with.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::prop::tree) struct Skin<'a> {
  /// The bark's relief.
  pub(in crate::prop::tree) bark: &'a Bark,
  /// The trunk's foot.
  pub(in crate::prop::tree) foot: &'a Foot,
  /// How far a surface root runs, as a multiple of the trunk's radius; 0 for none.
  pub(in crate::prop::tree) root_run: f64,
  /// The bark's paint.
  pub(in crate::prop::tree) paint: &'a Paint,
  /// For a dead tree, the radius in metres below which every limb has broken off: the
  /// limbs then end in splintered stubs, and are drawn at every level of detail down
  /// to that thickness, since they are all the tree has.
  pub(in crate::prop::tree) broken: Option<f64>,
}

/// How many sides a stem of `radius` metres has up close: its ridges', or enough that
/// no side is wider than [`SIDE_WIDTH`].
fn near_sides(bark: &Bark, radius: f64, detail: Detail) -> usize {
  let smooth = nearest(TAU * radius / SIDE_WIDTH);

  if detail.is_near() {
    bark
      .sides(radius)
      .unwrap_or_else(|| smooth.min(MOST_SMOOTH_SIDES))
  } else {
    // From farther off no ridge shows, and a trunk is cut as a round thing its size.
    smooth.min(MOST_ROUND_SIDES)
  }
}

/// Adds every limb to `mesh` as closed tubes of bark, leaving out whatever is too thin
/// to show at this level of detail and any limb every point of which is `hidden` (inside
/// the crown's shade). The trunk (the first limb) is given its flaring
/// foot and its roots.
pub(in crate::prop::tree) fn add_skin(
  mesh: &mut Mesh,
  limbs: &[Limb],
  skin: &Skin<'_>,
  detail: Detail,
  hidden: impl Fn(Vec3) -> bool,
) {
  for limb in limbs {
    let trunk = limb.order == 0;

    if !trunk && limb.path.iter().all(|&(at, _)| hidden(at)) {
      continue;
    }

    // A coarser level keeps fewer of a limb's joints, as it keeps fewer of its sides.
    // (A dead tree's few limbs keep every joint: thinned, a short stub would lose the
    // joint it broke at.)
    let joints = if skin.broken.is_some() {
      limb.path.clone()
    } else {
      // A twig bends by less than its own width from one joint to the next: it is
      // drawn with half its joints.
      let spans = limb.path.len().saturating_sub(1);
      let twig = limb.path[0].1 < TWIG_RADIUS;

      limb.thinned(detail.bands(if twig { spans.div_ceil(2) } else { spans }))
    };
    let shown: Vec<(Vec3, f64)> = joints
      .iter()
      .copied()
      .take_while(|&(_, radius)| {
        // The bole itself is the last thing a tree loses with distance.
        let bole = trunk && radius >= limb.path[0].1 * BOLE_SHARE;

        match skin.broken {
          Some(least) => radius >= least,
          None => radius > 0.0 && (bole || detail.shows(radius * 2.0)),
        }
      })
      .collect();
    let mut path = shown.clone();

    match (skin.broken, shown.last(), joints.get(shown.len())) {
      // A broken limb ends in a splinter: a point a little past the break and off to
      // one side of it, as wood tears along its grain.
      (Some(_), Some(&(last, radius)), Some(&(next, _))) => {
        let grain = (next - last).unit_or(Vec3::Y);

        path.push((
          last + grain * (radius * SPLINTER.0) + grain.any_square() * (radius * SPLINTER.1),
          0.0,
        ));
      }
      // A limb cut short where it grows too thin to see still ends in a point.
      (None, _, Some(&(at, _))) => path.push((at, 0.0)),
      _ => {}
    }

    if trunk {
      path = with_foot(&limb.path, path, skin.foot, detail);
    }

    if path.len() < 2 {
      continue;
    }

    let mut from = 0;

    while from + 1 < path.len() {
      let start = path[from].1;
      let to = (from + 1..path.len())
        .find(|&at| path[at].1 < start * PIECE_THINS_TO)
        .unwrap_or(path.len() - 1);
      let near = near_sides(skin.bark, start, detail);
      // Ridges come in pairs of sides: an odd count would leave one ridge double.
      let ridged = skin.bark.sides(start).is_some() && detail.is_near();
      let sides = if ridged {
        detail.sides(near).next_multiple_of(2)
      } else {
        detail.sides(near)
      };
      let piece = if ridged {
        resampled(&path[from..=to], RIDGE_STATION / detail.quality.sqrt())
      } else {
        path[from..=to].to_vec()
      };
      add_stem(
        mesh,
        &piece,
        sides,
        Vec3::X,
        |spot: &Spot| {
          let foot = if trunk {
            skin.foot.stands_cut(spot.angle, spot.at.y, sides)
          } else {
            1.0
          };

          foot * skin.bark.relief(spot, sides) * full_width(sides)
        },
        skin.paint,
      );

      from = to;
    }

    // A surface root is a long low thing: it stays in the picture, as a line, for as
    // long as its run shows, though it is thinner than that well before. Left out
    // sooner, a stump loses half of what it covers seen from above.
    if trunk && detail.shows(limb.path[0].1 * skin.root_run) {
      add_roots(mesh, limb.path[0].1, skin, detail);
    }
  }
}

/// A trunk's path with the stations its foot needs: one below the ground and enough up
/// the flare for it to curve. `path` is the trunk as far as it shows; `whole` the trunk
/// as grown, which the flare's stations are read from.
fn with_foot(
  whole: &[(Vec3, f64)],
  path: Vec<(Vec3, f64)>,
  foot: &Foot,
  detail: Detail,
) -> Vec<(Vec3, f64)> {
  let Some(&(base, radius)) = whole.first() else {
    return path;
  };
  let Some(&(head, head_radius)) = whole.last() else {
    return path;
  };
  // A stump is shorter than its own flare: the flare's stations stop at its top.
  let top = (foot.height * FLARE_REACH).min(head.y);
  let stations = detail.bands(nearest(FLARE_REACH * FLARE_STATIONS));
  let mut footed = vec![(base - Vec3::Y * SUNK, radius)];

  for station in 0..stations {
    let height = top * real(station) / real(stations);
    // The trunk's own line at this height, between the joints either side of it.
    let at =
      whole
        .windows(2)
        .find(|pair| pair[1].0.y > height)
        .map_or(base + Vec3::Y * height, |pair| {
          let span = (pair[1].0.y - pair[0].0.y).max(f64::MIN_POSITIVE);

          pair[0].0.lerp(pair[1].0, (height - pair[0].0.y) / span)
        });

    footed.push((at, radius));
  }

  let above: Vec<(Vec3, f64)> = path.into_iter().filter(|&(at, _)| at.y > top).collect();

  if above.is_empty() {
    footed.push((head, head_radius));
  }

  footed.extend(above);
  footed
}

/// Adds the surface roots: one from the crest of each lobe of the foot.
fn add_roots(mesh: &mut Mesh, radius: f64, skin: &Skin<'_>, detail: Detail) {
  if skin.root_run <= 0.0 {
    return;
  }

  let sides = detail.sides(ROOT_SIDES);

  for lobe in 0..skin.foot.lobes {
    let angle = skin.foot.crest(lobe);
    // The same directions `add_stem` counts its angles in for an upright stem.
    let out = Vec3::new(angle.cos(), 0.0, angle.sin());
    let aside = Vec3::new(-angle.sin(), 0.0, angle.cos());
    let thick = radius * ROOT_SHARE;
    let crest = radius * (1.0 + skin.foot.swell + skin.foot.lobe_reach) - thick;
    let run = radius * skin.root_run;
    let path: Vec<(Vec3, f64)> = ROOT_COURSE
      .iter()
      .enumerate()
      .map(|(at, &(along, height, girth))| {
        let swing = if at % 2 == 1 { ROOT_SWING } else { -ROOT_SWING } * along * run;

        (
          out * (crest + run * along) + aside * swing + Vec3::Y * (thick * height).max(-SUNK),
          thick * girth,
        )
      })
      .collect();

    add_stem(
      mesh,
      &path,
      sides,
      Vec3::Y,
      |_| full_width(sides),
      skin.paint,
    );
  }
}

/// Sides the bole has on the horizon: the fewest that enclose a volume.
const HORIZON_SIDES: usize = 3;

/// Adds the trunk alone, as one plain tapering stem from below the ground to `top`
/// metres up (inside the crown), along its thickest stem where it has divided: all of
/// a tree's wood that is left on the horizon.
pub(in crate::prop::tree) fn add_bole(mesh: &mut Mesh, limbs: &[Limb], top: f64, paint: &Paint) {
  let Some(trunk) = limbs.first() else {
    return;
  };
  let Some(&(foot, radius)) = trunk.path.first() else {
    return;
  };
  let Some(&(head, thin)) = trunk
    .path
    .iter()
    .find(|station| station.0.y >= top)
    .or(trunk.path.last())
  else {
    return;
  };
  let path = [(foot - Vec3::Y * SUNK, radius), (head, thin)];

  add_stem(
    mesh,
    &path,
    HORIZON_SIDES,
    Vec3::X,
    |_| full_width(HORIZON_SIDES),
    paint,
  );
}

/// How much larger a ball cut `cuts` times must be for it to cover, seen from all
/// round, what the round ball it stands for covers. A solid's mean outline is a
/// quarter of its surface (Cauchy), and an icosahedron has 0.76 of its ball's surface,
/// one cut once 0.93, twice 0.98: the ball is made larger by the root of that.
pub(in crate::prop::tree) fn full_ball(cuts: u32) -> f64 {
  match cuts {
    0 => 1.0 / 0.762_f64.sqrt(),
    1 => 1.0 / 0.933_f64.sqrt(),
    2 => 1.0 / 0.983_f64.sqrt(),
    _ => 1.0,
  }
}
