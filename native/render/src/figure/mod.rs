//! The jointed figure: its mesh, built from the parts `rules::character` lists, and drawing
//! it posed.
//!
//! - `solid/`: [`Solid`], the forms a figure is built from, as triangles.
//! - `figure_mesh.rs`: [`FigureMesh`], every part of a figure in one mesh, built without a GPU.
//! - `figure_vertex.rs`: [`FigureVertex`], one corner of that mesh.
//! - `joint_transforms.rs`: [`joint_transforms`], where a pose puts each joint.
//! - `figure_placement.rs`: [`FigurePlacement`], where a figure stands and how it is posed.
//! - `figure_renderer.rs` and `figure.wgsl`: `FigureRenderer`, the figure on the GPU.

mod figure_mesh;
mod figure_placement;
mod figure_renderer;
mod figure_vertex;
mod joint_transforms;
mod solid;

pub use figure_mesh::FigureMesh;
pub use figure_placement::FigurePlacement;
pub(crate) use figure_renderer::FigureRenderer;
pub use figure_vertex::FigureVertex;
pub use joint_transforms::joint_transforms;
pub use solid::Solid;
