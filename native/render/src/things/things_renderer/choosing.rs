//! Which things each view draws this frame, and at which level of detail.

use models::{Lod, LodChain};

use super::bucket::{PICTURE, PICTURE_FADING};
use super::things_renderer::{FIRST_FRAME, ThingsRenderer};
use crate::camera::{Frustum, NEAR_METERS};
use crate::detail::{HazeClarity, ViewScale};
use crate::gpu::Gpu;
use crate::narrow::narrow;
use crate::scene::SceneReport;
use crate::shadow::{CASCADE_COUNT, ShadowCascade};
use crate::terrain::PlacedChunk;
use crate::things::box_distance::distance_to_turned_box;
use crate::things::occlusion::SeenFrom;
use crate::things::placed_thing::{LooseThing, ModelId};
use crate::things::thing_instance::ThingInstance;
use crate::things::thing_levels::{
  GONE_BELOW_PIXELS, THING_LEVELS, ThingLevels, WHOLE_FROM_PIXELS,
};

/// What a frame's things are chosen by.
pub(crate) struct ThingsView<'view> {
  /// What the camera sees.
  pub(crate) frustum: &'view Frustum,
  /// The ground each shadow map covers.
  pub(crate) cascades: &'view [ShadowCascade; CASCADE_COUNT],
  /// How large a length is on screen.
  pub(crate) scale: &'view ViewScale,
  /// What the haze leaves of a thing at a distance: its level of detail follows what is
  /// left of it to be seen, and one the haze hides whole is not drawn.
  pub(crate) haze: HazeClarity,
  /// Where the camera is on the map, in meters east and south, and its height above sea
  /// level.
  pub(crate) camera: [f64; 3],
  /// The map's width and depth, in meters, for placing a loose thing at its nearest copy.
  pub(crate) map_meters: (f64, f64),
  /// The length of a chunk's side, in meters.
  pub(crate) chunk_meters: f64,
  /// How long ago the frame before this one was chosen, in seconds: how far a change of
  /// level moves on.
  pub(crate) seconds: f64,
  /// The view the frame is drawn from, as the culling shader reads it.
  pub(crate) seen_from: SeenFrom,
}

/// How many texels across a shadow's edge is blurred: the lookups reach one and a half
/// texels either side of a point (`TAP_TEXELS` in shadow/shadow_maps.rs), so whatever is
/// narrower than three texels is smoothed away before it is seen.
const SHADOW_BLUR_TEXELS: f64 = 3.0;

/// The coarsest level worth drawing into a shadow map whose texels are `texel_meters`
/// wide: the last whose finest feature is no larger than the blur of a shadow's edge
/// (`models::Detail::smallest_shown` against [`SHADOW_BLUR_TEXELS`]). A feature smaller
/// than that cannot shape a shadow, so a far map draws coarse levels and costs little.
fn shadow_level(texel_meters: f64) -> u8 {
  let level = (0..THING_LEVELS)
    .rposition(|rung| {
      LodChain::rung_detail(rung, 1.0).smallest_shown() <= texel_meters * SHADOW_BLUR_TEXELS
    })
    .unwrap_or(0);

  u8::try_from(level).unwrap_or(0)
}

/// How far the nearest point of a box is from a camera `height` meters up at the origin,
/// in meters.
fn distance_to_box(height: f64, low: [f64; 3], high: [f64; 3]) -> f64 {
  let outside = |at: f64, low: f64, high: f64| (low - at).max(at - high).max(0.0);
  let east = outside(0.0, low[0], high[0]);
  let up = outside(height, low[1], high[1]);
  let south = outside(0.0, low[2], high[2]);

  (east * east + up * up + south * south).sqrt()
}

/// One thing's copy as the GPU is sent it, whole.
fn copy_of(
  place: [f32; 3],
  thing: &crate::things::placed_thing::PlacedThing,
  radius: f32,
) -> ThingInstance {
  let [x, y, z, w] = thing.turn;
  // The shader works `w` out as what x, y and z leave of 1, taken as not negative.
  let sign = if w < 0.0 { -1.0 } else { 1.0 };

  ThingInstance {
    place,
    scale: thing.scale,
    turn: [x * sign, y * sign, z * sign],
    fade: 1.0,
    tint: thing.tint,
    phase: thing.phase,
    leaf_tint: thing.leaf_tint,
    size: radius * 2.0,
  }
}

impl ThingsRenderer {
  /// Chooses, of the things in the chunks `placed`, those the camera sees and those that
  /// may cast into each shadow map, each at its level of detail, adds the frame's `loose`
  /// things, sends every copy to the GPU and adds what will be drawn to `report`.
  ///
  /// A thing in the picture changes level over a third of a second, both levels sharing
  /// its pixels meanwhile. A shadow map draws each caster at the level the picture shows
  /// most of, or coarser if the map's texels are too large to show the difference.
  pub(crate) fn choose(
    &mut self,
    gpu: &Gpu,
    placed: &[PlacedChunk],
    loose: &[LooseThing],
    view: &ThingsView<'_>,
    report: &mut SceneReport,
  ) {
    let floors = view
      .cascades
      .map(|cascade| shadow_level(cascade.texel_meters()));
    let height = view.camera[2];
    let frame = self.frame;
    // What one meter covers on screen one meter off, in pixels.
    let pixels_per_meter = view.scale.pixels(1.0, 1.0);

    self.buckets.fit(self.store.len());
    self.staged.clear();

    for draws in &mut self.draws {
      draws.clear();
    }

    for chunk in placed {
      let Some(held) = self.chunks.get_mut(chunk.position).and_then(Option::as_mut) else {
        continue;
      };

      if held.things.is_empty() {
        continue;
      }

      let over = held.overhang;
      let low = [
        chunk.east_meters - over,
        held.lowest,
        chunk.south_meters - over,
      ];
      let high = [
        chunk.east_meters + view.chunk_meters + over,
        held.highest,
        chunk.south_meters + view.chunk_meters + over,
      ];
      let in_picture = view.frustum.intersects_box(low, high);
      let casting = view.cascades.map(|cascade| cascade.may_hold_box(low, high));

      if !in_picture && !casting.contains(&true) {
        continue;
      }

      // Nothing narrower than this can be seen from as near as the chunk's nearest point,
      // and the list is the widest first, so the rest of it is not looked at.
      let narrowest =
        narrow(distance_to_box(height, low, high) * GONE_BELOW_PIXELS / pixels_per_meter);
      let seen = held
        .things
        .partition_point(|thing| thing.radius * 2.0 >= narrowest);
      let (east, south) = (narrow(chunk.east_meters), narrow(chunk.south_meters));

      for (thing, fade) in held.things.iter().zip(&mut held.fades).take(seen) {
        let [x, y, z] = thing.thing.place;
        let place = [east + x, y, south + z];
        let middle = [place[0], y + thing.middle, place[2]];
        let (ahead, up) = (f64::from(middle[0]), f64::from(middle[1]) - height);
        let across = f64::from(middle[2]);
        let radius = f64::from(thing.radius);
        let distance = ((ahead * ahead + up * up + across * across).sqrt() - radius).max(0.0);

        let clear = view.haze.at(distance);

        if radius * 2.0 * pixels_per_meter * clear < GONE_BELOW_PIXELS * distance {
          continue;
        }

        // Its level is chosen by how far its nearest part is, which its ball, reaching past
        // it on every side, would put nearer (`distance_to_turned_box`).
        let (low, high) = thing.bounds;
        let distance = distance_to_turned_box(
          [
            -f64::from(place[0]),
            height - f64::from(place[1]),
            -f64::from(place[2]),
          ],
          thing.thing.turn,
          low,
          high,
        )
        .max(distance);

        // What the haze leaves of the thing scales every difference it shows, as a
        // greater distance would (`HazeClarity`).
        let scale = f64::from(thing.thing.scale) * clear;
        let copy = copy_of(place, &thing.thing, thing.radius);
        let ball = [middle[0], middle[1], middle[2], thing.radius];
        let model = thing.thing.model;
        let shown_level = if in_picture && view.frustum.intersects_ball(middle, thing.radius) {
          let chosen = self
            .levels
            .level(scale, distance, view.scale, fade.previous(frame));
          let draw = fade.step(u8::try_from(chosen).unwrap_or(0), frame, view.seconds);

          match draw.leaving {
            Some(leaving) => {
              self.buckets.push(
                PICTURE_FADING,
                model,
                draw.level,
                ThingInstance {
                  fade: draw.shown,
                  ..copy
                },
                ball,
              );
              self.buckets.push(
                PICTURE_FADING,
                model,
                leaving,
                ThingInstance {
                  fade: draw.shown - 1.0,
                  ..copy
                },
                ball,
              );

              if draw.shown >= 0.5 {
                draw.level
              } else {
                leaving
              }
            }
            None => {
              // The shader thins a thing out by how wide it is seen from the camera to its
              // origin (things.wgsl); the same measure says here whether it will.
              let [east, above, south] = place.map(f64::from);
              let from_origin =
                (east * east + (above - height) * (above - height) + south * south).sqrt();
              let whole =
                radius * 2.0 * pixels_per_meter >= WHOLE_FROM_PIXELS * from_origin.max(NEAR_METERS);

              self.buckets.push(
                if whole { PICTURE } else { PICTURE_FADING },
                model,
                draw.level,
                copy,
                ball,
              );

              draw.level
            }
          }
        } else {
          u8::try_from(self.levels.level(scale, distance, view.scale, None)).unwrap_or(0)
        };

        if thing.thing.casts_shadow {
          let center = middle.map(f64::from);

          for (map, cascade) in view.cascades.iter().enumerate() {
            if casting[map] && cascade.may_hold_ball(center, radius) {
              self
                .buckets
                .push(1 + map, model, shown_level.max(floors[map]), copy, ball);
            }
          }
        }
      }
    }

    self.choose_loose(loose, view, &floors);
    // After four thousand million frames the count starts again, past the number kept for
    // "never".
    self.frame = frame.wrapping_add(1).max(FIRST_FRAME);
    self.culled.clear();
    self
      .buckets
      .drain(&mut self.staged, &mut self.draws, &mut self.culled);
    self.send(gpu, view, report);
  }

  /// Adds the frame's loose things: each at its copy nearest the camera, at the level it
  /// names or the one its size on screen asks for, into the picture and into every shadow
  /// map it may cast into.
  fn choose_loose(
    &mut self,
    loose: &[LooseThing],
    view: &ThingsView<'_>,
    floors: &[u8; CASCADE_COUNT],
  ) {
    let [camera_east, camera_south, height] = view.camera;
    let (width, depth) = view.map_meters;

    for thing in loose {
      let Some(model) = self.store.get(thing.model) else {
        continue;
      };
      let scale = f64::from(thing.scale);
      let (radius, middle_height) = (model.radius * scale, model.middle_height * scale);
      let east = world::wrap::nearest_wrapped_delta(thing.place[0], camera_east, width);
      let south = world::wrap::nearest_wrapped_delta(thing.place[2], camera_south, depth);
      let middle = [east, thing.place[1] + middle_height, south];
      let (up, reach) = (middle[1] - height, narrow(radius));
      let distance = ((east * east + up * up + south * south).sqrt() - radius).max(0.0);
      let clear = view.haze.at(distance);
      let level = thing.level.map_or_else(
        || u8::try_from(self.levels.level(scale * clear, distance, view.scale, None)).unwrap_or(0),
        // A loose thing names one of the four levels (`models::Lod`), which is every
        // other rung of its chain.
        |level| {
          let lod = Lod::ALL
            .get(usize::from(level))
            .copied()
            .unwrap_or(Lod::Horizon);

          u8::try_from(LodChain::rung_of(lod)).unwrap_or(0)
        },
      );
      let placed = crate::things::placed_thing::PlacedThing {
        model: thing.model,
        place: [0.0; 3],
        turn: thing.turn,
        scale: thing.scale,
        tint: thing.tint,
        leaf_tint: thing.leaf_tint,
        phase: 0.0,
        casts_shadow: true,
      };
      let copy = copy_of(
        [narrow(east), narrow(thing.place[1]), narrow(south)],
        &placed,
        reach,
      );

      let ball = [narrow(east), narrow(middle[1]), narrow(south), reach];

      if view.frustum.intersects_ball(middle.map(narrow), reach) {
        self.buckets.push(PICTURE, thing.model, level, copy, ball);
      }

      for (map, cascade) in view.cascades.iter().enumerate() {
        if cascade.may_hold_ball(middle, radius) {
          // A thing whose level was named keeps it in the shadow maps too: it is being
          // looked at alone, and its shadow should be that level's.
          let cast = if thing.level.is_some() {
            level
          } else {
            level.max(floors[map])
          };

          self.buckets.push(1 + map, thing.model, cast, copy, ball);
        }
      }
    }
  }

  /// One level of one model, if the model has been handed over.
  pub(super) fn level_of(
    &self,
    model: ModelId,
    level: u8,
  ) -> Option<&crate::things::model_store::LevelMesh> {
    self.store.get(model)?.levels.get(usize::from(level))
  }

  /// Changes how far off each level of detail is kept (`ThingLevels::new`).
  pub(crate) fn set_detail(&mut self, detail: f64) {
    self.levels = ThingLevels::new(detail);
  }
}
