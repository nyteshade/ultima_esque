//! The list of every model there is, by name, with what each costs to draw.

mod catalog_entry;
mod subjects;

pub use catalog_entry::CatalogEntry;
pub use subjects::{catalog, model_names, named_ladder, named_lods, named_model};
