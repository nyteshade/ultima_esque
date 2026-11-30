//! The two garments that hang from the body and fall in folds: a gown's skirt and a cloak.
//! What is worn on the head and over the shoulders is in `worn.rs`.

use crate::detail::Detail;
use crate::math::Vec3;
use crate::mesh::Shading;
use crate::number::{real, share_byte};
use crate::shape::Shape;

use super::super::dye::Dye;
use super::super::hung::Hung;
use super::super::life_mesh::LifeMesh;
use super::super::life_piece::LifePiece;
use super::body::{hip_on, hip_share, trunk_at};
use super::loft::{fewest, folded_ring, loft, panel, ring};
use super::outline::{SHOULDER, cloak_across_at, outline_at, shoulder_line};
use super::parts::{BODY, CLOAK, SHOULDERS, dyed_cloth};
use super::skin_outline::{body_at, body_rings};

/// Where the skirt's waist is, in metres above the soles.
const SKIRT_TOP: f64 = 1.06;

/// Where the skirt's hem is, in metres: 10 cm off the ground.
const SKIRT_HEM: f64 = 0.10;

/// How far the skirt stands off the body at the waist, in metres.
const SKIRT_TOP_OUT: f64 = 0.020;

/// How far it stands off at the hem, in metres: it falls away from the hips.
const SKIRT_HEM_OUT: f64 = 0.150;

/// How far out from the middle of its front and back, as a share of the trunk's half-width
/// there, the gown goes wholly with the leg on that side: nearer the middle it goes the less
/// with the leg the nearer it is, and with the body at the middle itself.
const SKIRT_LEG_SIDE: f64 = 0.8;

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

/// How much of the body the cloak still goes with at [`SHOULDERED_FROM`], 0–1, falling
/// evenly to nothing at its hem. A cloak's skirt does not swing as one stiff plane from the
/// shoulders: the cloth near the body goes with the body and the hem the furthest, so the
/// cloak bends back in a curve. Swung wholly on its own bone below the shoulders, a cloak
/// streaming behind a walker or lifted by the wind stood out as flat sheets.
const DRAPE_AT_SHOULDERED: f64 = 0.6;

/// The heights between which the cloak's side corners pass from swinging on its own bone to
/// following the upper arm under them, in metres above the soles: from the shoulder down to
/// the cuff. A cloak with no arm holes is pressed outward by the arm as it swings, so the
/// cloth at its sides goes with the arm a little; the front and back edges, which the arm
/// never touches, keep swinging on the cloak's own bone.
const ARM_FOLLOW_FROM: f64 = 1.42;
/// See [`ARM_FOLLOW_FROM`].
const ARM_FOLLOW_TO: f64 = 0.86;

/// The most of the upper arm's bone a corner of the cloak's side follows, 0–1: a little over
/// half, so the cloth moves with the arm without being pulled off the body.
const ARM_FOLLOW_MOST: f64 = 1.0;

/// How far round the cloak a corner must be before it follows the arm at all, as a share of
/// the cloak's own half-width there: 0.55, so only the corners at the sides follow and the
/// back and the front edges, where the arm never presses, keep swinging on the cloak's bone.
const SIDE_FROM: f64 = 0.40;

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

/// The collar the cloak is fastened by, round the neck: the heights of its band, in metres
/// above the soles, from where it meets the shoulders up to where it stands at the throat.
const COLLAR_RINGS: [f64; 5] = [1.47, 1.50, 1.535, 1.555, 1.575];

/// How far the collar stands off the body's own skin, in metres: 4 mm, so that it sits on
/// the neck all the way round and no skin shows through it. It is built from the body's
/// own outline at each height (`body_at`), so it follows the trapezius where it widens
/// into the shoulders and the neck where it narrows.
const COLLAR_OUT: f64 = 0.003;

/// How much further the collar stands off the body at its top edge than at its base, as a
/// share of the body's own reach there: a tenth, so the band flares a little as it rises
/// and its top edge stands clear of the neck instead of cutting into it.
const COLLAR_FLARE: f64 = 0.02;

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
  // gown goes with the thighs instead of standing off them; but less and less toward the
  // middle of its front and back, where the cloth hangs between the legs from the waist and
  // goes with neither leg. Followed wholly by the hip on its own side, a walker's gown
  // parted down the middle of the front and the back as the legs swung opposite ways, and
  // its halves stood out as two flat sheets.
  mesh.add_by(&loft(&rings, false), &dyed_cloth(), Shading::Round, |at| {
    let (across, _) = trunk_at(at.y.min(SKIRT_TOP));
    let aside = (at.x.abs() / (across * SKIRT_LEG_SIDE)).clamp(0.0, 1.0);
    let aside = aside * aside * (3.0 - 2.0 * aside);

    Hung::on(BODY)
      .with_blend(
        hip_on(at.x),
        share_byte(f64::from(hip_share(at.y)) / f64::from(u8::MAX) * aside),
      )
      .dyed(Dye::Tunic)
      .of(LifePiece::Skirt)
  });
}

/// How much of the upper arm's bone a corner of the cloak at `at` follows, 0–1: nothing at
/// the front and back edges, where the arm never presses on the cloth, and
/// [`ARM_FOLLOW_MOST`] at the sides below the shoulder, fading out toward the cuff.
fn arm_follow(at: Vec3) -> f64 {
  let up = ((at.y - CLOAK_HEM) / (CLOAK_TOP - CLOAK_HEM)).clamp(0.0, 1.0);
  let out = CLOAK_TOP_OUT + (CLOAK_HEM_OUT - CLOAK_TOP_OUT) * (1.0 - up) * (1.0 - up);
  let half_across = cloak_across_at(at.y, out).max(f64::EPSILON);
  // How far round the cloak the corner is: 1 at the sides, 0 at the front and back edges.
  let side = (at.x.abs() / half_across).clamp(0.0, 1.0);
  // Only the corners well round the side follow: the back and the front edges, where the
  // arm never presses, keep swinging on the cloak's own bone.
  let side = ((side - SIDE_FROM) / (1.0 - SIDE_FROM)).clamp(0.0, 1.0);
  let side = side * side * (3.0 - 2.0 * side);
  // A band that is nothing at the shoulder and at the cuff and most in between, so the
  // cloth is not pulled off the body above nor off the hem below.
  let down = ((ARM_FOLLOW_FROM - at.y) / (ARM_FOLLOW_FROM - ARM_FOLLOW_TO)).clamp(0.0, 1.0);
  let band = (down * (1.0 - down) * 4.0).clamp(0.0, 1.0);

  ARM_FOLLOW_MOST * side * band
}

/// The shoulder on the `x` side of the middle: the first for a corner on the -x side.
fn shoulder_on(x: f64) -> usize {
  if x < 0.0 { SHOULDERS[0] } else { SHOULDERS[1] }
}

/// The collar band round the neck, built from the body's own outline at each of its
/// heights so that it sits on the skin all the way round: the trapezius where it widens
/// into the shoulders, and the neck where it narrows.
fn collar(detail: &Detail) -> Shape {
  let sides = detail.sides(WORN_SIDES);
  let body = body_rings(detail);
  let rings: Vec<Vec<Vec3>> = COLLAR_RINGS
    .iter()
    .map(|&y| {
      let (across, depth) = body_at(&body, y);
      // The band flares a little as it rises, so its top edge stands off the neck.
      let rise = ((y - COLLAR_RINGS[0]) / (COLLAR_RINGS[COLLAR_RINGS.len() - 1] - COLLAR_RINGS[0]))
        .clamp(0.0, 1.0);
      let out = COLLAR_OUT + COLLAR_FLARE * rise * across;

      ring(Vec3::new(0.0, y, 0.0), across + out, depth + out, sides)
    })
    .collect();

  loft(&rings, false)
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
      let arm = arm_follow(at);
      // Below the shoulders the cloth still goes a little with the body, the less the nearer
      // the hem: the drape, by which the cloak bends back in a curve.
      let drape =
        ((at.y - CLOAK_HEM) / (SHOULDERED_FROM - CLOAK_HEM)).clamp(0.0, 1.0) * DRAPE_AT_SHOULDERED;
      let on_body = share + (1.0 - share) * drape;

      // Over the shoulders the corner lies on the body; below them it swings on the cloak's
      // own bone. Where the arm presses on the cloth, that part of it goes with the upper
      // arm instead, so the cloth is pushed out as the arm swings rather than left behind.
      if arm > share {
        Hung::on(CLOAK)
          .with_blend(shoulder_on(at.x), share_byte(arm * 255.0))
          .dyed(Dye::Cloak)
          .of(LifePiece::Cloak)
      } else {
        Hung::on(CLOAK)
          .with_blend(BODY, share_byte(on_body * 255.0))
          .dyed(Dye::Cloak)
          .of(LifePiece::Cloak)
      }
    },
  );
  mesh.add(
    &collar(detail),
    &dyed_cloth(),
    Shading::Round,
    Hung::on(BODY).dyed(Dye::Cloak).of(LifePiece::Cloak),
  );
}
