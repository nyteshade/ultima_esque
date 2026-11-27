//! Nothing stood or hung in a garret shows through the roof: every piece's top stays
//! under the rafters over every corner of its outline.

use models::{Collider, Vec3};

use crate::building_plans::every_plan;

#[test]
fn nothing_in_a_garret_reaches_through_the_roof() {
  let (mut under, mut wrong) = (0, Vec::new());

  for (name, plan) in every_plan() {
    for placed in &plan.furniture {
      let extent = placed.piece.extent();
      let outline = Collider::rect(0.0, 0.0, extent.half_width, extent.half_depth, 0.0)
        .placed(placed.turn, Vec3::new(placed.x, 0.0, placed.z));
      let (half_x, half_z) = outline.half_extent();
      let top = placed.lift + extent.height;

      for (east, south) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
        let (x, z) = (outline.x + east * half_x, outline.z + south * half_z);

        if let Some(roof) = plan.roof_over(placed.storey, x, z) {
          under += 1;

          if top > roof {
            wrong.push(format!(
              "{name}: {:?} on storey {} reaches {top:.2} m where the roof is {roof:.2} m up",
              placed.piece, placed.storey
            ));
          }
        }
      }
    }
  }

  assert!(
    wrong.is_empty(),
    "{} pieces:\n{}",
    wrong.len(),
    wrong.join("\n")
  );
  assert!(
    under > 1_000,
    "only {under} corners of pieces under a roof were tried"
  );
}
