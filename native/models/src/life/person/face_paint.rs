//! The colour of a face, corner by corner: the skin, the lips a little redder, the warmth
//! on the cheekbone and the nose's tip, and the shadow that gathers where the face is set
//! in—round an eye, in a nostril, and along the line between the lips.

use crate::math::Vec3;

use super::head_measure::HeadMeasure;

/// How much of the skin's colour the lips keep: redder, and a little darker.
const LIP_SHADE: [f64; 3] = [1.0, 0.62, 0.6];

/// How much of the skin's colour the cheekbone and the nose's tip keep: a touch warmer.
const WARM_SHADE: [f64; 3] = [1.04, 0.94, 0.9];

/// How much of the skin's colour is left in the deepest part of an eye socket: the shadow
/// the brow and the lids throw there.
const SOCKET_SHADE: f64 = 0.8;

/// How much of the skin's colour is left at the bottom of a nostril.
const NOSTRIL_SHADE: f64 = 0.45;

/// How much of the skin's colour is left on the line between the lips.
const LIP_LINE_SHADE: f64 = 0.55;

/// How far a socket's shadow reaches from the middle of the eye, in metres.
const SOCKET_REACH: f64 = 0.019;

/// How far a nostril's shadow reaches, in metres.
const NOSTRIL_REACH: f64 = 0.005;

/// How far across the face the line between the lips runs, as a share of the mouth's
/// width: a little short of the corners, where the lips meet.
const LIP_LINE_SHARE: f64 = 0.92;

/// How far from the line between the lips the darkening fades out, in metres.
const LIP_LINE_REACH: f64 = 0.0022;

/// How far the lips' own colour reaches beyond the line between them, in metres.
const LIP_REACH: f64 = 0.008;

/// How far the warmth on a cheekbone reaches, in metres.
const CHEEK_WARM_REACH: f64 = 0.022;

/// How far the warmth on the nose's tip reaches, in metres.
const TIP_WARM_REACH: f64 = 0.012;

/// How far forward of the head's middle a point must be to take the face's colour: the
/// front of the head only, so the cheeks are painted round their sides, not through it.
const FRONT_SHARE: f64 = 0.45;

/// The colour of a point of the face, as how much of the skin's colour it keeps in each
/// channel: a face has no texture, so every mark on it is painted here.
pub(super) fn tint(measure: &HeadMeasure, point: Vec3) -> [f64; 3] {
  let mut tint = [1.0; 3];

  // The cheeks and the nose's tip, warmer than the rest.
  for side in [-1.0, 1.0] {
    let cheek = Vec3::new(
      measure.eye_apart * CHEEK_ACROSS * side,
      measure.eye_line - measure.half_height * 0.2,
      measure.eye_at(side).z,
    );
    let warmth = bell(point, cheek, CHEEK_WARM_REACH);

    mix(&mut tint, WARM_SHADE, warmth);
  }

  let tip = Vec3::new(
    0.0,
    measure.nose_base,
    measure.centre.z + measure.half_depth * TIP_FORWARD,
  );

  mix(&mut tint, WARM_SHADE, bell(point, tip, TIP_WARM_REACH));

  // The lips, redder than the skin, and the line between them, darker.
  let mouth = (point.y - measure.mouth_line).abs();

  if on_the_face(measure, point) && point.x.abs() < measure.mouth_width / 2.0 {
    let across = point.x.abs() / (measure.mouth_width / 2.0);
    let lips = (1.0 - smooth(mouth / LIP_REACH)) * smooth((1.0 - across) * 3.0);

    mix(&mut tint, LIP_SHADE, lips * 0.85);

    let line = (1.0 - smooth(mouth / LIP_LINE_REACH)) * smooth((LIP_LINE_SHARE - across) * 6.0);

    darken(&mut tint, LIP_LINE_SHADE, line);
  }

  // The sockets: the shadow of the brow and the lids, round each eye.
  for side in [-1.0, 1.0] {
    let eye = measure.eye_at(side);
    let shadow = bell(point, eye, SOCKET_REACH);

    darken(&mut tint, SOCKET_SHADE, shadow);
  }

  // The nostrils: two small darks, a little either side of the middle, at the nose's base.
  for side in [-1.0, 1.0] {
    let nostril = Vec3::new(
      measure.nose_width * NOSTRIL_ACROSS * side,
      measure.nose_base + measure.half_height * 0.004,
      measure.centre.z + measure.half_depth * NOSTRIL_FORWARD,
    );

    darken(
      &mut tint,
      NOSTRIL_SHADE,
      bell(point, nostril, NOSTRIL_REACH),
    );
  }

  tint
}

/// How far across the face a cheekbone sits, as a share of the eye's distance from the
/// middle: out under the outer corner of the eye.
const CHEEK_ACROSS: f64 = 1.9;

/// How far forward of the head's middle the tip of the nose is, as a share of the head's
/// half depth: the landmark pushes it out about that far.
const TIP_FORWARD: f64 = 0.95;

/// How far apart the nostrils are, as a share of the nose's width.
const NOSTRIL_ACROSS: f64 = 0.22;

/// How far forward of the head's middle a nostril is, as a share of the head's half depth.
const NOSTRIL_FORWARD: f64 = 0.85;

/// True where a point is on the front of the face, rather than its side or the back of
/// the head.
fn on_the_face(measure: &HeadMeasure, point: Vec3) -> bool {
  point.z > measure.centre.z + measure.half_depth * FRONT_SHARE
}

/// A number from 1 at `centre` to 0 far from it, falling away smoothly: how strongly a
/// mark reaches a point.
fn bell(point: Vec3, centre: Vec3, reach: f64) -> f64 {
  let apart = point - centre;
  let square = (apart.x * apart.x + apart.y * apart.y + apart.z * apart.z) / (reach * reach);

  (-square).exp()
}

/// A number from 0 to 1 that rises smoothly as `share` goes from 0 to 1.
fn smooth(share: f64) -> f64 {
  let share = share.clamp(0.0, 1.0);

  share * share * (3.0 - 2.0 * share)
}

/// Moves `tint` `share` of the way toward `colour`.
fn mix(tint: &mut [f64; 3], colour: [f64; 3], share: f64) {
  let share = share.clamp(0.0, 1.0);

  for (channel, &wanted) in tint.iter_mut().zip(&colour) {
    *channel += (wanted - *channel) * share;
  }
}

/// Darkens `tint` toward `shade` of itself by `share`: no channel goes below `shade`.
fn darken(tint: &mut [f64; 3], shade: f64, share: f64) {
  let share = share.clamp(0.0, 1.0);

  for channel in tint.iter_mut() {
    let darker = channel.min(shade);

    *channel += (darker - *channel) * share;
  }
}
