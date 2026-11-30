//! Masonry: walls and rings laid stone by stone in courses.

use crate::math::Vec3;
use crate::mesh::{Paint, Shading};
use crate::number::{nearest, real, whole};
use crate::shape::{Station, sweep};

use super::chance::Chance;
use super::hewn::hewn_cells;
use super::kit::Kit;

/// Width of a joint between two stones, in metres: a finger's width of weathered-out
/// mortar, as in rubble and rough ashlar.
const JOINT: f64 = 0.018;

/// How far the mortar lies back from the faces of the stones, in metres.
const JOINT_DEPTH: f64 = 0.025;

/// The size the face of a stone is cut to up close, in metres: a punch leaves hollows
/// a few fingers apart.
const FACE_GRAIN: f64 = 0.1;

/// How far a stone's hammer-dressed face is rough, in metres.
const FACE_DEPTH: f64 = 0.006;

/// How far one stone may stand prouder of the wall's face than another, in metres:
/// hammer-dressed work is true to about a centimetre.
const PROUD: f64 = 0.012;

/// How far a stone's length may differ from the even share, as a share of it: a mason
/// uses the stones as they come.
const LENGTH_WANDER: f64 = 0.3;

/// How far one stone differs in brightness from the next, as a share.
const STONE_TONE: f64 = 0.14;

/// How much darker the mortar in the joints is than the stones, as a factor: joints
/// are in shadow and hold dirt and moss.
const MORTAR_TONE: f64 = 0.55;

/// How much darker a wall built as one mass is painted than its stones are, as a
/// factor: the shadowed joints, about a tenth of the face, averaged into the colour.
const MASS_TONE: f64 = 0.93;

/// A stretch of coursed stonework, described unrolled: it runs from 0 to `length` along
/// x, from `base` to `base + height` up, and is `thickness` through, centred on z = 0.
/// The builder bends it into place: straight for a wall, round for a well.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Coursing {
  /// How far it runs, in metres.
  pub(crate) length: f64,
  /// Height of its underside, in metres.
  pub(crate) base: f64,
  /// How tall it is, in metres.
  pub(crate) height: f64,
  /// How thick it is through, in metres.
  pub(crate) thickness: f64,
  /// Height of one course, about, in metres.
  pub(crate) course: f64,
  /// Length of one stone, about, in metres.
  pub(crate) stone: f64,
  /// True where the far end meets the near one: a ring.
  pub(crate) loops: bool,
  /// How many straight pieces the run is cut into up close where it is built as one
  /// mass: one for a straight wall, the sides of the round for a ring.
  pub(crate) segments: usize,
}

impl Coursing {
  /// The placement that bends a run into a ring of `radius` metres to the middle of its
  /// thickness, about the vertical axis: the run's +z face is the outside.
  pub(crate) fn round(radius: f64) -> impl Fn(Vec3) -> Vec3 {
    move |point| {
      let angle = -point.x / radius;

      Vec3::new(
        (radius + point.z) * angle.cos(),
        point.y,
        (radius + point.z) * angle.sin(),
      )
    }
  }
}

impl Kit {
  /// Adds coursed stonework, bent into place by `place` (which must turn and bend but
  /// not mirror). Up close every stone is its own block, proud of dark joints, laid to
  /// break bond; from farther off it is one mass of the same size.
  pub(crate) fn coursed(
    &mut self,
    wall: &Coursing,
    place: impl Fn(Vec3) -> Vec3,
    paint: &Paint,
    seed: u32,
  ) {
    let near = self.is_near();
    let back = if near { JOINT_DEPTH } else { 0.0 };
    let pieces = if wall.loops {
      self.sides(wall.segments).max(wall.segments.min(LEAST_RING))
    } else {
      self.bands(wall.segments)
    };
    // A ring is built unrolled like any other run and its two ends bent round to
    // meet: carried as a loop while still straight, its last piece would run backward.
    // Up close the mortar lies back from every face of the stones: the wall's two
    // sides, its top and bed, and (where it does not close into a ring) its ends.
    let ends = if wall.loops { 0.0 } else { back };
    let stations: Vec<Station> = (0..=pieces)
      .map(|stop| Station {
        at: Vec3::new(
          ends + (wall.length - 2.0 * ends) * real(stop) / real(pieces),
          wall.base + wall.height / 2.0,
          0.0,
        ),
        scale: 1.0,
      })
      .collect();
    let (half, tall) = (wall.thickness / 2.0 - back, wall.height / 2.0 - back);
    let core = sweep(
      &[(-half, -tall), (half, -tall), (half, tall), (-half, tall)],
      &stations,
      Vec3::Y,
      false,
    )
    .bent(&place);

    if !near {
      self.add(&core, &paint.toned(MASS_TONE), Shading::Soft);

      return;
    }

    // Up close each stone has its own real joints round it, so the stones and the mortar
    // between take the grain of stone in one piece: a coursed grain would paint a second
    // set of joints across them, out of line with their own.
    let paint = &paint.laid();

    self.add(&core, &paint.toned(MORTAR_TONE), Shading::Soft);

    // On the coarser rung the stones are drawn larger, so that there are half as many.
    let larger = self.coarser().sqrt();
    let courses = nearest(wall.height / (wall.course * larger)).max(1);
    let rise = wall.height / real(courses);
    let stones =
      nearest(wall.length / (wall.stone * larger)).max(if wall.loops { LEAST_RING } else { 1 });
    let share = wall.length / real(stones);
    let mut chance = Chance::new(seed, 0);

    for course in 0..courses {
      // Alternate courses start half a stone along, so no joint stands over another.
      let shift = if course % 2 == 1 { share / 2.0 } else { 0.0 };
      let joints: Vec<f64> = (0..=stones)
        .map(|joint| shift + real(joint) * share + chance.about(LENGTH_WANDER / 2.0) * share)
        .collect();

      for (number, pair) in joints.windows(2).enumerate() {
        let (mut from, mut to) = (pair[0], pair[1]);

        if !wall.loops {
          // A run's end stones are laid to its very ends, whatever the wander of the
          // joints: a wall's end is closed by stone, not by the mortar of its core.
          (from, to) = (from.max(0.0), to.min(wall.length));

          if number == 0 && shift == 0.0 {
            from = 0.0;
          }

          if number + 2 == joints.len() {
            to = wall.length;
          }
        }

        if to - from < JOINT * 2.0 {
          continue;
        }

        self.stone(
          wall,
          (from, to),
          (wall.base + real(course) * rise, rise),
          &place,
          &paint.toned(stone_tone(course + number + 1, &mut chance)),
          &mut chance,
        );
      }

      if !wall.loops && shift > 0.0 {
        // The half stone that starts an offset course.
        let end = joints.first().copied().unwrap_or(shift).max(JOINT * 2.0);

        self.stone(
          wall,
          (0.0, end),
          (wall.base + real(course) * rise, rise),
          &place,
          &paint.toned(stone_tone(course, &mut chance)),
          &mut chance,
        );
      }
    }
  }

  /// Adds one stone of a course, painted `paint`: from `span.0` to `span.1` along the
  /// run, from the course's foot `course.0` metres up, `course.1` tall.
  fn stone(
    &mut self,
    wall: &Coursing,
    span: (f64, f64),
    (foot, rise): (f64, f64),
    place: &impl Fn(Vec3) -> Vec3,
    paint: &Paint,
    chance: &mut Chance,
  ) {
    let length = (span.1 - span.0 - JOINT).max(JOINT);
    let depth = wall.thickness - chance.unit() * PROUD;
    let middle = Vec3::new((span.0 + span.1) / 2.0, foot + JOINT / 2.0, 0.0);
    let cut = |side: f64| whole((side / self.grain(FACE_GRAIN)).ceil());
    let shape = hewn_cells(
      [length, rise - JOINT, depth],
      [cut(length), cut(rise), 1],
      FACE_DEPTH,
      chance.seed(),
    )
    .moved(middle)
    .bent(place);

    self.add(&shape, paint, Shading::Soft);
  }
}

/// How many bands the stones' brightness is drawn from in turn: a dark, a middling and
/// a light stone, each from its own third of the range.
const TONE_BANDS: usize = 3;

/// The brightness of stone number `stratum` (counted along its course from the course
/// it is in, so that both a course and the column of stones at a wall's end go
/// through the bands in turn), as a factor. Drawn at random within its band, so that
/// no two lie alike but every run of three averages the stone's own colour: the end of
/// a wall, where one stone of each course shows, is then no darker or lighter at one
/// level than at the next for the luck of a few draws.
fn stone_tone(stratum: usize, chance: &mut Chance) -> f64 {
  let bands = real(TONE_BANDS);
  let band = real(stratum % TONE_BANDS) - (bands - 1.0) / 2.0;

  1.0 + STONE_TONE * (band + chance.about(0.5)) * 2.0 / bands
}

/// The fewest straight pieces or stones a ring is made of.
const LEAST_RING: usize = 6;
