//! Grain follows the part: every wooden or barked part of every model says the way it
//! runs (`Vertex::along`), so the renderer can lay its grain along a leaning post, a
//! lying log or a curving limb instead of across it.

use models::{Detail, Lod, Mesh, Surface, model_names, named_model};

/// True for a surface whose grain has a direction: wood, planking and bark, and boards
/// laid as a floor, which are drawn as planking.
fn grained(surface: Surface) -> bool {
  matches!(
    surface.drawn_as(),
    Surface::Wood | Surface::Planking | Surface::Bark
  )
}

/// How many corners of grained parts in `mesh` there are, and how many say no way.
fn count(mesh: &Mesh) -> (usize, usize) {
  mesh
    .vertices
    .iter()
    .filter(|vertex| grained(vertex.surface))
    .fold((0, 0), |(all, unset), vertex| {
      (all + 1, unset + usize::from(vertex.along == [0.0; 3]))
    })
}

#[test]
fn every_wooden_or_barked_part_says_which_way_its_grain_runs() {
  let (mut corners, mut wrong) = (0, Vec::new());

  // A settlement is the sum of its parts, each of which is swept on its own.
  for name in model_names()
    .into_iter()
    .filter(|name| !name.starts_with("site/"))
  {
    let model = named_model(&name, Detail::new(Lod::Near, 1.0)).expect("a catalog name builds");
    let meshes = [&model.solid, &model.sheets].into_iter().chain(
      model
        .moving
        .iter()
        .flat_map(|part| [&part.mesh, &part.sheets]),
    );
    let (all, unset) = meshes
      .map(count)
      .fold((0, 0), |sum, (all, unset)| (sum.0 + all, sum.1 + unset));

    corners += all;

    if unset > 0 {
      wrong.push(format!(
        "{name}: {unset} of {all} corners of wood or bark have no grain"
      ));
    }
  }

  assert!(
    wrong.is_empty(),
    "{} models:\n{}",
    wrong.len(),
    wrong.join("\n")
  );
  assert!(
    corners > 100_000,
    "only {corners} corners of wood or bark were swept"
  );
}
