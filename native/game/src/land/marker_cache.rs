//! Every marked point of the land's standing things, worked out once and kept.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use super::landmark_site::LandmarkSite;
use super::making::Making;
use super::model_book::ModelBook;
use super::placed_marker::PlacedMarker;
use super::standing::Standing;

/// Every marked point (a light, a chimney's top, a way in, a bed, a post) of each standing
/// thing of each landmark, in the landmark's own frame, once that thing's model has been
/// built.
///
/// A frame asks for these every frame (the households, the chimney smoke, the room lights),
/// and they do not change: working them out again each time walked every standing thing of
/// every settlement near, which was most of a long frame's life.
///
/// They are worked out on the chunk builder's threads, with the rest of the chunk the thing
/// stands in ([`MarkerCache::keep`]), and a frame only ever reads them
/// ([`MarkerCache::of_site`]). A frame that asks before the builder has reached a thing is
/// told the answer is not whole and asks again next frame, as it is for a model not built
/// yet: working a whole town's points out on the frame's own thread is what stalled a frame
/// for 297 ms the first time the avatar walked into a town.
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

  /// Works out and keeps the marked points of one standing thing, building its model if it
  /// is not built yet. Called on the chunk builder's thread with the rest of the chunk the
  /// thing stands in, so that a frame finds them ready.
  pub(super) fn keep(&self, site: usize, standing: usize, stood: &Standing, book: &ModelBook) {
    let key = (site, standing);

    if self
      .things
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .contains_key(&key)
    {
      return;
    }

    let Some((_, chain)) = stood.subject.chain(book) else {
      return;
    };
    let points = Arc::new(PlacedMarker::of_standing(
      site,
      standing,
      stood,
      &chain,
      (0.0, 0.0),
    ));

    self
      .things
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .insert(key, points);
  }

  /// Every marked point of what stands for one landmark, moved by `shift` metres (to the
  /// copy of the map being looked at).
  ///
  /// Only what the chunk builder's threads have worked out is answered, and the answer is
  /// then not whole: the caller asks again next frame. With [`Making::Build`] a thing not
  /// worked out yet is worked out here, which is for a screenshot, a bench or a test, whose
  /// answers must be the same every run, and never for a frame.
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
      let key = (site.index, standing);
      let kept = self
        .things
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&key)
        .map(Arc::clone);
      let points = match kept {
        Some(points) => points,
        None if making == Making::Build => {
          self.keep(site.index, standing, stood, book);

          let kept = self
            .things
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&key)
            .map(Arc::clone);

          match kept {
            Some(points) => points,
            None => {
              whole = false;
              continue;
            }
          }
        }
        None => {
          whole = false;
          continue;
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
