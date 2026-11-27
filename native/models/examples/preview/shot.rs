//! One picture of one scene: where the camera goes for each way of looking, and where
//! the sun is.

use models::{Marker, MarkerKind, Model, Vec3};

use crate::camera::{Camera, orbit_axes};
use crate::canvas::Canvas;
use crate::figure::EYE_HEIGHT;
use crate::light::Light;
use crate::picture::Picture;
use crate::request::Standpoint;
use crate::scene::Scene;

/// How many times larger than the picture the scene is drawn before being shrunk to
/// it: two each way averages four samples a pixel, which smooths the edges.
const OVERSAMPLE: usize = 2;

/// The share of a flat picture the model is fitted into, leaving a margin.
const FILL: f64 = 0.9;

/// How far above level an orbiting camera stands unless told, in degrees.
const ORBIT_PITCH: f64 = 22.0;

/// The direction toward the sun in an orbiting camera's own axes (right, up, toward
/// the camera): over the viewer's left shoulder, so what is looked at is lit and its
/// shadows fall to the right and away.
const SUN_BY_CAMERA: Vec3 = Vec3::new(-0.55, 0.62, 0.55);

/// The direction toward the sun for a camera that stands in the scene (east, up,
/// south): from the south-west and 45 degrees up, a mid-afternoon sun on a front that
/// faces south.
const SUN_BY_COMPASS: Vec3 = Vec3::new(-0.45, 0.72, 0.53);

/// How much of the scene a standing camera sees from top to bottom, in degrees: the
/// field of view the levels of detail are worked out for (`FIELD_OF_VIEW_DEGREES` in
/// `models/src/detail/detail.rs`).
const FIELD_OUTSIDE: f64 = 60.0;

/// The same indoors, in degrees: wider, as a game widens it in a small room, so that a
/// room four metres across can be judged from its door.
const FIELD_INSIDE: f64 = 75.0;

/// How far to the side of a door's middle the street camera stands, as a share of its
/// distance: a third, so the front is seen a little from one side and its depth shows.
const STREET_ASIDE: f64 = 0.35;

/// The greatest height a street camera aims at, in metres: the eaves of a two-storey
/// house; a taller building runs out of the top of the picture, as it does to someone
/// standing in the street.
const STREET_AIM_MOST: f64 = 3.2;

/// How far inside the threshold the camera stands to look in, in metres: one step.
const STEP_INSIDE: f64 = 0.45;

/// How far inside the threshold the camera stands to look back out, in metres: across
/// a small room.
const BACK_INSIDE: f64 = 3.6;

/// How far a camera looking in tips its gaze down, as the fall per metre forward: the
/// floor two metres ahead is then in the picture's lower third.
const LOOK_DOWN: f64 = 0.12;

/// A camera and the direction toward the sun that suits it.
pub(crate) struct Shot {
  /// The camera, at the oversampled size.
  camera: Camera,
  /// The direction toward the sun.
  toward_sun: Vec3,
}

/// The model's outside doors: where each threshold's middle is and which way is out.
fn doors(model: &Model) -> Vec<(Vec3, Vec3)> {
  model
    .markers
    .iter()
    .filter(|marker| marker.kind == MarkerKind::Entrance)
    .map(|&Marker { at, facing, .. }| (at, Vec3::Z.turned_y(facing)))
    .collect()
}

impl Shot {
  /// The shot of `scene` (made from `model`) from a standpoint, for a picture `size`
  /// pixels across and down. `pitch` overrides how far an orbiting camera stands above
  /// level, or tips a standing one's gaze up, in degrees. `most_scale` caps a flat
  /// camera's pixels per metre. `None` if the standpoint needs a door the model lacks.
  pub(crate) fn from(
    standpoint: Standpoint,
    model: &Model,
    scene: &Scene,
    (yaw, pitch, cut, door): (f64, Option<f64>, f64, usize),
    (width, height): (usize, usize),
    most_scale: f64,
  ) -> Option<Self> {
    let size = (width * OVERSAMPLE, height * OVERSAMPLE);
    let level = |direction: Vec3| Vec3::new(direction.x, 0.0, direction.z).unit_or(Vec3::Z);
    let tipped = |direction: Vec3, fall: f64| {
      let rise = pitch.map_or(-fall, |degrees| degrees.to_radians().tan());

      level(direction) + Vec3::Y * rise
    };
    let standing = |eye: Vec3, toward: Vec3, field: f64| Self {
      camera: Camera::standing(eye, toward, field, size).cut_at(cut),
      toward_sun: SUN_BY_COMPASS.unit_or(Vec3::Y),
    };

    Some(match standpoint {
      Standpoint::Orbit => {
        let axes = orbit_axes(yaw, pitch.unwrap_or(ORBIT_PITCH));
        let (right, up, into) = axes;
        let camera = Camera::fitted(
          axes,
          scene.box_corners(cut),
          size,
          FILL,
          most_scale * crate::number::to_f64(OVERSAMPLE),
        )
        .cut_at(cut);
        let sun = right * SUN_BY_CAMERA.x + up * SUN_BY_CAMERA.y - into * SUN_BY_CAMERA.z;

        Self {
          camera,
          // A camera looking nearly level puts "up the picture" overhead; one looking
          // down puts it along the ground, so the sun is kept above the horizon.
          toward_sun: Vec3::new(sun.x, sun.y.max(0.35), sun.z).unit_or(Vec3::Y),
        }
      }
      Standpoint::Street { distance } => {
        let &(at, out) = doors(model).get(door)?;
        let aside = Vec3::Y.cross(out);
        let eye = at + out * distance + aside * (distance * STREET_ASIDE);
        let aim = Vec3::new(at.x, (scene.bounds.max[1] * 0.5).min(STREET_AIM_MOST), at.z);

        standing(
          Vec3::new(eye.x, EYE_HEIGHT, eye.z),
          pitch.map_or(aim - Vec3::new(eye.x, EYE_HEIGHT, eye.z), |_| {
            tipped(aim - eye, 0.0)
          }),
          FIELD_OUTSIDE,
        )
      }
      Standpoint::DoorIn => {
        let &(at, out) = doors(model).get(door)?;

        standing(
          at - out * STEP_INSIDE + Vec3::Y * EYE_HEIGHT,
          tipped(-out, LOOK_DOWN),
          FIELD_INSIDE,
        )
      }
      Standpoint::DoorOut => {
        let &(at, out) = doors(model).get(door)?;

        standing(
          at - out * BACK_INSIDE + Vec3::Y * EYE_HEIGHT,
          tipped(out, LOOK_DOWN / 2.0),
          FIELD_INSIDE,
        )
      }
      Standpoint::Eye {
        x,
        z,
        bearing,
        floor,
      } => standing(
        Vec3::new(x, floor + EYE_HEIGHT, z),
        tipped(
          Vec3::new(bearing.to_radians().sin(), 0.0, -bearing.to_radians().cos()),
          0.0,
        ),
        FIELD_OUTSIDE,
      ),
    })
  }

  /// The pixels per metre at which an orbiting camera fits `scene` into a picture
  /// `size` pixels across and down: the scale to hold several pictures to.
  pub(crate) fn scale_fitting(
    scene: &Scene,
    asked: &crate::request::Request,
    size: (usize, usize),
  ) -> f64 {
    Camera::fitted(
      orbit_axes(asked.yaw, asked.pitch.unwrap_or(ORBIT_PITCH)),
      scene.box_corners(asked.cut),
      size,
      FILL,
      f64::INFINITY,
    )
    .scale()
  }

  /// Takes, lights and develops the picture.
  pub(crate) fn developed(&self, scene: &Scene) -> Canvas {
    let light = Light::on(scene, self.toward_sun, self.camera.cut);

    Canvas::developed(&Picture::taken(scene, self.camera), &light, OVERSAMPLE)
  }
}
