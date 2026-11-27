//! The statue's drapery over its robe: the mantle that hangs from its shoulders down
//! its back, and the girdle at its waist.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::real;

use crate::landmark::kit::{Kit, Section, loft};

/// The mantle from its hem up to where it lies over the shoulders: for each section
/// its height, how far behind the figure's middle it hangs, half its width and half
/// its depth, in metres. A cloak of a heavy wool is pinned at the shoulders, lies over
/// them, and falls behind to a hand above the ground, widening as it falls so that
/// its edges show beside the robe from the front.
const MANTLE: [(f64, f64, f64, f64); 8] = [
  (0.09, 0.17, 0.37, 0.12),
  (0.4, 0.15, 0.345, 0.12),
  (0.8, 0.13, 0.32, 0.12),
  (1.15, 0.1, 0.295, 0.12),
  (1.4, 0.06, 0.285, 0.14),
  (1.5, 0.03, 0.265, 0.14),
  (1.56, 0.02, 0.2, 0.12),
  (1.6, 0.02, 0.11, 0.08),
];

/// How deep the mantle's folds are, as a share of its radius at the hem, and how many
/// go round it: heavy cloth falls in few, deep folds.
const MANTLE_FOLDS: (f64, f64) = (0.12, 9.0);

/// How many sides the mantle has up close.
const MANTLE_SIDES: usize = 36;

/// The girdle: its height at the waist, half its own width up and down, and how much
/// wider than the robe under it, as a share: a cord or a belt drawn in over the cloth.
const GIRDLE: (f64, f64, f64) = (1.14, 0.022, 1.06);

/// The robe at the girdle: how far east its middle is, half its width and half its
/// depth, in metres (the body's section there in `statue_figure`).
const WAIST_SECTION: (f64, f64, f64) = (-0.02, 0.16, 0.125);

/// How many sides the girdle has up close.
const GIRDLE_SIDES: usize = 24;

/// Adds the mantle and the girdle to the figure standing at the origin of the kit's
/// current space and facing south.
pub(super) fn drapery(kit: &mut Kit, stone: &Paint) {
  let sections: Vec<Section> = MANTLE
    .iter()
    .map(|&(up, back, across, deep)| Section::level(Vec3::new(0.0, up, -back), across, deep, 0.0))
    .collect();
  let last = real(MANTLE.len() - 1);
  let close = kit.is_close();
  let mantle = loft(
    &sections,
    kit.sides(MANTLE_SIDES).max(6),
    |section, angle| {
      if !close {
        return 1.0;
      }

      // The folds run from the shoulders, where the cloth lies flat, deepening to the
      // hem; they are sharp ridges between broad hollows.
      let low = 1.0 - real(section) / last;
      let wave = (MANTLE_FOLDS.1 * angle).cos();

      1.0 + MANTLE_FOLDS.0 * low * wave.signum() * wave.abs().sqrt()
    },
  );

  kit.add(&mantle, stone, Shading::Round);

  if !kit.shows(GIRDLE.1 * 2.0) {
    return;
  }

  let (east, across, deep) = WAIST_SECTION;
  let (height, half, wider) = GIRDLE;
  let girdle: Vec<Section> = [-half, 0.0, half]
    .iter()
    .enumerate()
    .map(|(number, &up)| {
      // The middle ring stands out, the two edges lie on the robe.
      let swell = if number == 1 { wider * wider } else { wider };

      Section::level(
        Vec3::new(east, height + up, 0.0),
        across * swell,
        deep * swell,
        0.0,
      )
    })
    .collect();

  kit.add(
    &loft(&girdle, kit.sides(GIRDLE_SIDES).max(6), |_, _| 1.0),
    stone,
    Shading::Soft,
  );
}
