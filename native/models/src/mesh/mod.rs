//! The plain mesh every model is made of, and the checks that hold it to being a real
//! surface: positions, normals, colours, a surface kind and a wind weight per corner, and
//! triangles by index. Nothing here knows about a GPU.

mod bounds;
mod mesh;
mod mesh_check;
mod mesh_fault;
mod mesh_paint;
mod paint;
mod shading;
mod surface;
mod vertex;
mod wind;

pub use bounds::Bounds;
pub use mesh::Mesh;
pub use mesh_fault::MeshFault;
pub use paint::Paint;
pub use shading::Shading;
pub use surface::Surface;
pub use vertex::Vertex;
pub use wind::Wind;
