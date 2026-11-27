//! A wattle hurdle fence: panels of split hazel woven round upright stakes, lashed to
//! driven posts.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::{Paint, Shading, Surface};
use crate::model::{Collider, Model};
use crate::number::{nearest, real, whole};
use crate::shape::tube;

use crate::landmark::kit::{Chance, Kit, THIN_SIDES};
use crate::landmark::palette::{POST_BROWN, RAIL_BROWN};

/// Length of one hurdle, in metres: 6 ft, what one man carries on a stake over his
/// shoulder.
const PANEL: f64 = 1.83;

/// Height of a hurdle, in metres: 3 ft 6 in, a sheep hurdle.
const HEIGHT: f64 = 1.07;

/// How many upright stakes (zales) a hurdle is woven round: nine or ten.
const ZALES: usize = 9;

/// Radius of a zale and of a woven rod, in metres.
const ROD: (f64, f64) = (0.016, 0.012);

/// How many rods are woven up the hurdle: the weave is beaten down tight, so one lies
/// on the next.
const WEAVERS: usize = 34;

/// How far the weave leaves the ground clear, in metres, and how far the zales stand
/// above it.
const CLEAR: (f64, f64) = (0.08, 0.06);

/// Radius of the driven posts the hurdles are tied to, in metres, and how far they
/// stand above the hurdles.
const POST: (f64, f64) = (0.035, 0.28);

/// How many sides a woven rod has up close: split hazel, drawn square-ish.
const WEAVER_SIDES: usize = 4;

/// Seed of the weave's colours. Any fixed number serves.
const SEED: u32 = 7_501;

/// How thick the weave is, in metres: on average, a zale and one rod each side of it.
pub(super) const THICK: f64 = ROD.0 * 2.0 + ROD.1 * 1.5;

/// Adds a run of hurdles `length` metres long and `height` metres high along the x of
/// the kit's current space, centred on its origin.
pub(super) fn run(kit: &mut Kit, length: f64, height: f64) {
  let thick = THICK;
  let weavers = nearest(real(WEAVERS) * height / HEIGHT).max(1);
  let hazel = Paint::new(RAIL_BROWN, Surface::Wood);
  let post = Paint::new(POST_BROWN, Surface::Wood);
  let panels = whole((length / PANEL).round()).max(1);
  let panel = length / real(panels);
  let mut chance = Chance::new(SEED, 0);

  if kit.is_horizon() {
    kit.boxed([length, height - CLEAR.0, thick], Vec3::Y * CLEAR.0, &hazel);

    return;
  }

  for at in 0..=panels {
    let x = (length - 2.0 * POST.0) * (real(at) / real(panels) - 0.5);

    kit.rod(
      (Vec3::new(x, 0.0, thick), POST.0),
      (Vec3::new(x, height + POST.1, thick), POST.0 * 0.8),
      THIN_SIDES,
      &post,
    );
  }

  for number in 0..panels {
    let left = real(number) * panel - length / 2.0;
    let zale_at = |zale: usize| left + panel * (real(zale) + 0.5) / real(ZALES);

    if !kit.is_near() {
      // The weave as one board, its top a round rod as the topmost weaver is: a flat
      // top would catch the light as no rod does.
      let top = height - CLEAR.1 - thick / 2.0;

      kit.boxed(
        [panel - ROD.0, top - CLEAR.0, thick],
        Vec3::new(left + panel / 2.0, CLEAR.0, 0.0),
        &hazel,
      );
      // Cut as the weavers are, so that it is turned to the sky as they are.
      kit.add(
        &tube(
          &[
            (Vec3::new(left + ROD.0 / 2.0, top, 0.0), thick / 2.0),
            (Vec3::new(left + panel - ROD.0 / 2.0, top, 0.0), thick / 2.0),
          ],
          WEAVER_SIDES,
        ),
        &hazel.along(Vec3::X),
        Shading::Soft,
      );

      continue;
    }

    for zale in 0..ZALES {
      kit.rod(
        (Vec3::new(zale_at(zale), 0.0, 0.0), ROD.0),
        (Vec3::new(zale_at(zale), height, 0.0), ROD.0 * 0.8),
        THIN_SIDES,
        &post,
      );
    }

    let rise = (height - CLEAR.0 - CLEAR.1) / real(weavers);

    for weaver in 0..weavers {
      let y = CLEAR.0 + rise * (real(weaver) + 0.5);
      // Each rod passes before one zale and behind the next, the other way from the
      // rod below it.
      let side = |zale: usize| {
        if (zale + weaver).is_multiple_of(2) {
          1.0
        } else {
          -1.0
        }
      };
      let mut path = vec![(Vec3::new(left + ROD.1, y, 0.0), ROD.1)];

      for zale in 0..ZALES {
        path.push((
          Vec3::new(zale_at(zale), y, side(zale) * (ROD.0 + ROD.1)),
          ROD.1,
        ));
      }

      path.push((Vec3::new(left + panel - ROD.1, y, 0.0), ROD.1));
      kit.add(
        &tube(&path, kit.sides(WEAVER_SIDES).max(WEAVER_SIDES)),
        &hazel.toned(chance.tone(0.2)),
        Shading::Soft,
      );
    }
  }
}

/// Builds a hurdle fence `length` metres long, running along x.
pub(super) fn build(length: f64, detail: Detail) -> Model {
  let mut kit = Kit::new(detail);

  kit.collide(Collider::rect(0.0, 0.0, length / 2.0, THICK, HEIGHT));
  run(&mut kit, length, HEIGHT);
  kit.finish()
}
