//! Every model there is, under one number each.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use models::{LodChain, Modelled, PROP_VARIANTS, Prop, PropSpecies};
use render::ModelId;

use super::making::Making;

/// How many individuals of each prop species there are, as a count of places.
const VARIANTS: usize = PROP_VARIANTS as usize;

/// Every model the land is drawn from, each under the number the renderer knows it by and
/// built, at all four levels of detail, the first time it is asked for. Building is
/// shared: two chunks that ask for the same oak at once wait for one build.
///
/// The numbers: the props first, species by species in `PropSpecies::ALL`'s order with
/// its [`PROP_VARIANTS`] individuals side by side; then whatever [`ModelBook::extra`] is
/// given, in the order it is given.
pub struct ModelBook {
  /// How generous the models are built: `models::Detail::quality`, 1 the stock budget.
  quality: f64,
  /// Each prop individual, at `species * VARIANTS + variant`.
  props: Vec<OnceLock<Arc<LodChain>>>,
  /// Everything else, by the name it was first asked for under: its number, counted on
  /// from the props', and its model once built.
  extras: Mutex<BTreeMap<String, Extra>>,
}

/// One model that is not a prop: its number and, once built, its levels.
type Extra = (ModelId, Arc<OnceLock<Arc<LodChain>>>);

impl ModelBook {
  /// A book whose models are built at `quality` (1 is the stock triangle budget, 2 about
  /// twice the triangles).
  #[must_use]
  pub fn new(quality: f64) -> Self {
    Self {
      quality,
      props: (0..PropSpecies::ALL.len() * VARIANTS)
        .map(|_| OnceLock::new())
        .collect(),
      extras: Mutex::new(BTreeMap::new()),
    }
  }

  /// How generous the models are built: 1 is the stock triangle budget.
  #[must_use]
  pub fn quality(&self) -> f64 {
    self.quality
  }

  /// The number and the model of anything that is not a prop, under a name of the
  /// caller's choosing: the same name always gives the same number and the same model.
  /// `build` is called the first time the name is asked for, with the book's quality, and
  /// only once however many threads ask at the same moment.
  pub fn extra(&self, name: &str, build: impl FnOnce(f64) -> LodChain) -> (ModelId, Arc<LodChain>) {
    let (id, cell) = {
      // A thread that panicked while holding the list left it whole: an entry is added in
      // one step.
      let mut extras = self.extras.lock().unwrap_or_else(PoisonError::into_inner);
      let next = Self::prop_count().saturating_add(u32::try_from(extras.len()).unwrap_or(u32::MAX));
      let (id, cell) = extras
        .entry(name.to_owned())
        .or_insert_with(|| (ModelId(next), Arc::new(OnceLock::new())));

      (*id, Arc::clone(cell))
    };
    let chain = cell.get_or_init(|| Arc::new(build(self.quality)));

    (id, Arc::clone(chain))
  }

  /// The number and the model of anything that is not a prop, as [`ModelBook::extra`]
  /// gives them, if the model has been built already; `None` if it has not, and nothing
  /// is built.
  #[must_use]
  pub fn extra_built(&self, name: &str) -> Option<(ModelId, Arc<LodChain>)> {
    let extras = self.extras.lock().unwrap_or_else(PoisonError::into_inner);
    let (id, cell) = extras.get(name)?;

    cell.get().map(|chain| (*id, Arc::clone(chain)))
  }

  /// How many numbers the props take: the first number free for anything else.
  #[must_use]
  pub fn prop_count() -> u32 {
    // Thirty species of eight individuals.
    u32::try_from(PropSpecies::ALL.len() * VARIANTS).unwrap_or(u32::MAX)
  }

  /// The number and the model of one prop individual, building the model if this is the
  /// first time it is asked for and `making` lets it be built. `None` for a species or a
  /// variant there is not, or for a model not built when `making` is
  /// [`Making::OnlyBuilt`].
  #[must_use]
  pub fn prop(&self, prop: Prop, making: Making) -> Option<(ModelId, Arc<LodChain>)> {
    let species = PropSpecies::ALL
      .iter()
      .position(|known| *known == prop.species)?;
    let place = species * VARIANTS + usize::try_from(prop.variant % PROP_VARIANTS).ok()?;
    let cell = self.props.get(place)?;
    let chain = match making {
      Making::Build => cell.get_or_init(|| Arc::new(prop.lods(self.quality))),
      Making::OnlyBuilt => cell.get()?,
    };

    Some((ModelId(u32::try_from(place).ok()?), Arc::clone(chain)))
  }
}
