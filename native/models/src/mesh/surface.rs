//! What a surface is made of, as a small number a renderer can pick a material by.

/// What a corner of a mesh is made of. A renderer picks the surface's grain, its bump and
/// how it takes light from this; the colour comes with the vertex. The browser version's
/// `surface` of `renderer/models/paint.js` (bark, leaf, stone, plain, wood, masonry) with
/// the kinds it drew through separate materials (glass, lamp glow, foliage) and the ones
/// its roofs, cloth and metal stood in `plain` for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Surface {
  /// Smooth and untextured: paint, bone, wax.
  Plain,
  /// Tree bark: rough, with a grain running up the part.
  Bark,
  /// Leaf, needle or frond: thin, lit from both sides, moved by the wind.
  Leaf,
  /// Natural or dressed stone in one piece: a boulder, a sill, a flagstone.
  Stone,
  /// Coursed stonework: a wall of laid blocks.
  Masonry,
  /// Limewashed or plastered wall, as the inside of a house.
  Plaster,
  /// One piece of sawn timber: a beam, a post, a board, a leg of a stool. Its grain runs
  /// along it with a knot here and there, and no seam: each piece is modelled on its own,
  /// with a real joint round it. Boards drawn as one sheet are [`Surface::Planking`].
  Wood,
  /// Thatch and loose straw or hay.
  Thatch,
  /// Fired clay or slate roofing.
  Tile,
  /// Iron and other worked metal.
  Metal,
  /// Woven cloth: blankets, banners, awnings, sails.
  Cloth,
  /// Window glass: smooth, and lit from inside after dark.
  Glass,
  /// Something that gives its own light: a flame, a lamp, a waystone's ring, embers.
  Glow,
  /// Still water in a well or a trough.
  Water,
  /// Bare or tilled earth.
  Earth,
  /// Window glass with a lamp behind it: as [`Surface::Glass`] by day, glowing warm
  /// after dark until the household goes to bed.
  LitGlass,
  /// Stone flags laid as a floor under cover: a house's ground floor, a cellar's, a
  /// dungeon's. Drawn as [`Surface::Stone`], but rain never reaches it, so it never
  /// takes the wet a street's flags take.
  FlagFloor,
  /// Sawn boards laid under cover: a floor, a stair's treads, a ceiling, a roof's deck
  /// under its covering. Drawn as [`Surface::Planking`], but rain never reaches it; a
  /// floor laid board by board near the eye is of [`Surface::Wood`].
  BoardFloor,
  /// Fired brick laid in courses with mortar between: a brick house's walls.
  Brick,
  /// Boards drawn as one sheet, the seams between them painted by the grain: a boarded
  /// wall or a shingled roof too far off for its boards to be laid one by one. Near the
  /// eye each board is laid as a piece of its own, of [`Surface::Wood`].
  Planking,
}

impl Surface {
  /// Every surface, in the order of its number.
  pub const ALL: [Self; 20] = [
    Self::Plain,
    Self::Bark,
    Self::Leaf,
    Self::Stone,
    Self::Masonry,
    Self::Plaster,
    Self::Wood,
    Self::Thatch,
    Self::Tile,
    Self::Metal,
    Self::Cloth,
    Self::Glass,
    Self::Glow,
    Self::Water,
    Self::Earth,
    Self::LitGlass,
    Self::FlagFloor,
    Self::BoardFloor,
    Self::Brick,
    Self::Planking,
  ];

  /// The surface's number, for a vertex attribute or a material table: its place in
  /// [`Surface::ALL`].
  #[must_use]
  pub fn id(self) -> u8 {
    match self {
      Self::Plain => 0,
      Self::Bark => 1,
      Self::Leaf => 2,
      Self::Stone => 3,
      Self::Masonry => 4,
      Self::Plaster => 5,
      Self::Wood => 6,
      Self::Thatch => 7,
      Self::Tile => 8,
      Self::Metal => 9,
      Self::Cloth => 10,
      Self::Glass => 11,
      Self::Glow => 12,
      Self::Water => 13,
      Self::Earth => 14,
      Self::LitGlass => 15,
      Self::FlagFloor => 16,
      Self::BoardFloor => 17,
      Self::Brick => 18,
      Self::Planking => 19,
    }
  }

  /// How rough the surface is to light, 0 (a mirror) to 1 (chalk). The browser version's
  /// model material is 0.9 and its foliage 0.8; glass is its window pane's 0.25. The rest
  /// are the usual figures for the material in a metal-roughness workflow: worn iron and
  /// still water are the only glossy ones.
  #[must_use]
  pub fn roughness(self) -> f64 {
    match self {
      Self::Plain
      | Self::Stone
      | Self::Masonry
      | Self::Wood
      | Self::Tile
      | Self::FlagFloor
      | Self::BoardFloor
      | Self::Brick
      | Self::Planking => ROUGH,
      Self::Bark | Self::Thatch | Self::Plaster | Self::Cloth | Self::Earth => MATT,
      Self::Leaf => LEAFY,
      Self::Metal => WORN_METAL,
      Self::Glass | Self::LitGlass => GLASSY,
      Self::Glow => 1.0,
      Self::Water => STILL_WATER,
    }
  }

  /// A plain word for the surface, for an exported material name.
  #[must_use]
  pub fn name(self) -> &'static str {
    match self {
      Self::Plain => "plain",
      Self::Bark => "bark",
      Self::Leaf => "leaf",
      Self::Stone => "stone",
      Self::Masonry => "masonry",
      Self::Plaster => "plaster",
      Self::Wood => "wood",
      Self::Thatch => "thatch",
      Self::Tile => "tile",
      Self::Metal => "metal",
      Self::Cloth => "cloth",
      Self::Glass => "glass",
      Self::Glow => "glow",
      Self::Water => "water",
      Self::Earth => "earth",
      Self::LitGlass => "lit-glass",
      Self::FlagFloor => "flag-floor",
      Self::BoardFloor => "board-floor",
      Self::Brick => "brick",
      Self::Planking => "planking",
    }
  }

  /// The surface this one is drawn as: its grain, its bump and how it takes light. A
  /// floor under cover is drawn as the stone it is laid in or the planking it is boarded
  /// with; every other surface is drawn as itself.
  #[must_use]
  pub fn drawn_as(self) -> Self {
    match self {
      Self::FlagFloor => Self::Stone,
      Self::BoardFloor => Self::Planking,
      other => other,
    }
  }

  /// Says whether rain darkens the surface and gives it a sheen where it faces the sky, as
  /// it does the ground (`rules::wet_ground`): the stone of streets, steps and sills, laid
  /// masonry and brick, roof tiles and thatch, and bare earth, which are all laid out of
  /// doors. Never
  /// a floor under cover ([`Surface::FlagFloor`], [`Surface::BoardFloor`]), however it
  /// faces, nor what is mostly found indoors or does not soak (sawn wood, which is mostly
  /// furniture, plaster, cloth, metal, glass, water and what glows).
  #[must_use]
  pub fn wets_in_rain(self) -> bool {
    matches!(
      self,
      Self::Stone | Self::Masonry | Self::Brick | Self::Tile | Self::Thatch | Self::Earth
    )
  }
}

/// Roughness of stone, wood and paint. Same value as `roughness` of `modelMaterial` in
/// `renderer/models/paint.js`.
const ROUGH: f64 = 0.9;

/// Roughness of surfaces with no sheen at all: bark, thatch, plaster, cloth, earth. Just
/// short of 1 so a low sun still picks out their shape.
const MATT: f64 = 0.95;

/// Roughness of leaves. Same value as `roughness` of `foliageMaterial` in
/// `renderer/models/foliage.js`.
const LEAFY: f64 = 0.8;

/// Roughness of hand-worked iron that has seen weather: dull, with a soft highlight.
const WORN_METAL: f64 = 0.55;

/// Roughness of window glass. Same value as the pane material in
/// `renderer/interiors/build-plan.js`.
const GLASSY: f64 = 0.25;

/// Roughness of still water in a well: nearly a mirror.
const STILL_WATER: f64 = 0.1;
