//! What the command line asked for.

use std::error::Error;
use std::path::PathBuf;

use models::Lod;

/// Where pictures go unless told otherwise, from the workspace's folder.
const OUT_FOLDER: &str = "../build/models";

/// How far from a door the camera stands in the street, in metres, unless told: across
/// a street nine metres wide, the width of a medieval main street.
const STREET_DISTANCE: f64 = 9.0;

/// Where the camera stands and how it looks.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Standpoint {
  /// Off the ground, looking at the whole model without perspective.
  Orbit,
  /// In the street, at eye height, looking at a door from `distance` metres.
  Street {
    /// Metres from the door.
    distance: f64,
  },
  /// Just inside a door, looking in.
  DoorIn,
  /// Well inside, looking back out through the door.
  DoorOut,
  /// At a place, looking along a bearing.
  Eye {
    /// Metres east.
    x: f64,
    /// Metres south.
    z: f64,
    /// Compass bearing looked along, in degrees: 0 north, 90 east.
    bearing: f64,
    /// Height of the floor stood on, in metres.
    floor: f64,
  },
}

/// What is drawn on one sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Layout {
  /// One level of detail.
  Single,
  /// All four levels at one scale, two by two.
  Levels,
  /// Each pair of neighbouring levels at the size they have where the game changes
  /// from one to the other.
  Switch,
  /// All seven rungs of the ladder the game draws from (the four levels and a rung
  /// between each two) at one scale, four to a row.
  Rungs,
}

/// What the command line asked for.
pub(crate) struct Request {
  /// Names, or parts of names, of the models to draw.
  pub(crate) names: Vec<String>,
  /// The level of detail to draw them at.
  pub(crate) lod: Lod,
  /// How generous the models' budgets are: 1 is stock.
  pub(crate) quality: f64,
  /// Which individual of a prop to draw: 0 is the catalog's.
  pub(crate) variant: u32,
  /// Where the camera stands.
  pub(crate) standpoint: Standpoint,
  /// What goes on the sheet.
  pub(crate) layout: Layout,
  /// Compass bearing an orbiting camera stands at, in degrees: 0 south, 90 east.
  pub(crate) yaw: f64,
  /// How far above level an orbiting camera stands, in degrees; how far a standing one
  /// looks up.
  pub(crate) pitch: Option<f64>,
  /// Nothing above this height is drawn, in metres.
  pub(crate) cut: f64,
  /// Which of the model's outside doors a view from a door uses, front door first.
  pub(crate) door: usize,
  /// Where to stand figures, as (x, z) in metres.
  pub(crate) figures: Vec<(f64, f64)>,
  /// True to swing every door wide.
  pub(crate) doors_open: bool,
  /// False to leave the ground out.
  pub(crate) ground: bool,
  /// Where to write.
  pub(crate) out: PathBuf,
  /// Added to each file's name, to keep several views of one model.
  pub(crate) tag: String,
  /// True to write a PLY file beside each picture.
  pub(crate) ply: bool,
  /// True to print the names of all models.
  pub(crate) list: bool,
  /// True to print the catalog.
  pub(crate) catalog: bool,
}

/// Numbers separated by commas, at least `fewest` of them.
fn numbers(text: &str, fewest: usize) -> Result<Vec<f64>, Box<dyn Error>> {
  let found = text
    .split(',')
    .map(str::parse)
    .collect::<Result<Vec<f64>, _>>()?;

  if found.len() < fewest {
    return Err(format!("{text}: expected {fewest} numbers separated by commas").into());
  }

  Ok(found)
}

impl Request {
  /// Reads the command line.
  ///
  /// # Errors
  ///
  /// Says which word could not be understood.
  pub(crate) fn read() -> Result<Self, Box<dyn Error>> {
    let mut asked = Self {
      names: Vec::new(),
      lod: Lod::Near,
      quality: 1.0,
      variant: 0,
      standpoint: Standpoint::Orbit,
      layout: Layout::Single,
      yaw: 35.0,
      pitch: None,
      cut: f64::INFINITY,
      door: 0,
      figures: Vec::new(),
      doors_open: false,
      ground: true,
      out: PathBuf::from(OUT_FOLDER),
      tag: String::new(),
      ply: false,
      list: false,
      catalog: false,
    };
    let mut words = std::env::args().skip(1);

    while let Some(word) = words.next() {
      let mut value = || words.next().ok_or(format!("{word} needs a value"));

      match word.as_str() {
        "--all" => asked.names.push(String::new()),
        "--list" => asked.list = true,
        "--catalog" => asked.catalog = true,
        "--ply" => asked.ply = true,
        "--open" => asked.doors_open = true,
        "--no-ground" => asked.ground = false,
        "--levels" => asked.layout = Layout::Levels,
        "--switch" => asked.layout = Layout::Switch,
        "--rungs" => asked.layout = Layout::Rungs,
        "--street" => {
          asked.standpoint = Standpoint::Street {
            distance: STREET_DISTANCE,
          };
        }
        "--street-from" => {
          asked.standpoint = Standpoint::Street {
            distance: value()?.parse()?,
          };
        }
        "--door-in" => asked.standpoint = Standpoint::DoorIn,
        "--door-out" => asked.standpoint = Standpoint::DoorOut,
        "--eye" => {
          let place = numbers(&value()?, 3)?;

          asked.standpoint = Standpoint::Eye {
            x: place[0],
            z: place[1],
            bearing: place[2],
            floor: place.get(3).copied().unwrap_or(0.0),
          };
        }
        "--lod" => {
          asked.lod = match value()?.as_str() {
            "near" => Lod::Near,
            "middle" => Lod::Middle,
            "far" => Lod::Far,
            "horizon" => Lod::Horizon,
            other => return Err(format!("no level of detail called {other}").into()),
          };
        }
        "--variant" => asked.variant = value()?.parse()?,
        "--quality" => asked.quality = value()?.parse()?,
        "--yaw" => asked.yaw = value()?.parse()?,
        "--pitch" => asked.pitch = Some(value()?.parse()?),
        "--cut" => asked.cut = value()?.parse()?,
        "--door" => asked.door = value()?.parse()?,
        "--out" => asked.out = PathBuf::from(value()?),
        "--tag" => asked.tag = format!("-{}", value()?),
        "--figure" => {
          let place = numbers(&value()?, 2)?;

          asked.figures.push((place[0], place[1]));
        }
        name if name.starts_with("--") => return Err(format!("no option called {name}").into()),
        name => asked.names.push(name.to_owned()),
      }
    }

    Ok(asked)
  }
}
