//! Reading a terrain's `#rrggbb` ground colour.

use world::{Terrain, WaterSurface, WorldError};

/// A terrain with the given colour text and nothing else of interest.
fn terrain(color: &str) -> Terrain {
  Terrain {
    id: "grass".to_owned(),
    material: "grass".to_owned(),
    color: color.to_owned(),
    water: None,
  }
}

#[test]
fn a_hex_colour_reads_as_three_bytes_red_green_blue() {
  assert_eq!(terrain("#6f9a47").color_rgb().unwrap(), [0x6f, 0x9a, 0x47]);
  assert_eq!(terrain("#000000").color_rgb().unwrap(), [0, 0, 0]);
  assert_eq!(terrain("#FFffFF").color_rgb().unwrap(), [255, 255, 255]);
}

#[test]
fn anything_but_a_hash_and_six_hex_digits_is_refused_naming_the_terrain() {
  let refused = [
    "", "#", "6f9a47", "#6f9a4", "#6f9a477", "#6f9a4g", "#+f9a47", "#é9a47", "red",
  ];

  for color in refused {
    let error = terrain(color).color_rgb().unwrap_err();

    assert!(
      matches!(&error, WorldError::BadColor { terrain, color: found }
        if terrain == "grass" && found == color),
      "{color:?} gave {error:?}"
    );
    assert!(error.to_string().contains("grass"), "{error}");
  }
}

#[test]
fn the_water_over_a_terrain_reads_its_own_colour_and_dry_land_has_none() {
  let mut sea = terrain("#000000");

  assert_eq!(sea.water_rgb().unwrap(), None);

  sea.water = Some(WaterSurface {
    color: "#1f6a94".to_owned(),
    opacity: 0.8,
  });
  assert_eq!(sea.water_rgb().unwrap(), Some([0x1f, 0x6a, 0x94]));

  sea.water = Some(WaterSurface {
    color: "blue".to_owned(),
    opacity: 0.8,
  });

  let error = sea.water_rgb().unwrap_err();

  assert!(
    matches!(&error, WorldError::BadColor { terrain, color }
      if terrain == "grass" && color == "blue"),
    "{error:?}"
  );
}
