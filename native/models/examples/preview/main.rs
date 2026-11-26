//! Draws models from the catalog as PNG pictures and PLY files, to look at without a GPU.
//!
//! ```text
//! cargo run -p models --example preview -- [NAME...] [--all] [--list] [--lod near|middle|far|horizon]
//!   [--yaw DEGREES] [--pitch DEGREES] [--cut METRES] [--figure X,Z] [--out FOLDER] [--ply]
//!   [--catalog]
//! ```
//!
//! `NAME` is a catalog name such as `prop/broadleaf_a` or part of one; `--all` draws
//! everything. `--cut` leaves out everything above a height, to look down into a
//! building. `--figure` stands a magenta figure 1.75 m tall at a place, to judge scale by.
//! `--catalog` prints every model's triangle count at each level of detail and its size.
//! Pictures go to `build/models/` unless `--out` says otherwise. They are written
//! uncompressed, about 2 MB each: the library has no image crate to pack them with.

mod png;
mod raster;
mod view;

use std::error::Error;
use std::fs;
use std::path::PathBuf;

use models::{
  Detail, Lod, Model, Paint, Shading, Surface, Vec3, capsule, catalog, model_names, named_model,
  write_ply,
};

use crate::raster::{Raster, to_f64};
use crate::view::View;

/// Width of a picture, in pixels.
const PICTURE_WIDTH: usize = 1000;

/// Height of a picture, in pixels.
const PICTURE_HEIGHT: usize = 760;

/// How many times larger than the picture the model is drawn before being shrunk to it:
/// two each way averages four samples a pixel, which smooths the edges.
const OVERSAMPLE: usize = 2;

/// The share of the picture the model is fitted into, leaving a margin.
const FILL: f64 = 0.9;

/// Height of the avatar, in metres: the figure stood beside a model to judge scale by.
const FIGURE_HEIGHT: f64 = 1.75;

/// Radius of the figure, in metres: half a shoulder width.
const FIGURE_RADIUS: f64 = 0.22;

/// Colour of the figure: a magenta no model is painted in, so it is never taken for part
/// of one.
const FIGURE_COLOR: [u8; 3] = [0x9a, 0x3a, 0x9a];

/// Where pictures go unless told otherwise, from the workspace's folder.
const OUT_FOLDER: &str = "../build/models";

/// What the command line asked for.
struct Request {
  /// Names, or parts of names, of the models to draw.
  names: Vec<String>,
  /// The level of detail to draw them at.
  lod: Lod,
  /// How to look at them.
  view: View,
  /// Where to stand a figure, as (x, z) in metres.
  figure: Option<(f64, f64)>,
  /// Where to write.
  out: PathBuf,
  /// True to write a PLY file beside each picture.
  ply: bool,
}

/// Reads the command line.
fn request() -> Result<Request, Box<dyn Error>> {
  let mut asked = Request {
    names: Vec::new(),
    lod: Lod::Near,
    view: View {
      yaw: 35.0,
      pitch: 22.0,
      cut: f64::INFINITY,
    },
    figure: None,
    out: PathBuf::from(OUT_FOLDER),
    ply: false,
  };
  let mut words = std::env::args().skip(1);

  while let Some(word) = words.next() {
    let mut value = || words.next().ok_or(format!("{word} needs a value"));

    match word.as_str() {
      "--all" => asked.names.push(String::new()),
      "--list" => {
        for name in model_names() {
          println!("{name}");
        }
      }
      "--catalog" => {
        println!(
          "{:<28} {:>9} {:>9} {:>9} {:>9}   size (m)",
          "model", "near", "middle", "far", "horizon"
        );

        for entry in catalog(1.0) {
          let [near, middle, far, horizon] = entry.triangles;
          let [width, height, depth] = entry.size;

          println!(
            "{:<28} {near:>9} {middle:>9} {far:>9} {horizon:>9}   {width:.2} x {height:.2} x {depth:.2}",
            entry.name
          );
        }
      }
      "--ply" => asked.ply = true,
      "--lod" => {
        asked.lod = match value()?.as_str() {
          "near" => Lod::Near,
          "middle" => Lod::Middle,
          "far" => Lod::Far,
          "horizon" => Lod::Horizon,
          other => return Err(format!("no level of detail called {other}").into()),
        };
      }
      "--yaw" => asked.view.yaw = value()?.parse()?,
      "--pitch" => asked.view.pitch = value()?.parse()?,
      "--cut" => asked.view.cut = value()?.parse()?,
      "--out" => asked.out = PathBuf::from(value()?),
      "--figure" => {
        let place = value()?;
        let (x, z) = place.split_once(',').ok_or("--figure takes X,Z")?;

        asked.figure = Some((x.parse()?, z.parse()?));
      }
      name => asked.names.push(name.to_owned()),
    }
  }

  Ok(asked)
}

/// Draws one model and returns the picture as the bytes of a PNG file.
fn picture(model: &Model, view: &View) -> Vec<u8> {
  let (width, height) = (PICTURE_WIDTH * OVERSAMPLE, PICTURE_HEIGHT * OVERSAMPLE);
  let mut raster = Raster::new(width, height);
  let (right, up, _) = view.axes();
  let meshes: Vec<_> = [&model.solid, &model.sheets]
    .into_iter()
    .chain(
      model
        .moving
        .iter()
        .flat_map(|part| [&part.mesh, &part.sheets]),
    )
    .collect();
  // Fit what is below the cut into the picture.
  let (mut low, mut high) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
  let mut middle = Vec3::ZERO;

  if let Some(bounds) = model.bounds() {
    let top = bounds.max[1].min(view.cut);

    middle = Vec3::new(
      (bounds.min[0] + bounds.max[0]) / 2.0,
      (bounds.min[1] + top) / 2.0,
      (bounds.min[2] + bounds.max[2]) / 2.0,
    );
  }

  for vertex in meshes.iter().flat_map(|mesh| &mesh.vertices) {
    let [x, y, z] = vertex.position.map(f64::from);
    let point = Vec3::new(x, y.min(view.cut), z) - middle;

    for (axis, direction) in [right, up].into_iter().enumerate() {
      low[axis] = low[axis].min(point.dot(direction));
      high[axis] = high[axis].max(point.dot(direction));
    }
  }

  let span = |axis: usize| (high[axis] - low[axis]).max(f64::MIN_POSITIVE);
  let scale = (to_f64(width) / span(0)).min(to_f64(height) / span(1)) * FILL;
  let shift = right * ((low[0] + high[0]) / 2.0) + up * ((low[1] + high[1]) / 2.0);

  for mesh in meshes {
    raster.draw(mesh, view, scale, middle + shift);
  }

  let (shown_width, shown_height, bytes) = raster.shrunk_bytes(OVERSAMPLE);

  png::png(shown_width, shown_height, &bytes)
}

fn main() -> Result<(), Box<dyn Error>> {
  let asked = request()?;
  let detail = Detail::stock(asked.lod);
  let level = format!("{:?}", asked.lod).to_lowercase();

  fs::create_dir_all(&asked.out)?;

  for name in model_names() {
    if !asked
      .names
      .iter()
      .any(|wanted| name.contains(wanted.as_str()))
    {
      continue;
    }

    let Some(mut model) = named_model(&name, detail) else {
      continue;
    };

    if let Some((x, z)) = asked.figure {
      let figure = capsule(FIGURE_RADIUS, FIGURE_HEIGHT, 12, 4).moved(Vec3::new(x, 0.0, z));

      model.solid.add(
        &figure,
        &Paint::new(FIGURE_COLOR, Surface::Plain),
        Shading::Soft,
      );
    }

    let stem = format!("{}-{level}", name.replace('/', "-"));
    let file = asked.out.join(format!("{stem}.png"));

    fs::write(&file, picture(&model, &asked.view))?;

    if asked.ply {
      write_ply(&model, &asked.out.join(format!("{stem}.ply")))?;
    }

    let size = model.bounds().map_or([0.0; 3], |bounds| bounds.size());

    println!(
      "{} {} triangles, {:.2} x {:.2} x {:.2} m -> {}",
      name,
      model.triangle_count(),
      size[0],
      size[1],
      size[2],
      file.display()
    );
  }

  Ok(())
}
