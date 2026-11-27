//! A part of something standing on the land that turns: a door, a mill's sails, a
//! lighthouse's lamp.

use std::sync::Arc;

use models::{Lod, LodChain, Model, Motion, MovingPart, Vec3};
use render::{LooseThing, ModelId, narrow};

use super::found::Found;
use super::landmark_site::LandmarkSite;
use super::making::Making;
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

/// One moving part of a model as a model of its own at every rung of its chain. A rung
/// that does not build the part apart (a far-off door is part of its wall) is given the
/// nearest coarser or finer rung's, so the part never goes missing while the thing it
/// belongs to is still drawn at a rung without it.
pub(super) fn part_alone(chain: &LodChain, part: &MovingPart) -> LodChain {
  let found: [Option<&MovingPart>; LodChain::RUNGS] = std::array::from_fn(|rung| {
    chain
      .rung(rung)
      .moving
      .iter()
      .find(|other| same_part(part, other))
  });
  let alone = |rung: usize| {
    let nearest = found
      .iter()
      .take(rung + 1)
      .rev()
      .chain(found.iter().skip(rung + 1))
      .find_map(|part| *part)
      .unwrap_or(part);

    Model {
      solid: nearest.mesh.clone(),
      sheets: nearest.sheets.clone(),
      ..Model::new()
    }
  };

  LodChain {
    levels: Lod::ALL.map(|lod| alone(LodChain::rung_of(lod))),
    // A chain built without its rungs between levels gives its part none either.
    between: Lod::ALL
      .iter()
      .take(chain.between.len())
      .map(|lod| alone(LodChain::rung_of(*lod) + 1))
      .collect(),
  }
}

impl Mover {
  /// The part `moving` of `whole` as a model of its own, under `name`, built if `making`
  /// lets it be: `None` when it is not built yet and `making` is [`Making::OnlyBuilt`].
  fn part_model(
    book: &ModelBook,
    name: &str,
    whole: &LodChain,
    moving: &MovingPart,
    making: Making,
  ) -> Option<(ModelId, Arc<LodChain>)> {
    match making {
      Making::Build => Some(book.extra(name, |_| part_alone(whole, moving))),
      Making::OnlyBuilt => book.extra_built(name),
    }
  }

  /// Every moving part of what stands for one landmark, the landmark's things moved by
  /// `shift` metres (to the copy of the map being looked at).
  ///
  /// A building's model not built is built if `making` lets it, and otherwise left out,
  /// and the answer is then not whole.
  pub(super) fn of_site(
    site: &LandmarkSite,
    book: &ModelBook,
    shift: (f64, f64),
    making: Making,
  ) -> Found<Vec<Self>> {
    let mut movers = Vec::new();
    let mut all_built = true;

    for (standing, stood) in site.standings.iter().enumerate() {
      // Only buildings have parts that turn.
      if !matches!(stood.subject, Subject::Building { .. }) {
        continue;
      }

      let Some((_, whole)) = stood.subject.chain_by(book, making) else {
        all_built &= making == Making::Build;
        continue;
      };

      for (part, moving) in whole.levels[0].moving.iter().enumerate() {
        let name = format!("{}#{part}", stood.subject.name());
        // The part alone is a model of its own, built the first time it is asked for. A
        // frame's own thread asks only for what is built: building one here is what made
        // a frame in a town take 50 ms.
        let Some((model, chain)) = Self::part_model(book, &name, &whole, moving, making) else {
          all_built = false;
          continue;
        };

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

    Found {
      items: movers,
      whole: all_built,
    }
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
