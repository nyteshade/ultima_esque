//! Doors: the leaf, and the opening that is cut to fit it.

/// How wide the timber frame lining a doorway is on each jamb and across the head, in
/// metres. A medieval door frame was of 4-inch (100 mm) oak; 0.08 is that after planing.
pub const DOOR_FRAME: f64 = 0.08;

/// The gap left between a door leaf and its frame at each side and at the top, in
/// metres. Joiners leave 3 mm so a door clears its frame through a wet winter.
pub const DOOR_CLEARANCE: f64 = 0.003;

/// How far the stop a door shuts against stands out from each jamb and from the head
/// into the doorway, in metres: a half-inch rebate. It is on the outside of the leaf,
/// since every door opens inward.
pub const DOOR_STOP: f64 = 0.012;

/// How high the threshold stands above the floor, in metres: a 40 mm oak sill, low
/// enough to step over without looking.
pub const DOOR_THRESHOLD: f64 = 0.04;

/// The gap under a door leaf, above the threshold, in metres: 6 mm, wide enough to clear
/// a swollen sill and narrow enough to keep the draught down.
pub const DOOR_UNDERCUT: f64 = 0.006;

/// How thick a ledged plank door is, in metres: inch-and-three-quarter boards.
pub const DOOR_THICKNESS: f64 = 0.045;

/// How far the outside face of an outside door's frame stands in from the outside face
/// of the wall, in metres: a hand's breadth. A door in a thick wall is hung near the
/// outside face, so the wall shows outside as a shallow step and inside as a deep
/// splayed reveal, as the doors of real stone and framed houses do.
pub const DOOR_SETBACK: f64 = 0.1;

/// Thickness of a ledge or a brace, in metres: an inch board on the inside of the door.
pub(super) const DOOR_LEDGE: f64 = 0.025;

/// How far behind the middle of a shut leaf the line its hinges turn on stands, in
/// metres: on the back of the ledges, where a strap hinge's knuckle sits on its pintle.
/// Turned there, the leaf's edge swings clear of the frame and its stop.
pub const DOOR_HINGE_BEHIND: f64 = DOOR_THICKNESS / 2.0 + DOOR_LEDGE;

/// The farthest a door swings open, in radians: a quarter turn and a little, back against
/// the wall it hangs in. In a thick wall it swings less, to rest against the side of its
/// doorway (see `door_swing` in `door_mesh.rs`).
pub const DOOR_SWING: f64 = 1.75;

/// The size of a door: how wide and tall its leaf is, and whether there are two.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoorSize {
  /// Width of one leaf, in metres.
  pub leaf_width: f64,
  /// Height of the leaf, in metres.
  pub leaf_height: f64,
  /// How many leaves: one, or two that meet in the middle.
  pub leaves: u8,
}

impl DoorSize {
  /// A house door: 0.9 m by 2.0 m, close to today's standard leaf (838 or 914 mm by
  /// 1981 mm) and wide enough to carry a sack through.
  pub const HOUSE: Self = Self {
    leaf_width: 0.9,
    leaf_height: 2.0,
    leaves: 1,
  };

  /// A door inside a house, between rooms: 0.86 m by 1.95 m. A real inner door of the
  /// period was 0.75 to 0.85 m wide; this one is a little wider than the narrowest,
  /// because the avatar is 0.84 m across and must pass between the frame's stops.
  pub const INNER: Self = Self {
    leaf_width: 0.86,
    leaf_height: 1.95,
    leaves: 1,
  };

  /// The double door of a hall, an inn or a chapel: two 0.8 m leaves, 2.3 m tall, so two
  /// people pass and a barrel can be rolled in.
  pub const HALL: Self = Self {
    leaf_width: 0.8,
    leaf_height: 2.3,
    leaves: 2,
  };

  /// The great door of a lord's hall or a throne hall: two 1.1 m leaves, 3.0 m tall, as
  /// a cathedral's west door is.
  pub const GREAT: Self = Self {
    leaf_width: 1.1,
    leaf_height: 3.0,
    leaves: 2,
  };

  /// A gate a loaded cart goes through: two 1.5 m leaves, 3.2 m tall. A medieval cart
  /// was about 1.5 m over its axle ends and a hay load 3 m high.
  pub const GATE: Self = Self {
    leaf_width: 1.5,
    leaf_height: 3.2,
    leaves: 2,
  };

  /// A low plank door at the foot of a tower: 0.9 m by 1.8 m, to be ducked through. It
  /// is no narrower than a house door, since the avatar's collision is 0.84 m across.
  pub const LOW: Self = Self {
    leaf_width: 0.9,
    leaf_height: 1.8,
    leaves: 1,
  };

  /// How wide the opening in the wall must be for this door: the leaves, the gap at each
  /// side (and between two leaves) and the frame on both jambs.
  #[must_use]
  pub fn opening_width(&self) -> f64 {
    let leaves = f64::from(self.leaves.max(1));

    self.leaf_width * leaves + DOOR_CLEARANCE * (leaves + 1.0) + DOOR_FRAME * 2.0
  }

  /// How tall the opening in the wall must be: threshold, the gap under the leaf, the
  /// leaf, the gap over it and the frame's head.
  #[must_use]
  pub fn opening_height(&self) -> f64 {
    DOOR_THRESHOLD + DOOR_UNDERCUT + self.leaf_height + DOOR_CLEARANCE + DOOR_FRAME
  }

  /// The width between the jambs of the frame: the leaves and the gap between them.
  /// The stops the leaves shut against narrow the way through a little more; see
  /// [`DoorSize::passage_width`].
  #[must_use]
  pub fn clear_width(&self) -> f64 {
    let leaves = f64::from(self.leaves.max(1));

    self.leaf_width * leaves + DOOR_CLEARANCE * (leaves - 1.0)
  }
}

impl DoorSize {
  /// The width a person has to walk through with the door open: between the stops on
  /// the two jambs, which is what the building's collision leaves open.
  #[must_use]
  pub fn passage_width(&self) -> f64 {
    self.opening_width() - (DOOR_FRAME + DOOR_STOP) * 2.0
  }
}

/// One leaf of a door in its shut place, as a box in the frame of its opening: x along
/// the wall from the opening's middle, y up from the opening's foot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LeafBox {
  /// The leaf's left edge, in metres along the wall from the middle of the opening.
  pub left: f64,
  /// The leaf's right edge.
  pub right: f64,
  /// The leaf's bottom edge, in metres above the foot of the opening.
  pub bottom: f64,
  /// The leaf's top edge.
  pub top: f64,
  /// Which edge the hinges are on: -1 for the left, 1 for the right.
  pub hinge: f64,
}

impl DoorSize {
  /// Where each leaf hangs in an opening cut by [`DoorSize::opening_width`] and
  /// [`DoorSize::opening_height`]: side by side, hinged on the jambs, each clear of the
  /// frame and of its neighbour by [`DOOR_CLEARANCE`].
  #[must_use]
  pub fn leaf_boxes(&self) -> Vec<LeafBox> {
    let bottom = DOOR_THRESHOLD + DOOR_UNDERCUT;
    let top = bottom + self.leaf_height;

    if self.leaves >= 2 {
      let inner = DOOR_CLEARANCE / 2.0;

      vec![
        LeafBox {
          left: -inner - self.leaf_width,
          right: -inner,
          bottom,
          top,
          hinge: -1.0,
        },
        LeafBox {
          left: inner,
          right: inner + self.leaf_width,
          bottom,
          top,
          hinge: 1.0,
        },
      ]
    } else {
      vec![LeafBox {
        left: -self.leaf_width / 2.0,
        right: self.leaf_width / 2.0,
        bottom,
        top,
        hinge: -1.0,
      }]
    }
  }
}
