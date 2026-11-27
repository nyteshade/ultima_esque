//! A tomb chest and the figures carved on it, one job per file: the chest with its
//! arcade, the recumbent effigy, the beast at its feet, the mourners in the niches, and
//! the canon of proportions the figures are carved to.

mod beast;
mod canon;
mod effigy;
mod effigy_limbs;
mod limb;
mod tomb;
mod weeper;

pub(in crate::furniture) use tomb::{tomb, tomb_extent};
