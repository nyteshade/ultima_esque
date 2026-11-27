//! Everything that stands for one landmark of the world: the settlement or the monument
//! itself, and the mill, the harbour, the lighthouse and the scarecrow the rules give it.

use std::sync::Arc;

use models::{
  BuildingKind, BuildingPlan, BuildingStyle, Collider, MILL_SAIL_LENGTH, Monument, Site, SiteKind,
  SiteThing, YardItem,
};
use render::RenderError;
use rules::harbour_site::{harbour_shore, lighthouse_site};
use rules::interiors::climate::climate_around;
use rules::interiors::entry_for;
use rules::mill_site::mill_site;
use rules::scarecrow_of;
use world::{Landmark, World};

use super::footing_report::FootingReport;
use super::ground::Ground;
use super::paved_rect::PavedRect;
use super::site_fitter::SiteFitter;
use super::standing::Standing;
use super::subject::Subject;

/// The ground on a slope steeper than this, in metres up per metre along, turns a cave's
/// mouth to face down it: 1 in 10, the slope `models::FOOTING_DEPTH` is sized for, past
/// which a mouth facing any other way would open into the hillside.
const CAVE_FACES_DOWN_FROM: f64 = 0.1;

/// Half the side of the ground a cave's slope is measured over, in metres: half the
/// cave mouth's own 10.7 m outcrop.
const CAVE_GROUND: f64 = 5.0;

/// How far inside its wall a settlement's buildings must stay when one is moved, in
/// metres: clear of the thickest wall there is (2.4 m, a citadel's) and a way along it.
const INSIDE_WALL: f64 = 3.5;

/// How far beyond the reach of its sails a mill stands from the corner of its village's
/// wall, in metres: room for a cart to pass between.
const MILL_CLEAR: f64 = 4.0;

/// How many places a mill is tried at, going outward, and how far apart they are, in
/// metres: a third of the tower's 9 m width at a time, out to a further 36 m, the
/// farthest the rule's own 1.5 tiles ever put a mill from a village plus as much again.
const MILL_TRIES: u32 = 13;

/// See [`MILL_TRIES`].
const MILL_STEP: f64 = 3.0;

/// The seed of a place whose key names none. Same value as `DEFAULT_SEED` in
/// `renderer/interiors/place-key.js`.
const DEFAULT_SEED: u32 = 1;

/// Mixed into a landmark's seed for its mill, its lighthouse and its harbour, so each is
/// its own building. Any three fixed numbers serve.
const SALTS: (u32, u32, u32) = (0x6d69_6c6c, 0x6c69_7465, 0x7069_6572);

/// Everything that stands for one landmark, fitted to its ground.
#[derive(Debug, Clone, PartialEq)]
pub struct LandmarkSite {
  /// The landmark's place in the manifest's list.
  pub index: usize,
  /// Its middle on the map, in metres east and south.
  pub origin: (f64, f64),
  /// Everything that stands, in the order it was laid out.
  pub standings: Vec<Standing>,
  /// Every piece of ground it has taken, on the map, in metres.
  pub claims: Vec<Collider>,
  /// What fitting its buildings to the ground came to.
  pub report: FootingReport,
  /// The ground inside a settlement's wall, where its townsfolk walk and its animals
  /// graze; `None` for a monument.
  pub grounds: Option<SiteGrounds>,
}

/// The ground inside a settlement's wall: what kind of settlement, how far it reaches
/// each way from its middle along its own axes, and how it is turned on the map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SiteGrounds {
  /// What kind of settlement it is.
  pub kind: SiteKind,
  /// Half its width inside the wall, along its own x, in metres.
  pub half_width: f64,
  /// Half its depth inside the wall, along its own z, in metres.
  pub half_depth: f64,
  /// How it is turned about the vertical, in radians: its own x and z are the map's
  /// turned by this.
  pub turn: f64,
}

/// Lays a settlement out: its paved ways first, the later laid over the earlier, then
/// everything else in the layout's order, and its wall last.
fn lay_out(fitter: &mut SiteFitter<'_, '_>, site: &Site) {
  let mut paved: Vec<(PavedRect, [u8; 3])> = Vec::new();
  let mut walls = Vec::new();

  for part in &site.parts {
    if let SiteThing::Yard(YardItem::Paving {
      width,
      depth,
      color,
    }) = part.thing
    {
      let over = PavedRect::about(part.x, part.z, width, depth);

      paved = paved
        .into_iter()
        .flat_map(|(under, color)| under.less(&over).into_iter().map(move |left| (left, color)))
        .collect();
      paved.push((over, color));
    }
  }

  for (rect, color) in paved {
    let (x, z, width, depth) = rect.middle_and_size();

    fitter.paving(x, z, width, depth, color);
  }

  for part in &site.parts {
    match &part.thing {
      SiteThing::Building(plan) => {
        // A gatehouse and a wall's towers belong to the wall's line.
        let movable = !matches!(plan.kind, BuildingKind::Gatehouse | BuildingKind::WallTower);

        fitter.building(
          &Arc::new(plan.as_ref().clone()),
          part.x,
          part.z,
          part.turn,
          movable,
        );
      }
      SiteThing::Yard(YardItem::Paving { .. }) => {}
      SiteThing::Yard(item) => {
        fitter.thing(Subject::Yard(*item), part.x, part.z, part.turn);
      }
      SiteThing::Prop(prop) => {
        fitter.thing(Subject::Prop(*prop), part.x, part.z, part.turn);
      }
      SiteThing::Monument(monument) => {
        fitter.thing(Subject::Monument(*monument), part.x, part.z, part.turn);
      }
      SiteThing::Wall(wall) => walls.push(*wall),
    }
  }

  for wall in &walls {
    fitter.wall(wall);
  }
}

impl LandmarkSite {
  /// Everything that stands for the landmark at `index` of the manifest's list.
  ///
  /// # Errors
  ///
  /// [`RenderError::Rules`] where the country round the landmark cannot be read, and
  /// [`RenderError::Things`] for a landmark whose model nothing here builds, naming it.
  pub(super) fn of(
    world: &World,
    ground: &Ground<'_>,
    index: usize,
    landmark: &Landmark,
  ) -> Result<Self, RenderError> {
    let manifest = &world.manifest;
    let tile = manifest.tile_size_meters;
    let sampler = ground.sampler();
    let origin = (landmark.x * tile, landmark.y * tile);
    let climate = climate_around(manifest, sampler, landmark.x, landmark.y)?;
    let seed = entry_for(&landmark.model, landmark.x, landmark.y, climate)
      .and_then(|key| key.plan_seed())
      .unwrap_or(DEFAULT_SEED);
    let mut fitter = SiteFitter::new(
      ground,
      origin,
      landmark.rotation,
      format!("landmark/{index}"),
    );
    let settlement = match landmark.model.as_str() {
      "town" => Some(Site::town(seed, climate)),
      "village" => Some(Site::village(seed, climate)),
      "keep" => Some(Site::keep(seed)),
      "citadel" => Some(Site::citadel(seed)),
      _ => None,
    };
    let monument = match landmark.model.as_str() {
      "shrine" => Some(Monument::Shrine),
      "cave" => Some(Monument::CaveMouth),
      "ruins" => Some(Monument::Ruins),
      "menhir" => Some(Monument::Menhir),
      "waystone" => Some(Monument::Waystone),
      _ => None,
    };

    let grounds = settlement.as_ref().map(|site| SiteGrounds {
      kind: site.kind,
      half_width: site.width / 2.0 - INSIDE_WALL,
      half_depth: site.depth / 2.0 - INSIDE_WALL,
      turn: landmark.rotation,
    });

    match (&settlement, monument) {
      (Some(site), _) => {
        fitter.about(
          origin,
          landmark.rotation,
          Some((
            site.width / 2.0 - INSIDE_WALL,
            site.depth / 2.0 - INSIDE_WALL,
          )),
        );
        lay_out(&mut fitter, site);
      }
      (None, Some(Monument::CaveMouth)) => {
        let (east, south) = ground.slopes(origin.0, origin.1, 0.0, CAVE_GROUND, CAVE_GROUND);
        // The mouth faces the way its model's +z is turned: down the slope, where there
        // is one to speak of.
        let turn = if east.hypot(south) > CAVE_FACES_DOWN_FROM {
          (-east).atan2(-south) - landmark.rotation
        } else {
          0.0
        };

        fitter.landmark(Subject::Monument(Monument::CaveMouth), 0.0, 0.0, turn, None);
      }
      (None, Some(monument)) => {
        fitter.landmark(Subject::Monument(monument), 0.0, 0.0, 0.0, None);
      }
      (None, None) => {
        return Err(RenderError::Things(format!(
          "landmark {} ({:?}) names model {:?}, expected town, village, keep, citadel, shrine, \
           cave, ruins, menhir or waystone",
          index, landmark.name, landmark.model
        )));
      }
    }

    if let Some(mill) = mill_site(manifest, sampler, landmark) {
      let plan = BuildingPlan::of(BuildingKind::Windmill, seed ^ SALTS.0, &BuildingStyle::MILL);

      // The rule puts the mill a tile and a half off, which was outside the browser's
      // one-tile village and is inside a true-scale one: it is kept on the rule's
      // bearing and stood clear of the village's wall.
      let (east, south) = (mill.x * tile - origin.0, mill.y * tile - origin.1);
      let off = east.hypot(south);
      let clear = settlement.as_ref().map_or(off, |site| {
        (site.width / 2.0).hypot(site.depth / 2.0) + MILL_SAIL_LENGTH + MILL_CLEAR
      });
      let (east, south) = if off > 0.0 {
        (east / off, south / off)
      } else {
        (0.0, -1.0)
      };
      let plan = Arc::new(plan);

      fitter.about(origin, 0.0, None);

      // The first place outward along the bearing whose ground takes it: a mill is never
      // moved back toward its village, where its sails would sweep the roofs.
      let stand = (0..MILL_TRIES)
        .map(|step| clear.max(off) + f64::from(step) * MILL_STEP)
        .find(|out| fitter.fits(&plan, east * out, south * out, 0.0));

      if let Some(out) = stand {
        fitter.building(&plan, east * out, south * out, 0.0, false);
      }
    }

    if let Some(shore) = harbour_shore(manifest, sampler, landmark) {
      fitter.about((shore.x * tile, shore.y * tile), shore.turn, None);

      for part in &Site::harbour(seed ^ SALTS.2).parts {
        match &part.thing {
          SiteThing::Building(plan) => {
            fitter.building(
              &Arc::new(plan.as_ref().clone()),
              part.x,
              part.z,
              part.turn,
              true,
            );
          }
          // The pier and the boat are at the water's height, whatever the seabed.
          SiteThing::Monument(monument) => fitter.landmark(
            Subject::Monument(*monument),
            part.x,
            part.z,
            part.turn,
            Some(ground.sea()),
          ),
          SiteThing::Yard(_) | SiteThing::Prop(_) | SiteThing::Wall(_) => {}
        }
      }
    }

    if let Some(spot) = lighthouse_site(manifest, sampler, landmark) {
      let plan = BuildingPlan::of(
        BuildingKind::Lighthouse,
        seed ^ SALTS.1,
        &BuildingStyle::LIGHTHOUSE,
      );

      fitter.about((spot.x * tile, spot.y * tile), 0.0, None);
      fitter.building(&Arc::new(plan), 0.0, 0.0, 0.0, true);
    }

    if let Some(scarecrow) = scarecrow_of(manifest, sampler, landmark) {
      fitter.about((scarecrow.x * tile, scarecrow.y * tile), 0.0, None);
      fitter.landmark(
        Subject::Monument(Monument::Scarecrow),
        0.0,
        0.0,
        scarecrow.turn,
        None,
      );
    }

    Ok(Self {
      index,
      origin,
      claims: fitter.claims(),
      report: fitter.report,
      standings: fitter.standings,
      grounds,
    })
  }
}
