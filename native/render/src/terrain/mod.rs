//! The ground: how the map is cut into chunks, each chunk's mesh, and drawing them.
//!
//! - `chunk_coord.rs`: [`ChunkCoord`], which chunk.
//! - `chunk_grid.rs`: [`ChunkGrid`], the chunk sizes of a world and which chunks are in view.
//! - `ground_reach.rs`: [`GroundReach`], how far the ground is drawn, and how far of it
//!   from whole chunks.
//! - `chunk_placement.rs`: [`ChunkPlacement`], where one chunk is drawn this frame.
//! - `chunk_mesh.rs`: [`ChunkMesh`], one chunk's vertices, built without a GPU.
//! - `ground_vertices.rs`: `GroundVertices`, one vertex of the ground as every mesh of it
//!   is built.
//! - `horizon_mesh.rs`: [`HorizonMesh`], the whole map at the coarsest level, drawn beyond
//!   the whole chunks.
//! - `chunk_builder.rs`: [`ChunkBuilder`], meshes built on other threads.
//! - `upload_queue.rs`: [`UploadQueue`], finished meshes handed to the GPU a few a frame.
//! - `chunk_cache.rs`: [`ChunkCache`], the built chunks that are kept, up to a budget.
//! - `chunk_index.rs`: [`chunk_index`], the triangle list all chunks share.
//! - `detail_index.rs`: [`detail_index`], the lists far chunks are drawn with: fewer
//!   triangles, the same rim, so neighbours at any two levels meet without a gap.
//! - `detail_error.rs`: [`detail_error`], how far a coarser level strays from the finest.
//! - `terrain_vertex.rs`: [`TerrainVertex`], one corner of the mesh.
//! - `grain/`: the textures that give the ground texture between its vertices
//!   ([`rock_grain_pixel`], [`sand_grain_pixel`], [`soil_grain_pixel`], [`detail_map`]), how
//!   large each is laid ([`GrainSpans`]) and `GrainGroup`, which holds them on the GPU.
//! - `ground_glow.rs`: `glow_constant`, the light molten ground gives off.
//! - `shore_constants.rs`: `shore_constants`, the figures of `rules::shore` as the ground's
//!   shader reads them.
//! - `terrain_renderer/`, `terrain.wgsl` and `terrain_shadow.wgsl`: `TerrainRenderer`, the
//!   chunks on the GPU, drawn into the picture and into the shadow maps.

mod chunk_builder;
mod chunk_cache;
mod chunk_coord;
mod chunk_grid;
mod chunk_index;
mod chunk_mesh;
mod chunk_placement;
mod detail_error;
mod detail_index;
mod grain;
mod ground_glow;
mod ground_reach;
mod ground_vertices;
mod horizon_mesh;
mod shore_constants;
mod terrain_renderer;
mod terrain_vertex;
mod upload_queue;

pub use chunk_builder::{BuiltMesh, ChunkBuilder};
pub use chunk_cache::ChunkCache;
pub use chunk_coord::ChunkCoord;
pub use chunk_grid::ChunkGrid;
pub use chunk_index::chunk_index;
pub use chunk_mesh::ChunkMesh;
pub use chunk_placement::ChunkPlacement;
pub use detail_error::detail_error;
pub use detail_index::{COARSER_LEVELS, DETAIL_STRIDES, detail_index, has_detail_level};
pub use grain::{
  DETAIL_MAP_CHANNELS, DETAIL_MAP_TEXELS, GrainSpans, ROCK_GRAIN_TEXELS, SAND_GRAIN_TEXELS,
  SLOPE_GAIN, SLOPE_ZERO, SOIL_GRAIN_TEXELS, detail_map, rock_grain_pixel, sand_grain_pixel,
  slope_byte, soil_grain_pixel,
};
pub use ground_reach::GroundReach;
pub use horizon_mesh::HorizonMesh;
pub(crate) use terrain_renderer::{PlacedChunk, TerrainRenderer};
pub use terrain_vertex::TerrainVertex;
pub use upload_queue::UploadQueue;
