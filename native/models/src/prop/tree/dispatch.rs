//! Which builder makes which tree.

use crate::detail::Detail;
use crate::model::Model;
use crate::prop::prop::Prop;

use super::{broadleaf, conifer, deadwood, palm, toadstool};

/// The model of a tree or a piece of deadwood, or `None` for a prop that is neither.
/// Each builder answers only for its own species.
pub(in crate::prop) fn build(prop: &Prop, detail: Detail) -> Option<Model> {
  broadleaf::build(prop, detail)
    .or_else(|| conifer::build(prop, detail))
    .or_else(|| palm::build(prop, detail))
    .or_else(|| deadwood::build_log(prop, detail))
    .or_else(|| deadwood::build_stump(prop, detail))
    .or_else(|| toadstool::build(prop, detail))
}
