//! Settlements: every door can be walked to, and a layout is its seed's.
//!
//! `site_layouts.rs` holds the rules of what stands where and `site_density.rs` what
//! each kind of place must hold; every mesh of every settlement is checked in `sweep.rs`.

use models::{
  Collider, Detail, Lod, MarkerKind, Modelled, Site, SiteKind, WALKER_KNEE, WALKER_RADIUS,
};
use rules::interiors::climate::Climate;

use crate::site_ground::{SITES_SWEPT, every_site};
use crate::support::{real, whole};

/// Spacing of the points a settlement's ground is walked at, in metres: the narrowest
/// way between two things is a metre, less a walker's 0.84 m, which leaves 0.16.
const STEP: f64 = 0.15;

/// The share of the points of a settlement's ground, as a grid of `STEP`, that can be
/// walked to from `from`, and whether each of `wanted` was reached.
fn walked(
  site: &Site,
  colliders: &[Collider],
  from: (f64, f64),
  wanted: &[(f64, f64)],
) -> Vec<bool> {
  let (half_width, half_depth) = (site.width / 2.0 + 6.0, site.depth / 2.0 + 6.0);
  let columns = whole(half_width * 2.0 / STEP);
  let rows = whole(half_depth * 2.0 / STEP);
  let point = |column: usize, row: usize| {
    (
      -half_width + (real(column) + 0.5) * STEP,
      -half_depth + (real(row) + 0.5) * STEP,
    )
  };
  let cell = |x: f64, z: f64| {
    whole((x + half_width) / STEP).min(columns - 1)
      + whole((z + half_depth) / STEP).min(rows - 1) * columns
  };
  let mut open = vec![true; columns * rows];

  for collider in colliders {
    let (half_x, half_z) = collider.half_extent();
    let span = |middle: f64, half: f64, low: f64, count: usize| {
      let from = whole((middle - half - WALKER_RADIUS - low) / STEP);
      let to = whole(((middle + half + WALKER_RADIUS - low) / STEP).ceil()).min(count);

      from.min(to)..to
    };

    for row in span(collider.z, half_z, -half_depth, rows) {
      for column in span(collider.x, half_x, -half_width, columns) {
        let (x, z) = point(column, row);

        // What a walker on the ground steps onto (a floor, a doorstep: anything whose
        // top is no more than a knee up) does not stop it, nor does what begins over
        // its head (an upper storey's walls).
        if collider.base < 1.0
          && collider.base + collider.height > WALKER_KNEE
          && collider.blocks(x, z, WALKER_RADIUS)
        {
          open[row * columns + column] = false;
        }
      }
    }
  }

  let mut reached = vec![false; open.len()];
  let mut queue = vec![cell(from.0, from.1)];

  reached[queue[0]] = open[queue[0]];

  while let Some(at) = queue.pop() {
    let (column, row) = (at % columns, at / columns);
    let near = [
      (column > 0).then(|| at - 1),
      (column + 1 < columns).then(|| at + 1),
      (row > 0).then(|| at - columns),
      (row + 1 < rows).then(|| at + columns),
    ];

    for next in near.into_iter().flatten() {
      if reached[at] && open[next] && !reached[next] {
        reached[next] = true;
        queue.push(next);
      }
    }
  }

  wanted.iter().map(|&(x, z)| reached[cell(x, z)]).collect()
}

#[test]
fn every_door_in_a_settlement_can_be_walked_to_from_outside_its_gate() {
  let (mut doors, mut sites) = (0, 0);

  for (name, site) in every_site() {
    // The layout's own outlines and doorsteps: no house is built to walk a town.
    let outside = site.doorsteps();
    // Outside the gate: beyond the south side, on the middle line.
    let from = if site.kind == SiteKind::Harbour {
      (0.0, -12.0)
    } else {
      (0.0, site.depth / 2.0 + 5.0)
    };
    let reached = walked(site, &site.outdoor_colliders(), from, &outside);

    assert!(!outside.is_empty(), "{name}: no doors");

    for (at, &(x, z)) in outside.iter().enumerate() {
      assert!(
        reached[at],
        "{name}: the door at {x:.1},{z:.1} cannot be walked to from the gate"
      );
      doors += 1;
    }

    sites += 1;
  }

  assert_eq!(sites, SITES_SWEPT, "settlements walked");
  assert!(doors > 7_000, "only {doors} doors were walked to");
}

#[test]
fn a_layouts_own_outlines_and_doorsteps_are_those_its_whole_model_carries() {
  for kind in SiteKind::ALL {
    let site = Site::of(kind, 733);
    let model = site.model(Detail::stock(Lod::Far));
    let mut markers: Vec<(f64, f64)> = model
      .markers
      .iter()
      .filter(|marker| marker.kind == MarkerKind::Entrance)
      .map(|marker| (marker.at.x, marker.at.z))
      .collect();
    let mut doorsteps = site.doorsteps();
    let order = |a: &(f64, f64), b: &(f64, f64)| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1));

    markers.sort_by(order);
    doorsteps.sort_by(order);
    assert_eq!(markers.len(), doorsteps.len(), "{}: doors", kind.name());

    for (marker, doorstep) in markers.iter().zip(&doorsteps) {
      assert!(
        (marker.0 - doorstep.0).hypot(marker.1 - doorstep.1) < 1e-6,
        "{}: a doorstep at {doorstep:?} where the model marks {marker:?}",
        kind.name()
      );
    }

    // Every outline out of doors is one the model carries; the model has the
    // furniture's besides.
    let outdoors = site.outdoor_colliders();

    assert!(!outdoors.is_empty() && outdoors.len() <= model.colliders.len());

    for collider in &outdoors {
      assert!(
        model.colliders.iter().any(|other| {
          (other.x - collider.x).hypot(other.z - collider.z) < 1e-6
            && other.half_extent() == collider.half_extent()
        }),
        "{}: an outline at {:.2},{:.2} the model does not carry",
        kind.name(),
        collider.x,
        collider.z
      );
    }
  }
}

#[test]
fn a_settlement_is_the_same_from_the_same_seed_and_differs_from_another() {
  for kind in SiteKind::ALL {
    assert_eq!(
      Site::of(kind, 733),
      Site::of(kind, 733),
      "{}: the same seed",
      kind.name()
    );
  }

  for climate in [Climate::Temperate, Climate::Arid] {
    assert_ne!(Site::village(1, climate), Site::village(2, climate));
    assert_ne!(Site::town(1, climate), Site::town(2, climate));
  }

  assert_ne!(Site::keep(1), Site::keep(2));
  assert_ne!(Site::citadel(1), Site::citadel(2));
}
