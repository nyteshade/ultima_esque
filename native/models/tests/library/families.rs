//! The families the model library's sweeping tests are split by: one test per family,
//! so each can be brought to a rule on its own.

use models::{Detail, LodChain, Model, model_names, named_lods};

/// The catalog names of the trees and deadwood among the props.
pub(crate) const TREES: [&str; 13] = [
  "prop/conifer_a",
  "prop/conifer_b",
  "prop/conifer_snow_a",
  "prop/broadleaf_a",
  "prop/broadleaf_b",
  "prop/jungle_a",
  "prop/acacia_a",
  "prop/palm_a",
  "prop/deadtree_a",
  "prop/log_a",
  "prop/stump_a",
  "prop/toadstool_a",
  "prop/toadstool_b",
];

/// Fails, listing every departure, unless `departures` finds none between each rung of
/// detail and the next (the four levels and the rung between each two, as a renderer
/// walks them) of every model whose catalog name `belongs`. `departures` is given the
/// model's name, how the coarser rung is built and the two models, and answers `None`
/// for a pair it cannot judge (too small on screen); `fewest` is how many pairs must
/// have been judged, so a sweep that compares nothing cannot pass.
pub(crate) fn assert_neighbouring_levels_agree(
  belongs: impl Fn(&str) -> bool,
  fewest: usize,
  departures: impl Fn(&str, Detail, &Model, &Model) -> Option<Vec<String>>,
) {
  let (mut found, mut compared) = (Vec::new(), 0);

  for name in model_names().into_iter().filter(|name| belongs(name)) {
    let chain = named_lods(&name, 1.0).expect("a catalog name builds");

    for rung in 1..LodChain::RUNGS {
      if let Some(mut departures) = departures(
        &name,
        LodChain::rung_detail(rung, 1.0),
        chain.rung(rung - 1),
        chain.rung(rung),
      ) {
        compared += 1;
        found.append(&mut departures);
      }
    }
  }

  assert!(
    found.is_empty(),
    "{} departures:\n{}",
    found.len(),
    found.join("\n")
  );
  assert!(
    compared >= fewest,
    "only {compared} pairs of levels compared"
  );
}

/// How a departure names the rung it is found at: its level, and "+" for the rung
/// between that level and the next.
pub(crate) fn rung_name(rung: Detail) -> String {
  format!(
    "{:?}{}",
    rung.lod,
    if rung.coarser > 1.0 { "+" } else { "" }
  )
}
