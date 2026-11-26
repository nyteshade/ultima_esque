//! The floes the picture shows against the floes the avatar stands on.
//!
//! The water's shader cannot be run here, so this reads the floe map as the shader is
//! written to read it: the texels `SeaGroup` uploads (`rules::textures`), blended between
//! as a GPU blends them, at the places water.wgsl looks them up (east over the pattern's
//! size plus half a texel; south likewise, turned over, as `as_painted` turns it). It holds
//! that reading to `rules::sea_ice::sea_ice_at`, which collision asks. That the shader does
//! read it so is checked by looking at a picture of the ice taken from straight above, set
//! beside the same rule pixel by pixel.

use rules::sea_ice::{
  FLOE_EDGE_WIDTH, FLOE_EDGES, FLOE_FADE_IN, FLOE_WEIGHTS, floe_spans, ice_cover, sea_ice_at,
};
use rules::textures::{CLOUD_SHADE_TEXELS, cloud_shade_pixel, painted};
use rules::tide_height::TIDE_REACH;
use rules::water_surface::Sea;
use rules::{Collision, Surface};
use world::WorldSampler;
use world::noise::smoothstep;

use super::meridian::meridian;

/// How far Meridian runs before it wraps, in meters, and the side of one of its tiles.
const MERIDIAN_METERS: f64 = 5120.0;
/// See [`MERIDIAN_METERS`].
const TILE_METERS: f64 = 10.0;

/// Ice over more than this share of the water bears weight. Same value as the `> 0.5` in
/// `footingAt` of collision.js.
const BEARING_ICE: f64 = 0.5;

/// How far the map read from its texels may be from the pattern itself, 0–1: half a byte
/// for the rounding of each texel, and the bend of the pattern between two texels a
/// little over a meter apart, which was measured at under 0.004 over these samples.
const MAP_TOLERANCE: f64 = 0.006;

/// A floe's edge is [`FLOE_EDGE_WIDTH`] of map value wide, so within that tolerance of it
/// the picture and the rule may put the edge a hand's breadth apart. Samples whose ice the
/// rule puts this far from bearing or not bearing must agree.
const CLEAR_OF_THE_EDGE: f64 = 0.45;

/// The floe map's texels as they are uploaded: one gray byte each, rows as painted.
struct FloeMap {
  /// The texels, row by row.
  texels: Vec<u8>,
}

impl FloeMap {
  /// The map `SeaGroup` paints.
  fn painted() -> Self {
    Self {
      texels: painted(CLOUD_SHADE_TEXELS, |u, v| [cloud_shade_pixel(u, v)]),
    }
  }

  /// One texel, 0–1, with the column and the row wrapped as a repeating sampler wraps them.
  fn texel(&self, column: f64, row: f64) -> f64 {
    let side = f64::from(CLOUD_SHADE_TEXELS);
    let at = row.rem_euclid(side) * side + column.rem_euclid(side);
    #[expect(
      clippy::cast_possible_truncation,
      clippy::cast_sign_loss,
      reason = "a whole number from 0 to one less than the texture's texels"
    )]
    let at = at as usize;

    f64::from(self.texels[at]) / 255.0
  }

  /// What a blending, repeating sampler reads at `u` across and `v` down the texture as it
  /// is stored: a texel's own value at its middle, and a blend of the four round it
  /// elsewhere.
  fn sampled(&self, u: f64, v: f64) -> f64 {
    let side = f64::from(CLOUD_SHADE_TEXELS);
    let (x, y) = (u * side - 0.5, v * side - 0.5);
    let (column, row) = (x.floor(), y.floor());
    let (across, down) = (x - column, y - row);
    let upper = self.texel(column, row) * (1.0 - across) + self.texel(column + 1.0, row) * across;
    let lower =
      self.texel(column, row + 1.0) * (1.0 - across) + self.texel(column + 1.0, row + 1.0) * across;

    upper * (1.0 - down) + lower * down
  }

  /// The floe map at a place, as water.wgsl adds it up: `(patches, floes)`.
  fn drawn(&self, east: f64, south: f64) -> (f64, f64) {
    let half_texel = 0.5 / f64::from(CLOUD_SHADE_TEXELS);
    let across = floe_spans(MERIDIAN_METERS);
    let along = floe_spans(MERIDIAN_METERS);
    let icy = ice_cover(south, MERIDIAN_METERS);
    let mut patches = 0.0;

    for layer in 0..2 {
      // `place / FLOE_SPANS[layer] + (half, -half)`, then `as_painted`.
      let u = east / across[layer] + half_texel;
      let v = 1.0 - (south / along[layer] - half_texel);

      patches += FLOE_WEIGHTS[layer] * self.sampled(u, v);
    }

    let edge = FLOE_EDGES[0] + (FLOE_EDGES[1] - FLOE_EDGES[0]) * icy;

    (
      patches,
      smoothstep(edge, edge + FLOE_EDGE_WIDTH, patches) * smoothstep(0.0, FLOE_FADE_IN, icy),
    )
  }
}

/// The map value the rule works out at a place, before the floe's edge is cut from it.
fn ruled_patches(east: f64, south: f64) -> f64 {
  let across = floe_spans(MERIDIAN_METERS);
  let along = floe_spans(MERIDIAN_METERS);

  (0..2)
    .map(|layer| {
      let v = south / along[layer];

      FLOE_WEIGHTS[layer]
        * rules::sea_ice::floe_pattern(east / across[layer], 1.0 - (v - v.floor()))
    })
    .sum()
}

/// Places over the northern and the southern ice, in meters: a lattice of odd spacing, so
/// that it falls on no texel's grid, either side of both of the map's seams and well out
/// on the far side of each.
fn samples() -> Vec<(f64, f64)> {
  let mut places = Vec::new();

  for column in 0..90 {
    for row in 0..90 {
      // From 260 m west of the map's west edge to 260 m east of it, and the same about
      // its east edge; from the south pole's ice, over the seam, to the north pole's.
      let east = -260.0 + f64::from(column) * 5.87;
      let south = -700.0 + f64::from(row) * 15.73;

      places.push((east, south));
      places.push((east + MERIDIAN_METERS, south));
      places.push((east + 2437.0, south + MERIDIAN_METERS));
    }
  }

  places
}

#[test]
fn the_map_the_picture_reads_is_the_pattern_the_rule_works_out() {
  let map = FloeMap::painted();
  let mut worst: f64 = 0.0;

  for (east, south) in samples() {
    let (drawn, _) = map.drawn(east, south);

    worst = worst.max((drawn - ruled_patches(east, south)).abs());
  }

  assert!(worst < MAP_TOLERANCE, "the map is off by up to {worst}");

  // At a texel's own corner the lookup is that texel alone: the half texel is what makes
  // the place the rule asks about and the place the picture reads the same.
  let across = floe_spans(MERIDIAN_METERS)[0];
  let texel = across / f64::from(CLOUD_SHADE_TEXELS);
  let (drawn, _) = map.drawn(37.0 * texel, -91.0 * texel);
  let byte = 0.5 / 255.0;

  assert!((drawn - ruled_patches(37.0 * texel, -91.0 * texel)).abs() <= byte + 1e-12);
}

#[test]
fn where_the_picture_shows_a_floe_the_avatar_has_ice_to_stand_on_across_both_seams() {
  let world = meridian();
  let sampler = WorldSampler::new(world).unwrap();
  let collision = Collision::new(world, &sampler).unwrap();
  let map = FloeMap::painted();
  // Where a floe is does not turn on the moment; any will do.
  let sea = Sea::of(&world.manifest, 0.0, 0.0);
  let (mut over_the_sea, mut on_ice, mut differing, mut near_an_edge) = (0, 0, 0, 0);

  for (east, south) in samples() {
    let (x, y) = (east / TILE_METERS, south / TILE_METERS);

    // Ice is only drawn, and only stood on, over the sea.
    if sampler.height_at(x, y) >= world.manifest.sea_level {
      continue;
    }

    over_the_sea += 1;

    let (_, drawn) = map.drawn(east, south);
    let ruled = sea_ice_at(east, south, MERIDIAN_METERS, MERIDIAN_METERS);
    let stands_on_ice = collision.footing_at(&sampler, &sea, x, y).surface == Surface::Ice;

    assert_eq!(stands_on_ice, ruled > BEARING_ICE, "{east}, {south}");
    on_ice += usize::from(stands_on_ice);

    if (drawn > BEARING_ICE) != stands_on_ice {
      differing += 1;
      // The two may differ only where the rule itself is on a floe's edge.
      assert!(
        (ruled - BEARING_ICE).abs() < CLEAR_OF_THE_EDGE,
        "{east}, {south}: drawn {drawn}, ruled {ruled}"
      );
    }

    near_an_edge += usize::from((ruled - BEARING_ICE).abs() < CLEAR_OF_THE_EDGE);
  }

  // The lattice saw a good deal of sea, floes and open water both, and edges between.
  assert!(over_the_sea > 10_000, "{over_the_sea} samples over the sea");
  assert!(
    on_ice > 2_000 && over_the_sea - on_ice > 2_000,
    "{on_ice} of {over_the_sea}"
  );
  assert!(near_an_edge > 100, "{near_an_edge} samples on an edge");
  // Fewer than one sample in two hundred falls where the picture's edge and the rule's
  // are on opposite sides of it.
  assert!(
    differing * 200 < over_the_sea,
    "{differing} of {over_the_sea} samples differ"
  );
}

/// How far the top of a floe stands above the sea's surface, in tiles. Same value as
/// `ICE_TOP` in collision.js.
const ICE_TOP: f64 = 0.003;

#[test]
fn a_floe_is_stood_on_where_it_is_drawn_in_the_surface_at_high_water_and_at_low() {
  let world = meridian();
  let sampler = WorldSampler::new(world).unwrap();
  let collision = Collision::new(world, &sampler).unwrap();
  let sea_level = world.manifest.sea_level;
  let (mut floes, mut moved) = (0, 0);

  for (east, south) in samples() {
    let (x, y) = (east / TILE_METERS, south / TILE_METERS);
    let mut tops = Vec::new();

    for (tide, seconds) in [(TIDE_REACH, 12.5), (-TIDE_REACH, 12.5), (TIDE_REACH, 431.0)] {
      let sea = Sea::of(&world.manifest, seconds, tide);
      let footing = collision.footing_at(&sampler, &sea, x, y);

      if footing.surface != Surface::Ice {
        continue;
      }

      // The water's shader lifts the surface by the same rise at each corner of its grid
      // and joins them straight (`sea_surface_at` in sea.wgsl is `Sea::rise_at`), and the
      // ice is drawn in that surface: the floe's top is its own thickness above it.
      let drawn = sea_level + sea.rise_at(east, south) / TILE_METERS;

      assert!(
        (footing.height - drawn - ICE_TOP).abs() < 1e-12,
        "{east}, {south}: stood on at {}, drawn at {drawn}",
        footing.height
      );
      tops.push(footing.height);
    }

    if let [high, low, _later] = tops[..] {
      floes += 1;
      // Toward the open sea the tide still moves the floes; in the solid pack it does not.
      moved += usize::from((high - low) * TILE_METERS > 0.05);
    }
  }

  assert!(floes > 2_000, "{floes} floes");
  assert!(moved > 100, "only {moved} floes rose with the tide");
}
