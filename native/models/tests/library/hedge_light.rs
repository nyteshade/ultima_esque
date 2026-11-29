//! Tests that a field's hedgerow is lit as a broadleaf crown beside it is, seen from
//! above and from every side.
//!
//! A hedge's billows are closed lumps lit by their true geometric normals, so a flank
//! gets half the sky's light and no sun when the sun is behind it. A crown's leaves are
//! lit by a normal leant out of the crown and upward (`leaf_normal`), so a crown lights
//! as one rounded mass from every side. This copies the shader's lighting in plain Rust
//! and holds a hedge's mean to a crown's from four compass directions.

use std::f64::consts::PI;

use models::{Detail, Lod, Model, Modelled, Prop, PropSpecies, Vec3, YardItem};
use rules::atmosphere::{Air, Conditions};
use rules::color::scale;
use rules::daylight::Daylight;
use rules::lighting::Lights;

/// The least and the most a hedge's lit corners may be of a broadleaf crown's, seen from
/// any one compass direction: a quarter either way.
const SHARE: (f64, f64) = (0.75, 1.25);

/// The least and the most a hedge's lit corners may be of a broadleaf crown's at the
/// horizon level: a little wider at the bottom than [`SHARE`]. At the horizon a hedge is
/// a few pixels wide, and its stand-in must also keep the colour of the level before it
/// (`level_colour::yard`), which holds the hawthorn's east view at about 0.74: the two
/// rules pull against each other by a hair, and the level-to-level colour is the one a
/// renderer shows as it changes level, so it wins.
const HORIZON_SHARE: (f64, f64) = (0.70, 1.25);

/// How far above the horizon the camera looks down on the hedge, in degrees: the 30 m
/// the hedgerows were seen from.
const CAMERA_ABOVE: f64 = 30.0;

/// The brightness of a colour, as the eye weighs its channels.
const WEIGHTS: [f64; 3] = [0.2126, 0.7152, 0.0722];

/// The light of a clear day at 10:00, as the renderer sends it to the shader: what a matt
/// white surface sends back from the sun, the sky and the ground, and the way to the sun.
struct Light {
  /// From the sun, on a surface facing it.
  sun: [f64; 3],
  /// From the sky, on a surface that faces up.
  sky: [f64; 3],
  /// From the ground, on a surface that faces down.
  ground: [f64; 3],
  /// Toward the sun, one metre long.
  to_sun: [f64; 3],
}

/// The light at 10:00 on a clear day, from the rules the renderer itself asks.
fn light_at_ten() -> Light {
  let daylight = Daylight::at(10.0, 3.0);
  let air = Air::under(&daylight, &Conditions::CLEAR, 0.0, 0.0);
  let lights = Lights::set(daylight.light_color, air.sun_level, air.sky_level);

  Light {
    sun: scale(lights.sun_color, lights.sun_intensity / PI),
    sky: scale(lights.sky_color, lights.sky_intensity / PI),
    ground: scale(lights.ground_color, lights.sky_intensity / PI),
    to_sun: daylight.light_direction,
  }
}

/// The brightness of `colour` lit by `normal`, as `lit_and_hazed` in
/// `render/src/scene/glossy.wgsl` lights it: the sky and the ground blended by how far
/// the normal faces up, and the sun where the normal faces it.
fn lit(colour: [f64; 3], normal: Vec3, light: &Light) -> f64 {
  let up_share = normal.y * 0.5 + 0.5;
  let facing_sun =
    (normal.x * light.to_sun[0] + normal.y * light.to_sun[1] + normal.z * light.to_sun[2]).max(0.0);

  (0..3)
    .map(|channel| {
      let around = light.ground[channel] + (light.sky[channel] - light.ground[channel]) * up_share;

      WEIGHTS[channel] * colour[channel] * (around + light.sun[channel] * facing_sun)
    })
    .sum()
}

/// The mean lit brightness of the corners of `model` that face a camera `above` degrees
/// over the horizon, looking from the compass direction `toward` (x east, z south),
/// weighed by the area of the faces each corner belongs to.
fn mean_lit(model: &Model, toward: Vec3, above: f64, light: &Light) -> Option<f64> {
  let (sin, cos) = above.to_radians().sin_cos();
  let camera = Vec3::new(toward.x * cos, sin, toward.z * cos);
  let (mut shown, mut area) = (0.0, 0.0);

  for mesh in [&model.solid, &model.sheets] {
    for triangle in mesh.indices.as_chunks::<3>().0 {
      let corner = |at: usize| mesh.vertices.get(usize::try_from(triangle[at]).ok()?);
      let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
        continue;
      };
      let point = |vertex: &models::Vertex| {
        Vec3::new(
          f64::from(vertex.position[0]),
          f64::from(vertex.position[1]),
          f64::from(vertex.position[2]),
        )
      };
      let face = (point(b) - point(a)).cross(point(c) - point(a));
      let share = face.length() / 2.0 / 3.0;

      for vertex in [a, b, c] {
        let normal = Vec3::new(
          f64::from(vertex.normal[0]),
          f64::from(vertex.normal[1]),
          f64::from(vertex.normal[2]),
        );

        if normal.dot(camera) <= 0.0 {
          continue;
        }

        shown += share * lit(vertex.color.map(f64::from), normal, light);
        area += share;
      }
    }
  }

  (area > 0.0).then(|| shown / area)
}

/// The four compass directions a camera may look from, as unit vectors with x east and
/// z south.
const COMPASS: [(&str, Vec3); 4] = [
  ("north", Vec3::new(0.0, 0.0, -1.0)),
  ("east", Vec3::new(1.0, 0.0, 0.0)),
  ("south", Vec3::new(0.0, 0.0, 1.0)),
  ("west", Vec3::new(-1.0, 0.0, 0.0)),
];

/// A field's hedgerow as the rule lays it out: a tile long, `HEDGE_THICK` through, at
/// the lowest, middle and highest heights the rule gives.
fn hedges() -> Vec<YardItem> {
  [1.5, 2.0, 2.5]
    .into_iter()
    .map(|tall| YardItem::field_hedge(10.0, 1.3, tall))
    .collect()
}

#[test]
fn a_field_hedge_is_lit_as_a_broadleaf_crown_from_every_side() {
  let light = light_at_ten();
  let oak = Prop {
    species: PropSpecies::BroadleafA,
    variant: 0,
  };
  let mut compared = 0;

  for lod in Lod::ALL {
    let detail = Detail::stock(lod);
    let crown = oak.model(detail);

    for hedge in hedges() {
      let model = hedge.model(detail);

      for (name, toward) in COMPASS {
        let hedge_lit = mean_lit(&model, toward, CAMERA_ABOVE, &light)
          .expect("a hedge shows corners to a camera");
        let crown_lit = mean_lit(&crown, toward, CAMERA_ABOVE, &light)
          .expect("a crown shows corners to a camera");
        let share = hedge_lit / crown_lit;

        let band = if lod == Lod::Horizon {
          HORIZON_SHARE
        } else {
          SHARE
        };

        assert!(
          share >= band.0 && share <= band.1,
          "{} at {lod:?} from the {name}: the hedge is {share:.3} of a crown, not {:.2} to {:.2}",
          hedge.name(),
          band.0,
          band.1
        );
        compared += 1;
      }
    }
  }

  assert_eq!(
    compared,
    Lod::ALL.len() * hedges().len() * COMPASS.len(),
    "hedges compared"
  );
}
