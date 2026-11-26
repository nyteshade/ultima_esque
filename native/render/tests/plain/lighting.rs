//! The ground, the avatar, the water and the bubbles are lit by one function.

use std::fs;
use std::path::{Path, PathBuf};

/// The shaders of everything that is lit by the sun and the sky: the ground, the avatar,
/// the water's surface and a diver's bubbles.
const LIT_SURFACES: [&str; 4] = [
  "terrain/terrain.wgsl",
  "figure/figure.wgsl",
  "water/water.wgsl",
  "water/bubbles.wgsl",
];

/// The one file that says how a surface is lit.
const LIGHTING: &str = "scene/glossy.wgsl";

/// Every `.wgsl` file under `folder`.
fn shaders_in(folder: &Path, found: &mut Vec<PathBuf>) {
  for path in fs::read_dir(folder)
    .unwrap()
    .flatten()
    .map(|entry| entry.path())
  {
    if path.is_dir() {
      shaders_in(&path, found);
    } else if path
      .extension()
      .is_some_and(|extension| extension == "wgsl")
    {
      found.push(path);
    }
  }
}

#[test]
fn every_lit_surface_is_lit_by_the_one_function_three_js_lights_them_all_by() {
  let source = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
  let mut shaders = Vec::new();

  shaders_in(&source, &mut shaders);

  // One definition of how a surface is lit and hazed, in the one file, and no second way.
  let defining: Vec<String> = shaders
    .iter()
    .filter(|path| fs::read_to_string(path).unwrap().contains("lit_and_hazed("))
    .filter(|path| {
      fs::read_to_string(path)
        .unwrap()
        .lines()
        .any(|line| line.starts_with("fn ") && line.contains("lit_and_hazed("))
    })
    .map(|path| path.strip_prefix(&source).unwrap().display().to_string())
    .collect();

  assert_eq!(
    defining,
    [LIGHTING],
    "files that define a lighting function"
  );

  let lighting = fs::read_to_string(source.join(LIGHTING)).unwrap();
  let definitions = lighting
    .lines()
    .filter(|line| line.starts_with("fn ") && line.contains("lit_and_hazed("))
    .count();

  assert_eq!(definitions, 1, "lighting functions in {LIGHTING}");
  // It is the whole of three.js's model: the mirrored share comes off the matt light of
  // the sun and of the sky, and the highlight is added.
  for part in [
    "mirroring(",
    "highlight(",
    "1.0 - facets.away",
    "1.0 - mirrored",
  ] {
    assert!(lighting.contains(part), "{LIGHTING} has no {part}");
  }

  for surface in LIT_SURFACES {
    let text = fs::read_to_string(source.join(surface)).unwrap();
    let calls = text
      .lines()
      .filter(|line| !line.trim_start().starts_with("//"))
      .filter(|line| line.contains("lit_and_hazed("))
      .count();

    assert_eq!(calls, 1, "{surface} calls the lighting function");
    assert!(
      !text.contains("glossy_lit_and_hazed"),
      "{surface} calls a lighting function of its own kind"
    );
  }

  assert!(
    shaders.len() >= 20,
    "only {} shaders were read",
    shaders.len()
  );
}
