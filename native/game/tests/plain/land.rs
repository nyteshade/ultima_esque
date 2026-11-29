//! What stands on the land: the props of a chunk as the renderer is handed them.

use std::collections::BTreeSet;
use std::f64::consts::FRAC_1_SQRT_2;

use game::{DetailChoice, Land, Making, ModelBook, Options, Subject};
use models::{PROP_VARIANTS, Prop, PropSpecies};
use render::{ChunkCoord, ThingSource};

use crate::meridian::meridian;
use crate::places::{chunk_holding, chunk_meters, chunks_across, first_of_model};

#[test]
fn every_prop_record_of_a_chunk_becomes_one_thing_drawn_from_a_model_the_chunk_hands_over() {
  let world = meridian();
  let land = Land::new(world.clone(), 1.0);
  let (mut swept, mut planted, mut untouched) = (0, 0, 0);
  let chunk_meters = chunk_meters();
  // A column of chunks from the north edge to the south, through the first town the
  // manifest lists (whose streets are planted with trees) and across sea, forest and
  // farmland.
  let (_, town) = first_of_model("town");
  let column = chunk_holding(town.x, town.y).cx;

  for cy in 0..chunks_across().1 {
    let chunk = ChunkCoord { cx: column, cy };
    let things = land.chunk(chunk).unwrap();
    let records = world.chunk_props(chunk.cx, chunk.cy).unwrap();
    let handed: BTreeSet<_> = things.models.iter().map(|(id, _chain)| *id).collect();

    // Things drawn from the prop models come from two places: the world's records, and the
    // trees a settlement plants in its own yards and streets. The planted ones are counted
    // from the settlements themselves, each in the one chunk its own place is in.
    let middle = (
      (f64::from(chunk.cx) + 0.5) * chunk_meters,
      (f64::from(chunk.cy) + 0.5) * chunk_meters,
    );
    let corner = (
      f64::from(chunk.cx) * chunk_meters,
      f64::from(chunk.cy) * chunk_meters,
    );
    let near = land
      .sites_near(middle.0, middle.1, chunk_meters * FRAC_1_SQRT_2)
      .unwrap();
    let planted_here = near
      .iter()
      .flat_map(|site| {
        site
          .site
          .standings
          .iter()
          .map(move |stood| (stood, site.shift))
      })
      .filter(|(stood, shift)| {
        matches!(stood.subject, Subject::Prop(_))
          && (0.0..chunk_meters).contains(&(stood.x + shift.0 - corner.0))
          && (0.0..chunk_meters).contains(&(stood.z + shift.1 - corner.1))
      })
      .count();
    let of_prop_models = things
      .things
      .iter()
      .filter(|thing| thing.model.0 < ModelBook::prop_count())
      .count();
    // What is left came from records. A record the world scattered where a settlement
    // now stands is left out, so with no settlement near every record is drawn.
    let props = of_prop_models - planted_here;

    if near.is_empty() {
      assert_eq!(props, records.len(), "chunk {column},{cy}");
      untouched += 1;
    } else {
      assert!(props <= records.len(), "chunk {column},{cy}");
    }

    assert_eq!(
      handed.len(),
      things.models.len(),
      "a model handed over twice"
    );

    for thing in &things.things {
      assert!(
        handed.contains(&thing.model),
        "a thing of a model not handed over"
      );

      if thing.model.0 >= ModelBook::prop_count() {
        continue;
      }

      // Within its chunk.
      let inside = |along: f32| (0.0..chunk_meters).contains(&f64::from(along));

      assert!(inside(thing.place[0]) && inside(thing.place[2]));
      // A unit quaternion about the vertical.
      let [x, y, z, w] = thing.turn;

      assert!(x == 0.0 && z == 0.0 && (y * y + w * w - 1.0).abs() < 1e-5);
    }

    swept += props;
    planted += planted_here;
  }

  // The column holds thousands of props: a sweep that read none proves nothing.
  assert!(swept > 5_000, "{swept} props swept");
  // And it meets both cases: chunks no settlement reaches, and trees a settlement planted.
  assert!(
    untouched > 0 && planted > 0,
    "{untouched} chunks, {planted} trees"
  );
}

#[test]
fn the_same_chunk_asked_twice_gives_the_same_things_and_shares_its_models() {
  let land = Land::new(meridian(), 1.0);
  let chunk = ChunkCoord { cx: 6, cy: 4 };
  let (first, second) = (land.chunk(chunk).unwrap(), land.chunk(chunk).unwrap());

  assert_eq!(first.things, second.things);

  for ((id, chain), (again, same)) in first.models.iter().zip(&second.models) {
    assert_eq!(id, again);
    // Built once, shared after.
    assert!(std::sync::Arc::ptr_eq(chain, same));
  }
}

#[test]
fn every_prop_individual_has_its_own_number_and_a_model_at_four_levels() {
  let book = ModelBook::new(1.0);
  let mut numbers = BTreeSet::new();

  for species in PropSpecies::ALL {
    for variant in 0..PROP_VARIANTS {
      let (id, chain) = book.prop(Prop { species, variant }, Making::Build).unwrap();

      assert!(numbers.insert(id), "{species:?} {variant} shares a number");
      // The finest level of everything has something to draw.
      assert!(
        chain.levels[0].triangle_count() > 0,
        "{species:?} {variant}"
      );
      // No level has more triangles than the one before it.
      let counts = chain.triangle_counts();

      assert!(
        counts.windows(2).all(|pair| pair[0] >= pair[1]),
        "{species:?}: {counts:?}"
      );
    }
  }

  assert_eq!(numbers.len(), 240);
  assert_eq!(ModelBook::prop_count(), 240);
}

#[test]
fn the_choices_about_the_land_are_read_and_checked() {
  let read = |arguments: &[&str]| Options::from_arguments(arguments.iter().map(|&a| a.to_owned()));
  let stock = read(&[]).unwrap().land;

  assert_eq!(
    (stock.quality, stock.detail, stock.bare),
    (None, DetailChoice::Own, false)
  );
  assert_eq!(
    (stock.model, stock.level, stock.turn_degrees),
    (None, None, 0.0)
  );

  let asked = read(&[
    "--quality",
    "2",
    "--detail",
    "0.5",
    "--bare",
    "--model",
    "prop/broadleaf_a",
    "--level",
    "3",
    "--turn",
    "45",
  ])
  .unwrap()
  .land;

  assert_eq!(
    (asked.quality, asked.detail, asked.bare),
    (Some(2.0), DetailChoice::Fixed(0.5), true)
  );
  assert_eq!(
    read(&["--detail", "auto"]).unwrap().land.detail,
    DetailChoice::Steady
  );
  // The window steers its own detail; a bench and a screenshot keep the stock one.
  assert!(
    DetailChoice::Own.governor(true).is_some() && DetailChoice::Own.governor(false).is_none()
  );
  assert!(DetailChoice::Fixed(2.0).governor(true).is_none());
  assert!(DetailChoice::Steady.governor(false).is_some());
  assert_eq!(asked.model.as_deref(), Some("prop/broadleaf_a"));
  assert_eq!((asked.level, asked.turn_degrees), (Some(3), 45.0));

  for wrong in [
    &["--quality", "0"][..],
    &["--quality", "17"],
    &["--detail", "-1"],
    &["--detail", "5"],
    &["--detail", "often"],
    &["--level", "4"],
    &["--level", "1.5"],
    &["--model"],
  ] {
    let error = read(wrong).unwrap_err().to_string();

    assert!(
      error.contains(wrong[0]) && error.contains("expected"),
      "{error}"
    );
  }
}

#[test]
fn the_window_builds_its_models_at_twice_the_triangles_and_a_picture_at_the_stock_budget() {
  let read = |arguments: &[&str]| Options::from_arguments(arguments.iter().map(|&a| a.to_owned()));
  let quality = |line: &str| read(&line.split_whitespace().collect::<Vec<_>>()).unwrap();

  // Nothing asked: the window's own is 2, a screenshot's and a bench's own is 1.
  let window = quality("");
  let picture = quality("--screenshot out.png");
  let bench = quality("--bench route.json");

  assert_eq!(window.land.quality, None);
  assert_eq!(
    window.land.quality_in(&window.mode).to_bits(),
    2.0_f64.to_bits()
  );
  assert_eq!(
    picture.land.quality_in(&picture.mode).to_bits(),
    1.0_f64.to_bits()
  );
  assert_eq!(
    bench.land.quality_in(&bench.mode).to_bits(),
    1.0_f64.to_bits()
  );
  // The sound with no picture is a picture's run: the stock budget.
  let sound = quality("--render-sound out.wav");

  assert_eq!(
    sound.land.quality_in(&sound.mode).to_bits(),
    1.0_f64.to_bits()
  );

  // `--quality` overrides the mode's own in every mode.
  for line in [
    "--quality 1.5",
    "--screenshot out.png --quality 1.5",
    "--bench route.json --quality 1.5",
    "--render-sound out.wav --quality 1.5",
  ] {
    let asked = quality(line);

    assert_eq!(
      asked.land.quality_in(&asked.mode).to_bits(),
      1.5_f64.to_bits(),
      "{line}"
    );
  }
}
