//! The two garments that hang from the body and fall in folds: a gown's skirt and a cloak.
//! What is worn on the head and over the shoulders is in `worn.rs`.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::{real, share_byte};

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::life_piece::LifePiece;
use super::super::sculpt::turned;
use super::body::{hip_on, hip_share, trunk_at};
use super::loft::{fewest, folded_ring, loft, panel};
use super::outline::{SHOULDER, cloak_across_at, outline_at, shoulder_line};
use super::parts::{BODY, CLOAK, dyed_cloth};

/// Where the skirt's waist is, in metres above the soles.
const SKIRT_TOP: f64 = 1.06;

/// Where the skirt's hem is, in metres: 10 cm off the ground.
const SKIRT_HEM: f64 = 0.10;

/// How far the skirt stands off the body at the waist, in metres.
const SKIRT_TOP_OUT: f64 = 0.020;

/// How far it stands off at the hem, in metres: it falls away from the hips.
const SKIRT_HEM_OUT: f64 = 0.150;

/// How deep the skirt's folds are at the hem, in metres: 2 cm.
const SKIRT_FOLD: f64 = 0.020;

/// How many folds go round the skirt: seven, so that each fold is wide enough that its
/// crest and its valley turn by less than 45 degrees.
const SKIRT_FOLDS: usize = 7;

/// How far the hem waves up and down, in metres: the hem is not flat.
const HEM_WAVE: f64 = 0.030;

/// How many waves go round the hem.
const HEM_WAVES: usize = 7;

/// Sides round the skirt up close: enough that each of [`SKIRT_FOLDS`] folds is cut into
/// eight sides, so the folds read as cloth and not as a cog.
const SKIRT_SIDES: usize = SKIRT_FOLDS * 6;

/// The skirt's rings, in metres above the soles, from the hem up to the waist.
const SKIRT_RINGS: [f64; 8] = [0.10, 0.20, 0.32, 0.46, 0.62, 0.78, 0.92, 1.06];

/// The cloak: where its top is, in metres above the soles, and where its hem is.
const CLOAK_TOP: f64 = 1.50;
/// See [`CLOAK_TOP`].
const CLOAK_HEM: f64 = 0.42;

/// How far the cloak stands off the body at the shoulders, in metres: 3.6 cm, so that it
/// rounds over the shoulder rather than standing off it as a box, and so that it lies over
/// the tunic's own edge there instead of in it.
const CLOAK_TOP_OUT: f64 = 0.036;

/// How far it stands off at the hem, in metres.
const CLOAK_HEM_OUT: f64 = 0.130;

/// How deep the cloak's folds are, in metres: 2.2 cm, within the 2 to 5 cm a heavy cloak's
/// folds run to. A fold this shallow on a cloak this wide has crests and valleys that turn
/// by less than 45 degrees, so the cloth shades as one smooth surface.
const CLOAK_FOLD: f64 = 0.022;

/// How many folds go round the cloak: five, the few deep folds a heavy cloak hangs in.
const CLOAK_FOLDS: usize = 5;

/// How many sides one fold is cut into, so that its crest and its valley are both round
/// rather than a ridge and a groove.
const SIDES_PER_FOLD: usize = 5;

/// How far round the body the cloak wraps, in radians: from one front edge round the back
/// to the other, leaving a narrow opening down the chest where it is clasped.
const CLOAK_WRAP: f64 = 2.90;

/// The heights between which the cloak passes from swinging on its own bone below the
/// shoulders to lying on the body above them, in metres above the soles.
const SHOULDERED_FROM: f64 = 1.16;
/// See [`SHOULDERED_FROM`].
const SHOULDERED_TO: f64 = 1.40;

/// How thick the cloak's cloth is, in metres: 5 mm, which is what a wool cloak measures.
const CLOAK_THICKNESS: f64 = 0.005;

/// How many points across the cloak up close: enough that each of [`CLOAK_FOLDS`] folds is
/// cut into [`SIDES_PER_FOLD`] sides.
const CLOAK_ACROSS: usize = CLOAK_FOLDS * SIDES_PER_FOLD;

/// How far the cloak's hem rises at its front edges above its lowest point at the back, in
/// metres: 4.5 cm, so the hem is a curve and not a straight cut.
const CLOAK_HEM_RISE: f64 = 0.045;

/// The cloak's rings, in metres above the soles, from the hem up to the shoulders: closer
/// together over the shoulder, where the cloth turns from hanging to lying on it.
const CLOAK_RINGS: [f64; 10] = [0.42, 0.58, 0.76, 0.96, 1.16, 1.30, 1.40, 1.46, 1.485, 1.50];

/// The collar the cloak is fastened by, round the neck: radius and height of its band.
const COLLAR: [(f64, f64); 3] = [(0.115, 1.50), (0.100, 1.545), (0.072, 1.565)];
/// See [`COLLAR`].
const COLLAR_STRETCH: Vec3 = Vec3::new(1.1, 1.0, 0.85);

/// Sides round anything turned that is worn, up close.
const WORN_SIDES: usize = 28;

/// The skirt and the cloak: the two garments that hang from the body and fall in folds.
pub(super) fn add_wear(mesh: &mut LifeMesh, detail: &Detail) {
  add_skirt(mesh, detail);
  add_cloak(mesh, detail);
}

/// A gown's skirt: from the waist, following the hips, then falling in vertical folds to a
/// wavy hem at the ankles.
fn add_skirt(mesh: &mut LifeMesh, detail: &Detail) {
  let sides = detail.sides(SKIRT_SIDES);
  let rings: Vec<Vec<Vec3>> = SKIRT_RINGS
    .iter()
    .map(|&y| {
      // 0 at the waist, 1 at the hem.
      let down = ((SKIRT_TOP - y) / (SKIRT_TOP - SKIRT_HEM)).clamp(0.0, 1.0);
      let (across, depth) = trunk_at(y.min(SKIRT_TOP));
      let out = SKIRT_TOP_OUT + (SKIRT_HEM_OUT - SKIRT_TOP_OUT) * down * down;
      let at = Vec3::new(0.0, y, 0.0);
      let mut ring = folded_ring(
        at,
        across + out,
        depth + out,
        sides,
        SKIRT_FOLDS,
        SKIRT_FOLD * down,
      );

      // The hem waves up and down, so it is not a flat circle.
      if y <= SKIRT_HEM {
        for (step, point) in ring.iter_mut().enumerate() {
          let angle = std::f64::consts::TAU * real(step) / real(sides);

          point.y += HEM_WAVE * (real(HEM_WAVES) * angle).sin();
        }
      }

      ring
    })
    .collect();

  // The gown follows the hips by the same rule the body's own skin does, so that a sitter's
  // gown goes with the thighs instead of standing off them.
  mesh.add_by(&loft(&rings, false), &dyed_cloth(), Shading::Round, |at| {
    Hung::on(BODY)
      .with_blend(hip_on(at.x), hip_share(at.y))
      .dyed(Dye::Tunic)
      .of(LifePiece::Skirt)
  });
}

/// The cloak: hung from both shoulders, wrapping round them and clasped at the throat, and
/// falling in deep vertical folds to a curved hem at the calf.
fn add_cloak(mesh: &mut LifeMesh, detail: &Detail) {
  let across = detail.bands(CLOAK_ACROSS);
  let rows: Vec<Vec<Vec3>> = fewest(&CLOAK_RINGS, detail.bands(CLOAK_RINGS.len()))
    .into_iter()
    .map(|y| {
      // 0 at the hem, 1 at the shoulders.
      let up = ((y - CLOAK_HEM) / (CLOAK_TOP - CLOAK_HEM)).clamp(0.0, 1.0);
      let (_, body_depth) = trunk_at(y.min(1.46));
      let out = CLOAK_TOP_OUT + (CLOAK_HEM_OUT - CLOAK_TOP_OUT) * (1.0 - up) * (1.0 - up);
      // Over the shoulders the cloak follows the body's own outline, so that it rounds over
      // the deltoid instead of squaring off past it; below them it widens to fall outside
      // the sleeves, so that it covers the arms rather than hanging between them.
      let half_across = cloak_across_at(y, out);
      let half_depth = body_depth + out;

      (0..=across)
        .map(|step| {
          let share = real(step) / real(across);
          // From one shoulder, round the back, to the other: the back is the -z side.
          let angle = -std::f64::consts::FRAC_PI_2 + CLOAK_WRAP * (share - 0.5) * 2.0;
          let fold = CLOAK_FOLD * (1.0 - up) * (real(CLOAK_FOLDS) * angle).sin();
          let mut point = Vec3::new(
            (half_across + fold) * angle.cos(),
            y,
            (half_depth + fold) * angle.sin(),
          );

          // The top edge falls from the throat to the shoulder point, and runs level from
          // there round the back, so the cloak hangs off the shoulder's round.
          if y >= CLOAK_TOP {
            let reach = outline_at(SHOULDER) + CLOAK_TOP_OUT;

            point.y = shoulder_line(reach * angle.cos());
          }

          // The hem curves: it is lowest at the back, where the cloth has furthest to
          // fall, and rises toward the two front edges.
          if y <= CLOAK_HEM {
            point.y += CLOAK_HEM_RISE * (share - 0.5).abs() * 2.0;
          }

          point
        })
        .collect()
    })
    .collect();

  // The cloak is clasped at the throat and lies on the shoulders, so its top goes with the
  // body; only the part below them swings on the cloak's own bone, as a cloak's skirt does.
  // Worn the other way round, the cloak's top would swing forward off the back whenever a
  // figure walked, and the tunic would show through it.
  mesh.add_by(
    &panel(&rows, CLOAK_THICKNESS),
    &dyed_cloth(),
    Shading::Round,
    |at| {
      let share = ((at.y - SHOULDERED_FROM) / (SHOULDERED_TO - SHOULDERED_FROM)).clamp(0.0, 1.0);
      let share = share * share * (3.0 - 2.0 * share);

      Hung::on(CLOAK)
        .with_blend(BODY, share_byte(share * 255.0))
        .dyed(Dye::Cloak)
        .of(LifePiece::Cloak)
    },
  );
  mesh.add(
    &turned(detail, &COLLAR, WORN_SIDES, COLLAR_STRETCH, Vec3::ZERO),
    &dyed_cloth(),
    Shading::Round,
    Hung::on(BODY).dyed(Dye::Cloak).of(LifePiece::Cloak),
  );
}
