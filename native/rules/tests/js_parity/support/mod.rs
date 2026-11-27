//! What the rule tests share: the made-up worlds the fixtures were run over, and how a
//! rule's answer is written as the JavaScript value it stands for.

mod answers;
mod blank_manifest;
mod made_up_world;
mod replay_walks;
mod walk_world;

pub(crate) use answers::{bystander, or_null, refusal, spot};
pub(crate) use blank_manifest::{blank_manifest, terrain};
pub(crate) use made_up_world::{MadeUpWorld, landmark, landmark_covering};
pub(crate) use replay_walks::replay_walks;
pub(crate) use walk_world::{sampler_of, walk_world};
