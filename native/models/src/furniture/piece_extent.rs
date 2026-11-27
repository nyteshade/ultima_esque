//! How much room each piece of furniture takes: the figures a room is laid out by.

use super::extent::{Extent, Standing};
use super::piece::Piece;
use super::{chapel, craft, hall, home, kitchen, smithy, stable, store, tavern};

/// Depth of a hearth's breast, in metres. Same value as the hearth in
/// `renderer/interiors/furniture/hearth.js`: room for a fire basket and a pot crane.
pub(super) const HEARTH_DEPTH: f64 = 0.9;

/// Height of a table top, in metres: 0.75, the height tables have been for as long as
/// chairs have had 0.45 m seats. (The browser version's was 0.9, a counter's height.)
pub(super) const TABLE_HEIGHT: f64 = 0.75;

/// Depth of a bench's seat, in metres: a foot-wide plank.
pub(super) const BENCH_DEPTH: f64 = 0.3;

/// Height of a seat, in metres: 0.45, the length of a shin.
pub(super) const SEAT_HEIGHT: f64 = 0.45;

/// Radius of a stool's seat, in metres. Same value as the stool's collider in
/// `renderer/interiors/furniture/stool.js`, near enough: 0.17.
pub(super) const STOOL_RADIUS: f64 = 0.17;

/// Width of a single bed, in metres: 0.95, a straw mattress for one.
pub(super) const BED_WIDTH: f64 = 0.95;

/// Length of a bed, in metres: 1.95, the sleeper's 1.75 m and a pillow.
pub(super) const BED_LENGTH: f64 = 1.95;

/// Height of a bed's headboard, in metres. Same value as the headboard in
/// `renderer/interiors/furniture/bed.js`.
pub(super) const BED_HEAD_HEIGHT: f64 = 0.9;

/// Radius of a barrel at its bilge, in metres: a 225-litre wine barrique is 0.7 m across.
pub(super) const BARREL_RADIUS: f64 = 0.35;

/// Height of a barrel, in metres: a barrique stands 0.95 m.
pub(super) const BARREL_HEIGHT: f64 = 0.95;

/// Depth of a counter, in metres: 0.6, an arm's reach across.
pub(super) const COUNTER_DEPTH: f64 = 0.6;

/// Height of a counter, in metres: 1.0, to lean an elbow on while standing.
pub(super) const COUNTER_HEIGHT: f64 = 1.0;

/// How high the mugs and the keg stand on a counter, in metres: a firkin on its side
/// in a cradle comes to a foot. The counter's room includes them.
pub(super) const COUNTER_WARES: f64 = 0.3;

/// Width of a set of shelves, in metres. Same value as the shelves in
/// `renderer/interiors/furniture/shelves.js`.
pub(super) const SHELVES_WIDTH: f64 = 1.5;

/// Depth of a set of shelves, in metres. Same value as in shelves.js.
pub(super) const SHELVES_DEPTH: f64 = 0.34;

/// Height of a set of shelves, in metres. Same value as in shelves.js.
pub(super) const SHELVES_HEIGHT: f64 = 1.9;

/// Thickness of a rug, in metres: a woven wool rug is a centimetre and a half.
pub(super) const RUG_THICKNESS: f64 = 0.015;

/// Radius of a candle's dish, in metres. Same value as in
/// `renderer/interiors/furniture/candle.js`.
pub(super) const CANDLE_RADIUS: f64 = 0.08;

/// Height of a candle and its flame, in metres: a 16 cm candle in a dish, and its flame.
pub(super) const CANDLE_HEIGHT: f64 = 0.24;

/// Half the size of a place setting, in metres: a plate, a mug and a loaf in a foot or so.
pub(super) const TABLEWARE_HALF: f64 = 0.2;

/// Height of a place setting, in metres: a mug.
pub(super) const TABLEWARE_HEIGHT: f64 = 0.14;

/// Width of a throne's dais, in metres. Same value as in
/// `renderer/interiors/furniture/throne.js`.
pub(super) const DAIS_WIDTH: f64 = 2.2;

/// Depth of a throne's dais, in metres. Same value as in throne.js.
pub(super) const DAIS_DEPTH: f64 = 1.8;

/// Height of a throne to the top of its back, in metres. Same value as in throne.js.
pub(super) const THRONE_HEIGHT: f64 = 3.0;

/// How much wider than its shaft a pillar's base and cap are, as a multiple of the
/// radius. Same value as in `renderer/interiors/furniture/pillar.js`.
pub(super) const PILLAR_BASE: f64 = 1.3;

/// Width of an altar, in metres. Same value as in `renderer/interiors/furniture/altar.js`.
pub(super) const ALTAR_WIDTH: f64 = 1.8;

/// Depth of an altar, in metres. Same value as in altar.js.
pub(super) const ALTAR_DEPTH: f64 = 1.0;

/// Height of an altar with the crystal over it, in metres. Same value as in altar.js.
pub(super) const ALTAR_HEIGHT: f64 = 2.2;

/// Width of a weapon rack, in metres. Same value as the rack's collider in
/// `renderer/interiors/furniture/rack.js`.
pub(super) const RACK_WIDTH: f64 = 1.8;

/// Depth of a weapon rack with its shields leaning on it, in metres. Same value as the
/// rack's collider in rack.js.
pub(super) const RACK_DEPTH: f64 = 0.7;

/// Height of a weapon rack to the spear points, in metres. Same value as in rack.js.
pub(super) const RACK_HEIGHT: f64 = 2.5;

/// Radius of a brazier's bowl, in metres. Same value as in
/// `renderer/interiors/furniture/brazier.js`.
pub(super) const BRAZIER_RADIUS: f64 = 0.26;

/// Height of a brazier and its flames, in metres. Same value as in brazier.js.
pub(super) const BRAZIER_HEIGHT: f64 = 1.3;

/// Height a sconce is hung at, in metres. Same value as in
/// `renderer/interiors/furniture/sconce.js`: out of reach of a sleeve.
pub(super) const SCONCE_HEIGHT: f64 = 2.05;

/// How far a sconce's torch stands out from the wall, in metres. Same value as in
/// sconce.js.
pub(super) const SCONCE_REACH: f64 = 0.34;

/// Width of a banner's pole, in metres. Same value as in
/// `renderer/interiors/furniture/banner.js`.
pub(super) const BANNER_WIDTH: f64 = 1.3;

/// Height of a banner's pole above the floor, in metres. Same value as in banner.js.
pub(super) const BANNER_HEIGHT: f64 = 4.2;

/// Width of a tomb chest's step, in metres. Same value as in
/// `renderer/interiors/furniture/tomb.js`.
pub(super) const TOMB_WIDTH: f64 = 1.25;

/// Length of a tomb chest's step, in metres. Same value as in tomb.js.
pub(super) const TOMB_LENGTH: f64 = 2.45;

/// Half the size of a scatter of bones, in metres: a skeleton fallen in a heap.
pub(super) const BONES_HALF: f64 = 0.5;

/// Radius of a fallen boulder, in metres. Same value as in
/// `renderer/interiors/furniture/boulder.js`.
pub(super) const BOULDER_RADIUS: f64 = 0.8;

/// Radius of a stalagmite's foot, in metres. Same value as in
/// `renderer/interiors/furniture/stalagmite.js`.
pub(super) const STALAGMITE_RADIUS: f64 = 0.45;

/// Height of a stalagmite, in metres. Same value as in stalagmite.js.
pub(super) const STALAGMITE_HEIGHT: f64 = 2.2;

/// Radius of a clump of mushrooms, in metres: a hand's span of caps.
pub(super) const MUSHROOMS_RADIUS: f64 = 0.4;

/// Width of a chest, in metres: a sea chest is three feet long.
pub(super) const CHEST_WIDTH: f64 = 0.9;

/// Depth of a chest, in metres.
pub(super) const CHEST_DEPTH: f64 = 0.5;

/// Height of a chest with its domed lid, in metres.
pub(super) const CHEST_HEIGHT: f64 = 0.55;

/// Radius of a full sack standing on end, in metres: a four-bushel sack is about two
/// feet across.
pub(super) const SACK_RADIUS: f64 = 0.3;

/// Height of a full sack, in metres.
pub(super) const SACK_HEIGHT: f64 = 0.7;

/// Radius of a millstone's casing, in metres: stones are 1.2–1.4 m across and the
/// wooden tun round them a hand wider.
pub(super) const MILLSTONES_RADIUS: f64 = 0.75;

/// Height of the millstones with the hopper over them, in metres.
pub(super) const MILLSTONES_HEIGHT: f64 = 1.7;

/// Length of a manger, in metres: room for two horses' heads.
pub(super) const TROUGH_WIDTH: f64 = 2.0;

/// Depth of a manger, in metres.
pub(super) const TROUGH_DEPTH: f64 = 0.5;

/// Height of a manger's rim, in metres: a horse's chest.
pub(super) const TROUGH_HEIGHT: f64 = 0.9;

/// Radius of a heap of hay, in metres: a cartload forked into a corner.
pub(super) const HAY_RADIUS: f64 = 0.9;

/// Height of a heap of hay, in metres.
pub(super) const HAY_HEIGHT: f64 = 1.0;

/// Radius of a lighthouse lamp's pedestal, in metres: a third-order lens is a metre
/// across.
pub(super) const LANTERN_RADIUS: f64 = 0.5;

/// Height of a lighthouse lamp on its pedestal, in metres: the lens at eye height.
pub(super) const LANTERN_HEIGHT: f64 = 2.0;

impl Piece {
  /// The room the piece takes up before it is turned, and how it stands.
  #[must_use]
  pub fn extent(&self) -> Extent {
    let floor = |width: f64, depth: f64, height: f64| Extent {
      half_width: width / 2.0,
      half_depth: depth / 2.0,
      height,
      standing: Standing::Floor,
    };
    let round = |radius: f64, height: f64| floor(radius * 2.0, radius * 2.0, height);
    let standing = |extent: Extent, standing: Standing| Extent { standing, ..extent };

    match *self {
      Self::Hearth { width, height } => floor(width, HEARTH_DEPTH, height),
      Self::Table { width, depth } => floor(width, depth, TABLE_HEIGHT),
      Self::Bench { width } => floor(width, BENCH_DEPTH, SEAT_HEIGHT),
      Self::Stool => round(STOOL_RADIUS, SEAT_HEIGHT),
      Self::Bed { .. } => floor(BED_WIDTH, BED_LENGTH, BED_HEAD_HEIGHT),
      Self::Barrel => round(BARREL_RADIUS, BARREL_HEIGHT),
      Self::Crate { side } => floor(side, side, side),
      Self::Counter { width } => floor(width, COUNTER_DEPTH, COUNTER_HEIGHT + COUNTER_WARES),
      Self::Shelves => floor(SHELVES_WIDTH, SHELVES_DEPTH, SHELVES_HEIGHT),
      Self::Rug { width, depth, .. } => {
        standing(floor(width, depth, RUG_THICKNESS), Standing::Flat)
      }
      Self::Candle => standing(round(CANDLE_RADIUS, CANDLE_HEIGHT), Standing::Top),
      Self::Tableware => standing(round(TABLEWARE_HALF, TABLEWARE_HEIGHT), Standing::Top),
      Self::Throne { .. } => floor(DAIS_WIDTH, DAIS_DEPTH, THRONE_HEIGHT),
      Self::Pillar { height, radius } => round(radius * PILLAR_BASE, height),
      Self::Altar => floor(ALTAR_WIDTH, ALTAR_DEPTH, ALTAR_HEIGHT),
      Self::Rack => floor(RACK_WIDTH, RACK_DEPTH, RACK_HEIGHT),
      Self::Brazier => round(BRAZIER_RADIUS, BRAZIER_HEIGHT),
      Self::Sconce { .. } => standing(
        floor(SCONCE_REACH, SCONCE_REACH, SCONCE_HEIGHT + SCONCE_REACH),
        Standing::Wall,
      ),
      Self::Banner { .. } => standing(
        floor(BANNER_WIDTH, SCONCE_REACH, BANNER_HEIGHT),
        Standing::Wall,
      ),
      Self::Tomb => hall::tomb_extent(),
      Self::Bones => standing(round(BONES_HALF, SEAT_HEIGHT / 2.0), Standing::Flat),
      Self::Boulder => round(BOULDER_RADIUS, BOULDER_RADIUS),
      Self::Stalagmite => round(STALAGMITE_RADIUS, STALAGMITE_HEIGHT),
      Self::Mushrooms => standing(round(MUSHROOMS_RADIUS, MUSHROOMS_RADIUS), Standing::Flat),
      Self::Chest => floor(CHEST_WIDTH, CHEST_DEPTH, CHEST_HEIGHT),
      Self::Sack => round(SACK_RADIUS, SACK_HEIGHT),
      Self::Millstones => round(MILLSTONES_RADIUS, MILLSTONES_HEIGHT),
      Self::Trough => floor(TROUGH_WIDTH, TROUGH_DEPTH, TROUGH_HEIGHT),
      Self::HayPile => round(HAY_RADIUS, HAY_HEIGHT),
      Self::Lantern => round(LANTERN_RADIUS, LANTERN_HEIGHT),
      Self::BarCounter { width } => tavern::bar_counter_extent(width),
      Self::CaskStillage => tavern::cask_stillage_extent(),
      Self::Settle { width } => tavern::settle_extent(width),
      Self::Chair => home::chair_extent(),
      Self::Cupboard => home::cupboard_extent(),
      Self::Bucket => home::bucket_extent(),
      Self::Ladder { height } => home::ladder_extent(height),
      Self::Pallet { .. } => home::pallet_extent(),
      Self::Dresser => home::dresser_extent(),
      Self::Tapestry { width, top, .. } => hall::tapestry_extent(width, top),
      Self::DoubleBed { .. } => home::double_bed_extent(),
      Self::BunkBed { .. } => home::bunk_bed_extent(),
      Self::BoxBed { .. } => home::box_bed_extent(),
      Self::Cradle { .. } => home::cradle_extent(),
      Self::Washstand => home::washstand_extent(),
      Self::WritingDesk => home::writing_desk_extent(),
      Self::LongTable { length } => home::long_table_extent(length),
      Self::HighTable { width } => hall::high_table_extent(width),
      Self::Pew { width } => chapel::pew_extent(width),
      Self::Lectern => chapel::lectern_extent(),
      Self::Font => chapel::font_extent(),
      Self::CandleStand => hall::candle_stand_extent(),
      Self::Chandelier { chain } => hall::chandelier_extent(chain),
      Self::CoatPegs { width, .. } => hall::coat_pegs_extent(width),
      Self::WorkTable => kitchen::work_table_extent(),
      Self::SpinningWheel => craft::spinning_wheel_extent(),
      Self::Loom { .. } => craft::loom_extent(),
      Self::WashTub => kitchen::wash_tub_extent(),
      Self::FireTools => kitchen::fire_tools_extent(),
      Self::ButterChurn => kitchen::butter_churn_extent(),
      Self::Firewood => kitchen::firewood_extent(),
      Self::StallPartition { length } => stable::stall_partition_extent(length),
      Self::HayRack => stable::hay_rack_extent(),
      Self::TackPegs => stable::tack_pegs_extent(),
      Self::Anvil => smithy::anvil_extent(),
      Self::Forge { height } => smithy::forge_extent(height),
      Self::Bellows => smithy::bellows_extent(),
      Self::QuenchTrough => smithy::quench_trough_extent(),
      Self::ToolRack => smithy::tool_rack_extent(),
      Self::CookingHearth { width, height } => kitchen::cooking_hearth_extent(width, height),
      Self::RecordsChest => home::records_chest_extent(),
      Self::SackStack => store::sack_stack_extent(),
      Self::GrainBin => store::grain_bin_extent(),
      Self::Windlass => store::windlass_extent(),
      Self::ArmourStand => store::armour_stand_extent(),
      Self::Dais { width, depth } => hall::dais_extent(width, depth),
    }
  }
}
