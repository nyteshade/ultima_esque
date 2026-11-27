//! The inside of a building is as tall as its outside shows: the walls rise to the
//! eaves, every upper floor's boards are the ceiling of the room under it, and the
//! storey under a pitched roof has a man's height under the ridge. (That the rooms are
//! the outline less the walls is `building_fit.rs`'s.)

use models::{BuildingKind, BuildingPlan, Detail, FLOOR_THICKNESS, Lod, RoofForm};

use crate::building_plans::SEEDS;

/// The buildings measured, in their usual style for every seed: the ones that are
/// entered most, a house, an inn, a keep's tower and hall, and a chapel.
const MEASURED: [BuildingKind; 5] = [
  BuildingKind::Inn,
  BuildingKind::Cottage,
  BuildingKind::KeepTower,
  BuildingKind::GreatHall,
  BuildingKind::Chapel,
];

/// The least height under the ridge of a storey in the roof, in metres: a man stands
/// up there. Measured, seed 1: 4.9 m in a cottage, 5.8 m in an inn.
const UNDER_RIDGE: f64 = 1.8;

/// How far a measured height may stray from the plan's, in metres: the rounding of a
/// vertex to `f32`.
const SLACK: f64 = 1e-3;

#[test]
fn every_storey_is_as_tall_inside_as_the_outside_shows() {
  let mut storeys = 0;

  for kind in MEASURED {
    for seed in SEEDS {
      let plan = BuildingPlan::of(kind, seed, &BuildingPlan::usual_style(kind));
      let name = format!("{} seed {seed}", kind.name());
      let shell = plan.shell(Detail::stock(Lod::Near));
      let top = shell.bounds().expect("a shell has corners").max[1];

      assert!(
        (top - plan.eaves()).abs() < SLACK,
        "{name}: the walls stand {top} m high, the eaves {}",
        plan.eaves()
      );

      // Each upper floor seen from below: a face looking down inside the walls,
      // between the joists' foot and the floor's top.
      let (west, east, north, south) = plan.interior(0);

      for storey in 1..plan.storeys.len() {
        let floor = plan.floor_level(storey);
        let ceiling = shell.vertices.iter().any(|vertex| {
          let [x, y, z] = vertex.position.map(f64::from);

          vertex.normal[1] < -0.99
            && x > west
            && x < east
            && z > north
            && z < south
            && y > floor - FLOOR_THICKNESS - SLACK
            && y < floor
        });

        assert!(ceiling, "{name}: storey {storey}'s floor has no underside");
        assert!(
          (plan.floor_level(storey - 1) + plan.headroom(storey - 1) + FLOOR_THICKNESS - floor)
            .abs()
            < SLACK,
          "{name}: storey {} is not as tall as its floors are apart",
          storey - 1
        );
        storeys += 1;
      }

      let last = plan.storeys.len() - 1;

      if matches!(plan.roof.form, RoofForm::Gable { .. }) && last > 0 {
        let under = plan.ridge_height() - plan.floor_level(last);

        assert!(under >= UNDER_RIDGE, "{name}: {under:.2} m under the ridge");
      }
    }
  }

  // The inn's two floors, the keep's two and the cottage's one, for every seed.
  assert!(
    storeys >= SEEDS.len() * 4,
    "only {storeys} storeys measured"
  );
}
