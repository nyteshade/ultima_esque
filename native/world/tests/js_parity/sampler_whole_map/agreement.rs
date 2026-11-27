//! The sweep itself.

use super::whole_map_fixture::WholeMapFixture;
use fixture_support::repository_root;
use std::collections::BTreeMap;
use world::checksum::sha256_hex;
use world::{World, WorldSampler};

/// Sweeps in the fixture: on every vertex, inside every cell, and inside every cell
/// moved whole maps away.
const PASSES: u64 = 3;

/// Bytes one sample adds to a row: two float64 answers and two byte answers. Same value
/// as `SAMPLE_BYTES` in `tools/fixtures/cases/sampler-whole-map.cases.mjs`.
const SAMPLE_BYTES: usize = 18;

/// How many differing rows a failure names before it only counts them.
const SHOWN_ROWS: usize = 8;

#[test]
fn the_rust_sampler_agrees_with_javascript_over_the_whole_map() {
  let fixture = WholeMapFixture::read();
  let world = World::load(&repository_root().join(&fixture.world_dir)).unwrap();
  let files = &world.manifest.files;
  let world_files = BTreeMap::from([
    ("heights".to_owned(), files.heights.sha256.clone()),
    ("materials".to_owned(), files.materials.sha256.clone()),
    ("props".to_owned(), files.props.sha256.clone()),
    ("walk".to_owned(), files.walk.sha256.clone()),
  ]);

  assert_eq!(
    fixture.world_files, world_files,
    "the fixture was made from a different world. Run \"npm run fixtures\"."
  );
  assert_eq!(fixture.sample_bytes, SAMPLE_BYTES);
  assert_eq!(
    (fixture.vertex_width, fixture.vertex_height),
    (world.manifest.vertex_width, world.manifest.vertex_height)
  );

  // A sweep takes one sample in every vertex cell of the world, whatever its size.
  let samples_per_pass =
    u64::from(world.manifest.vertex_width) * u64::from(world.manifest.vertex_height);
  let sampler = WorldSampler::new(&world).unwrap();
  let mut swept = 0;
  let mut differing = Vec::new();

  for pass in &fixture.passes {
    assert_eq!(
      pass.samples, samples_per_pass,
      "samples in sweep {}",
      pass.name
    );

    for (iy, digest) in (0..fixture.vertex_height).zip(&pass.row_digests) {
      let row = pass.row(&fixture, &sampler, iy);

      if sha256_hex(&row) != *digest {
        differing.push(format!("{} row {iy}", pass.name));
      }

      swept += row.len() / SAMPLE_BYTES;
    }
  }

  assert_eq!(u64::try_from(fixture.passes.len()).unwrap(), PASSES);
  assert_eq!(u64::try_from(swept).unwrap(), samples_per_pass * PASSES);
  assert!(
    differing.is_empty(),
    "{} rows of sampler answers differ from JavaScript. First {}: {:?}",
    differing.len(),
    differing.len().min(SHOWN_ROWS),
    &differing[..differing.len().min(SHOWN_ROWS)],
  );
}
