//! A marked point of something standing on the land, where it is on the map.

use models::{Marker, MarkerKind, Vec3};

use super::found::Found;
use super::landmark_site::LandmarkSite;
use super::making::Making;
use super::model_book::ModelBook;

/// One marked point of a thing that stands on the land (a light, a chimney's top, a way
/// in, a bed, a post), where it is on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlacedMarker {
  /// The landmark the thing belongs to, as its place in the manifest's list.
  pub landmark: usize,
  /// Which of that landmark's standing things carries it.
  pub standing: usize,
  /// What stands at the point.
  pub kind: MarkerKind,
  /// Where it is: metres east of the map's west edge, above mean sea level, and south of
  /// the map's north edge.
  pub at: [f64; 3],
  /// Which way it faces, as a turn about the vertical in radians (0 faces south).
  pub facing: f64,
}

impl PlacedMarker {
  /// Every marked point of what stands for one landmark, moved by `shift` metres (to
  /// the copy of the map being looked at). The points are those of each model's nearest
  /// level of detail, which has them all.
  /// A model not built is built if `making` lets it, and otherwise left out, and the
  /// answer is then not whole.
  pub(super) fn of_site(
    site: &LandmarkSite,
    book: &ModelBook,
    shift: (f64, f64),
    making: Making,
  ) -> Found<Vec<Self>> {
    let mut markers = Vec::new();
    let mut whole = true;

    for (standing, stood) in site.standings.iter().enumerate() {
      let Some((_, chain)) = stood.subject.chain_by(book, making) else {
        whole &= making == Making::Build;
        continue;
      };

      markers.extend(chain.levels[0].markers.iter().map(|marker: &Marker| {
        let at =
          marker.at.turned_y(stood.turn) + Vec3::new(stood.x + shift.0, stood.y, stood.z + shift.1);

        Self {
          landmark: site.index,
          standing,
          kind: marker.kind,
          at: [at.x, at.y, at.z],
          facing: marker.facing + stood.turn,
        }
      }));
    }

    Found {
      items: markers,
      whole,
    }
  }
}
