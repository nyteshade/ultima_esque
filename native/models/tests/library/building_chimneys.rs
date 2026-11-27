//! A chimney stands over its fire: the stack of every building that has one rises from
//! a hearth or a forge on the ground floor, and every hearth has a stack over it.

use models::{BuildingPlan, CHIMNEY_ABOVE_RIDGE, FLUE_SIDE, Placed, RoofForm, Vec3};

use crate::building_plans::every_plan;

/// The pieces of furniture a flue rises from, by name.
const FIRES: [&str; 3] = ["hearth", "cooking-hearth", "forge"];

/// How far a stack may stand off its fire's outline, in metres: a centimetre.
const TRUE_TO: f64 = 0.01;

/// The fires on a plan's ground floor.
fn fires(plan: &BuildingPlan) -> Vec<&Placed> {
  plan
    .furniture
    .iter()
    .filter(|placed| placed.storey == 0 && FIRES.contains(&placed.piece.name()))
    .collect()
}

#[test]
fn every_chimney_stack_stands_over_a_fire_and_every_hearth_has_a_stack() {
  let (mut stacks, mut bare) = (0, 0);

  for (name, plan) in every_plan() {
    let fires = fires(&plan);
    let Some(chimney) = plan.chimney else {
      assert!(
        fires.iter().all(|fire| fire.piece.name() == "forge"),
        "{name}: a hearth with no chimney over it"
      );
      bare += 1;

      continue;
    };
    let half = chimney.side / 2.0;
    // The stack in a fire's own frame: x along its width, z out of its back toward the
    // room. It stands over the fire when it lies within the fire's width, its front no
    // farther into the room than the fire's, and its back at the fire's back or behind
    // it in the wall.
    let over = fires.iter().any(|fire| {
      let extent = fire.piece.extent();
      let at = Vec3::new(chimney.x - fire.x, 0.0, chimney.z - fire.z).turned_y(-fire.turn);

      at.x.abs() + half <= extent.half_width + TRUE_TO
        && at.z + half <= extent.half_depth + TRUE_TO
        && at.z - half <= -extent.half_depth + TRUE_TO
    });

    assert!(
      over,
      "{name}: the stack at {}, {} stands over no fire of {:?}",
      chimney.x,
      chimney.z,
      fires
        .iter()
        .map(|fire| (fire.piece.name(), fire.x, fire.z, fire.turn))
        .collect::<Vec<_>>()
    );
    assert!(
      chimney.side >= FLUE_SIDE * 3.0,
      "{name}: a stack {} m wide has no room for a flue in walls a flue's width thick",
      chimney.side
    );

    // It tops out above the ridge of a gabled roof, by the rule for a flue that draws.
    if matches!(plan.roof.form, RoofForm::Gable { .. }) {
      assert!(
        chimney.top >= plan.ridge_height() + CHIMNEY_ABOVE_RIDGE - 1e-9,
        "{name}: the stack tops out at {} under a ridge at {}",
        chimney.top,
        plan.ridge_height()
      );
    } else {
      assert!(
        chimney.top > plan.eaves(),
        "{name}: the stack stops under the roof"
      );
    }

    stacks += 1;
  }

  assert!(stacks >= 200, "only {stacks} stacks were measured");
  assert!(
    bare >= 100,
    "only {bare} buildings without a chimney were looked at"
  );
}
