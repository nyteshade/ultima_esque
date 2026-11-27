//! Draws models from the catalog as PNG pictures and PLY files, to look at without a GPU.
//!
//! ```text
//! cargo run --release -p models --example preview -- [NAME...] [--all] [--list] [--catalog]
//!   [--lod near|middle|far|horizon] [--quality Q] [--variant N] [--levels | --switch | --rungs]
//!   [--yaw DEGREES] [--pitch DEGREES] [--cut METRES]
//!   [--street | --street-from METRES | --door-in | --door-out | --eye X,Z,BEARING[,FLOOR]] [--door N]
//!   [--figure X,Z]... [--open] [--no-ground] [--out FOLDER] [--tag TEXT] [--ply]
//! ```
//!
//! `NAME` is a catalog name such as `prop/broadleaf_a` or part of one; `--all` draws
//! everything. Pictures go to `build/models/` unless `--out` says otherwise, named
//! `AREA-NAME-LEVEL[-VIEW][-TAG].png`.
//!
//! What is drawn: the model as the game draws it (the skins of solids from outside
//! only, sheets from both sides, leaves lit through), standing on chequered ground (1 m
//! squares, 10 m tiles), lit by a sun that casts shadows, by the sky (corners the sky
//! cannot reach are darkened) and by the model's own lamps. `--no-ground` leaves the
//! ground out.
//!
//! Ways of looking:
//! - by default from off the ground without perspective, from compass bearing `--yaw`
//!   (0 looks from the south at the model's front, 90 from the east) and `--pitch`
//!   degrees above level (90 looks straight down);
//! - `--cut H` leaves out everything above H metres, to look down into a building; the
//!   insides of walls laid open are drawn black;
//! - `--street` stands at eye height (1.63 m) nine metres out from the front door (or
//!   `--street-from M` metres), with perspective, a figure beside the door; `--door-in`
//!   stands one step inside the door looking in; `--door-out` stands well inside looking
//!   back out through it; `--door N` picks another outside door (0 is the front door);
//! - `--eye X,Z,BEARING[,FLOOR]` stands at a place (metres east and south of the
//!   model's middle) looking along a compass bearing (0 north, 90 east, 180 south), on
//!   a floor FLOOR metres up; with these, `--pitch` tips the gaze up.
//!
//! `--open` swings every door wide, as the two views from a door do by themselves.
//!
//! `--figure X,Z` stands a magenta figure 1.75 m tall at a place, to judge scale by; it
//! may be given several times.
//!
//! `--levels` draws all four levels of detail at one scale on one sheet (near, middle,
//! far, horizon, numbered by one to four squares). `--switch` draws each pair of
//! neighbouring levels side by side at the size they have on the game's screen at the
//! distance where it changes from one to the other (30, 120 and 480 m), three rows:
//! what must not jump is the difference between the two pictures of a row. A model
//! too large for a panel at that size is shrunk to fit it.
//!
//! `--rungs` draws all seven rungs of the ladder the game draws from (`Modelled::ladder`:
//! the four levels and a rung between each two, each twice as coarse as the one before)
//! at one scale on one sheet, four to a row, numbered by one to seven squares.
//!
//! `--variant N` draws another individual of a prop (0 to 7; the catalog's is 0).
//! `--quality Q` builds the models at another budget (1 is stock). `--catalog` prints
//! every model's triangle count at each of the seven rungs the game draws (the four
//! levels, and "+" for the rung between a level and the next) and its size. Pictures are
//! written uncompressed, about 2 MB each (a sheet 6 MB): the library has no image crate
//! to pack them with.

mod camera;
mod canvas;
mod figure;
mod light;
mod number;
mod picture;
mod png;
mod request;
mod scan;
mod scene;
mod shadow_map;
mod shot;

use std::error::Error;
use std::fs;

use models::{
  Detail, Lod, MarkerKind, Model, Modelled, Prop, PropSpecies, Vec3, catalog, model_names,
  named_model, write_ply,
};

use crate::canvas::Canvas;
use crate::request::{Layout, Request, Standpoint};
use crate::scene::Scene;
use crate::shot::Shot;

/// Width and height of a single picture, in pixels.
const PICTURE: (usize, usize) = (1000, 760);

/// Width and height of each of the four panels of a sheet of levels, in pixels.
const LEVEL_PANEL: (usize, usize) = (800, 608);

/// How many times coarser the rung between two levels is than the nearer of them: the
/// same two as `HALF_STEP` in `models/src/detail/lod_chain.rs`.
const RUNG_STEP: f64 = 2.0;

/// How many panels a sheet of the seven rungs has to a row.
const RUNGS_ACROSS: usize = 4;

/// Width and height of each of the six panels of a sheet of level changes, in pixels.
const SWITCH_PANEL: (usize, usize) = (700, 440);

/// How far out from a door, and how far to its side, the figure stands in a street
/// picture, in metres: beside the doorway, clear of the leaf.
const FIGURE_BY_DOOR: (f64, f64) = (0.7, 1.0);

/// The scene of a model, with ground and figures as asked.
fn scene_of(model: &Model, asked: &Request) -> Scene {
  let doors_open =
    asked.doors_open || matches!(asked.standpoint, Standpoint::DoorIn | Standpoint::DoorOut);
  let mut scene = Scene::of(model, doors_open);
  let mut figures = asked.figures.clone();

  if matches!(asked.standpoint, Standpoint::Street { .. }) && figures.is_empty() {
    let doors: Vec<_> = model
      .markers
      .iter()
      .filter(|marker| marker.kind == MarkerKind::Entrance)
      .collect();

    if let Some(door) = doors.get(asked.door) {
      let out = Vec3::Z.turned_y(door.facing);
      let place = door.at + out * FIGURE_BY_DOOR.0 - Vec3::Y.cross(out) * FIGURE_BY_DOOR.1;

      figures.push((place.x, place.z));
    }
  }

  for (x, z) in figures {
    scene.add(&figure::figure(x, z), false);
  }

  if asked.ground {
    scene.lay_ground();
  }

  scene
}

/// One panel: `model` from the asked standpoint, `size` pixels, at no more than
/// `most_scale` pixels to the metre.
fn panel(model: &Model, asked: &Request, size: (usize, usize), most_scale: f64) -> Option<Canvas> {
  let scene = scene_of(model, asked);
  let shot = Shot::from(
    asked.standpoint,
    model,
    &scene,
    (asked.yaw, asked.pitch, asked.cut, asked.door),
    size,
    most_scale,
  )?;

  Some(shot.developed(&scene))
}

/// The sheet the request asks for of the model called `name`, and the model it shows
/// first, or `None` if there is no such model or it lacks the door a view needs.
fn sheet(name: &str, asked: &Request) -> Option<(Canvas, Model)> {
  let built = |lod: Lod| built_at(name, asked, Detail::new(lod, asked.quality));

  match asked.layout {
    Layout::Single => {
      let model = built(asked.lod)?;

      Some((panel(&model, asked, PICTURE, f64::INFINITY)?, model))
    }
    Layout::Levels => {
      let near = built(Lod::Near)?;
      // Every level at the scale the nearest fits its panel at.
      let scale = Shot::scale_fitting(&scene_of(&near, asked), asked, LEVEL_PANEL);
      let panels = Lod::ALL
        .into_iter()
        .map(|lod| Some(panel(&built(lod)?, asked, LEVEL_PANEL, scale)?.marked(lod.rank() + 1)))
        .collect::<Option<Vec<_>>>()?;

      Some((Canvas::tiled(&panels, 2), near))
    }
    Layout::Switch => {
      let mut panels = Vec::new();

      for pair in Lod::ALL.windows(2) {
        // Two pixels of the game's screen cover `smallest_shown` metres at the distance
        // the coarser level starts.
        let on_screen = 2.0 / Detail::stock(pair[1]).smallest_shown();
        let fits = Shot::scale_fitting(&scene_of(&built(pair[0])?, asked), asked, SWITCH_PANEL);

        for lod in pair {
          panels.push(
            panel(&built(*lod)?, asked, SWITCH_PANEL, on_screen.min(fits))?.marked(lod.rank() + 1),
          );
        }
      }

      Some((Canvas::tiled(&panels, 2), built(Lod::Near)?))
    }
    Layout::Rungs => {
      let near = built(Lod::Near)?;
      let scale = Shot::scale_fitting(&scene_of(&near, asked), asked, LEVEL_PANEL);
      let mut panels = Vec::new();

      for lod in Lod::ALL {
        let steps: &[f64] = if lod == Lod::Horizon {
          &[1.0]
        } else {
          &[1.0, RUNG_STEP]
        };

        for &coarser in steps {
          let model = built_at(name, asked, Detail::between(lod, asked.quality, coarser))?;

          panels.push(panel(&model, asked, LEVEL_PANEL, scale)?.marked(panels.len() + 1));
        }
      }

      Some((Canvas::tiled(&panels, RUNGS_ACROSS), near))
    }
  }
}

/// The model called `name` at `detail`: the catalog's, or for a prop the individual
/// `--variant` asks for.
fn built_at(name: &str, asked: &Request, detail: Detail) -> Option<Model> {
  // The catalog holds each prop's first individual; the others are asked for by number.
  let individual = PropSpecies::ALL
    .into_iter()
    .find(|species| asked.variant > 0 && name == format!("prop/{}", species.model_id()))
    .map(|species| {
      Prop {
        species,
        variant: asked.variant,
      }
      .model(detail)
    });

  individual.or_else(|| named_model(name, detail))
}

fn main() -> Result<(), Box<dyn Error>> {
  let asked = Request::read()?;

  if asked.list {
    for name in model_names() {
      println!("{name}");
    }
  }

  if asked.catalog {
    println!(
      "{:<28} {:>9} {:>9} {:>9} {:>9} {:>9} {:>9} {:>9}   size (m)",
      "model", "near", "near+", "middle", "middle+", "far", "far+", "horizon"
    );

    for entry in catalog(asked.quality) {
      let counts: String = entry
        .rungs
        .iter()
        .map(|count| format!(" {count:>9}"))
        .collect();
      let [width, height, depth] = entry.size;

      println!(
        "{:<28}{counts}   {width:.2} x {height:.2} x {depth:.2}",
        entry.name
      );
    }
  }

  fs::create_dir_all(&asked.out)?;

  let level = match asked.layout {
    Layout::Single => format!("{:?}", asked.lod).to_lowercase(),
    Layout::Levels => "levels".to_owned(),
    Layout::Switch => "switch".to_owned(),
    Layout::Rungs => "rungs".to_owned(),
  };
  let view = match asked.standpoint {
    Standpoint::Orbit => "",
    Standpoint::Street { .. } => "-street",
    Standpoint::DoorIn => "-door-in",
    Standpoint::DoorOut => "-door-out",
    Standpoint::Eye { .. } => "-eye",
  };

  for name in model_names() {
    if !asked
      .names
      .iter()
      .any(|wanted| name.contains(wanted.as_str()))
    {
      continue;
    }

    let Some((canvas, model)) = sheet(&name, &asked) else {
      println!("{name}: no picture (the view needs an outside door the model does not have)");

      continue;
    };
    let stem = format!("{}-{level}{view}{}", name.replace('/', "-"), asked.tag);
    let file = asked.out.join(format!("{stem}.png"));

    fs::write(&file, canvas.png())?;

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
