//! Every marked point of the land's standing things, worked out once and kept.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::landmark_site::LandmarkSite;
use super::making::Making;
use super::model_book::ModelBook;
use super::placed_marker::PlacedMarker;

/// Every marked point (a light, a chimney's top, a way in, a bed, a post) of each standing
/// thing of each landmark, in the landmark's own frame, once that thing's model has been
/// built.
///
/// A frame asks for these every frame (the households, the chimney smoke, the room lights),
/// and they do not change: working them out again each time walked every standing thing of
/// every settlement near, which was most of a long frame's life.
/// One standing thing's marked points, shared so that a frame copies the list's handle and
/// not the list.
type Points = Arc<Vec<PlacedMarker>>;

/// Each standing thing's points, by its landmark's place in the manifest's list and its own
/// place among that landmark's things.
type Things = Mutex<BTreeMap<(usize, usize), Points>>;

/// Every marked point of the land's standing things, worked out once and kept.
#[derive(Default)]
pub(super) struct MarkerCache {
  /// See [`Things`].
  things: Things,
}

impl MarkerCache {
  /// Nothing worked out yet.
  #[must_use]
  pub(super) fn new() -> Self {
    Self::default()
  }

  /// Every marked point of what stands for one landmark, moved by `shift` metres (to the
  /// copy of the map being looked at).
  ///
  /// A model not built is built if `making` lets it, and otherwise left out, and the
  /// answer is then not whole. Each thing's points are kept as soon as its own model is
  /// built, so a landmark whose models are still being built costs only the ones not
  /// built yet on the next frame.
  pub(super) fn of_site(
    &self,
    site: &Arc<LandmarkSite>,
    book: &ModelBook,
    shift: (f64, f64),
    making: Making,
  ) -> (Vec<PlacedMarker>, bool) {
    let mut markers = Vec::new();
    let mut whole = true;

    for (standing, stood) in site.standings.iter().enumerate() {
      let Some((_, chain)) = stood.subject.chain_by(book, making) else {
        whole &= making == Making::Build;
        continue;
      };

      let key = (site.index, standing);
      let kept = self
        .things
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&key)
        .map(Arc::clone);
      let points = match kept {
        Some(points) => points,
        None => {
          let points = Arc::new(PlacedMarker::of_standing(
            site.index,
            standing,
            stood,
            &chain,
            (0.0, 0.0),
          ));

          self
            .things
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key, Arc::clone(&points));

          points
        }
      };

      markers.extend(points.iter().map(|marker| PlacedMarker {
        at: [marker.at[0] + shift.0, marker.at[1], marker.at[2] + shift.1],
        ..*marker
      }));
    }

    (markers, whole)
  }
}
