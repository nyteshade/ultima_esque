//! A part of something standing on the land that turns: a door, a mill's sails, a
//! lighthouse's lamp.

use std::sync::Arc;

use models::{LodChain, Model, Motion, MovingPart, Vec3};
use render::{LooseThing, ModelId, narrow};

use super::landmark_site::LandmarkSite;
use super::model_book::ModelBook;
use super::quaternion::{about, after};
use super::subject::Subject;

/// How near the pivots of a part must be at two levels of detail for it to be the same
/// part, in metres: a hinge line is placed to the millimetre at every level, and no two
/// parts of a building turn about points within 5 cm of each other.
const SAME_PIVOT: f64 = 0.05;

/// Which mover of the land one is: the same for the same door every run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MoverKey {
  /// The landmark it belongs to, as its place in the manifest's list.
  pub landmark: usize,
  /// Which of that landmark's standing things it is part of.
  pub standing: usize,
  /// Which of that thing's moving parts it is, counted at the nearest level of detail.
  pub part: usize,
}

/// One moving part with everything needed to draw it turned: the part alone as a model,
/// where the thing it belongs to stands, and what it turns about.
#[derive(Debug, Clone)]
pub struct Mover {
  /// Which mover it is.
  pub key: MoverKey,
  /// The number its model is known by.
  pub model: ModelId,
  /// The part alone, at all four levels of detail, in its resting place in the space of
  /// the thing it belongs to.
  pub chain: Arc<LodChain>,
  /// Where the thing it belongs to stands on the map: metres east, above the sea and
  /// south.
  pub place: [f64; 3],
  /// How that thing is turned about the vertical, in radians.
  pub turn: f64,
  /// A point on the axis the part turns about, in the thing's own space, in metres.
  pub pivot: Vec3,
  /// The direction of that axis, one metre long.
  pub axis: Vec3,
  /// How it moves.
  pub motion: Motion,
}

/// True when two parts are the same part built at two levels of detail.
fn same_part(one: &MovingPart, other: &MovingPart) -> bool {
  std::mem::discriminant(&one.motion) == std::mem::discriminant(&other.motion)
    && (one.pivot - other.pivot).length() < SAME_PIVOT
}

/// One moving part of a model as a model of its own at all four levels. A level that
/// does not build the part apart (a far-off door is part of its wall) is given the
/// nearest coarser or finer level's, so the part never goes missing while the thing it
/// belongs to is still drawn at a level without it.
fn part_alone(chain: &LodChain, part: &MovingPart) -> LodChain {
  let found: [Option<&MovingPart>; 4] = std::array::from_fn(|level| {
    chain
      .levels
      .get(level)
      .and_then(|model| model.moving.iter().find(|other| same_part(part, other)))
  });
  let levels = std::array::from_fn(|level| {
    let nearest = found
      .iter()
      .take(level + 1)
      .rev()
      .chain(found.iter().skip(level + 1))
      .find_map(|part| *part)
      .unwrap_or(part);

    Model {
      solid: nearest.mesh.clone(),
      sheets: nearest.sheets.clone(),
      ..Model::new()
    }
  });

  LodChain { levels }
}

impl Mover {
  /// Every moving part of what stands for one landmark, the landmark's things moved by
  /// `shift` metres (to the copy of the map being looked at).
  pub(super) fn of_site(site: &LandmarkSite, book: &ModelBook, shift: (f64, f64)) -> Vec<Self> {
    let mut movers = Vec::new();

    for (standing, stood) in site.standings.iter().enumerate() {
      // Only buildings have parts that turn.
      if !matches!(stood.subject, Subject::Building { .. }) {
        continue;
      }

      let Some((_, whole)) = stood.subject.chain(book) else {
        continue;
      };

      for (part, moving) in whole.levels[0].moving.iter().enumerate() {
        let name = format!("{}#{part}", stood.subject.name());
        let (model, chain) = book.extra(&name, |_| part_alone(&whole, moving));

        movers.push(Self {
          key: MoverKey {
            landmark: site.index,
            standing,
            part,
          },
          model,
          chain,
          place: [stood.x + shift.0, stood.y, stood.z + shift.1],
          turn: stood.turn,
          pivot: moving.pivot,
          axis: moving.axis,
          motion: moving.motion,
        });
      }
    }

    movers
  }

  /// The part as the frame draws it, turned `angle` radians about its axis from its
  /// resting place (a door shut, sails as they were built).
  #[must_use]
  pub fn loose(&self, angle: f64) -> LooseThing {
    // Turning about an axis through the pivot moves the part's origin by what the pivot
    // itself would have moved, the other way.
    let slid = (self.pivot - self.pivot.turned_about(self.axis, angle)).turned_y(self.turn);

    LooseThing {
      model: self.model,
      place: [
        self.place[0] + slid.x,
        self.place[1] + slid.y,
        self.place[2] + slid.z,
      ],
      turn: after(about(Vec3::Y, self.turn), about(self.axis, angle)).map(narrow),
      scale: 1.0,
      tint: [1.0; 3],
      leaf_tint: [1.0; 3],
      level: None,
    }
  }
}
