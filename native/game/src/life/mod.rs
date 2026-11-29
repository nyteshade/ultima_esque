//! Everything alive in the world, moved by the ported rules and handed to the renderer:
//! the animals of the open country, the travellers and their camps, the ships, the people
//! at their work, the townsfolk, the households in their rooms by the hour, and who the
//! avatar can speak to.
//!
//! - `life_run.rs`: [`LifeRun`], all of it, stepped once a frame.
//! - `life_times.rs`: [`LifeTimes`], how long each part of that step took.
//! - `life_report.rs`: a further `impl LifeRun`: what a frame of life holds, for a report.
//! - `life_models.rs`: the ship's and the camp's models.
//! - `life_moment.rs`: [`LifeMoment`], what it is told of a frame.
//! - `look.rs`: [`Look`], what a person wears, as dyes, pieces and the model of their
//!   hair style.
//! - `figure_gaits.rs`: [`FigureGaits`], every figure's gait from frame to frame.
//! - `wild_life.rs`: [`WildLife`], herds, rabbits, bats, birds, fish and insects.
//! - `road_life.rs`: [`RoadLife`], the travellers, their mules and camps.
//! - `sea_life.rs`: [`SeaLife`], the ships.
//! - `working_life.rs`: [`WorkingLife`], farmhands, millers, keepers, anglers, gulls.
//! - `town_life.rs`: [`TownLife`], the townsfolk and a village's hens and sheep.
//! - `households.rs`: [`Households`], the people of the buildings near the camera.
//! - `tap_room_life.rs`: [`TapRoomLife`], the guests at an inn's tables of an evening.
//! - `water_marks.rs`: [`WaterMarks`], the rings fish, rain and ships leave on the water.
//! - `talk.rs`: [`Hail`], who the use key speaks to.
//! - `dungeon_life.rs`: [`DungeonLife`], a dungeon level with its bats and rats, and
//!   `dungeon_view.rs`: [`DungeonView`] and [`below_landmark`], `--below`.

mod dungeon_life;
mod dungeon_view;
mod figure_gaits;
mod households;
mod life_models;
mod life_moment;
mod life_report;
mod life_run;
mod life_times;
mod look;
mod road_life;
mod sea_life;
mod talk;
mod tap_room_life;
mod town_life;
mod water_marks;
mod wild_life;
mod working_life;

pub use dungeon_life::DungeonLife;
pub use dungeon_view::{DungeonView, below_landmark, below_landmark_by, level_model_name};
pub use figure_gaits::FigureGaits;
pub use households::Households;
pub use life_moment::LifeMoment;
pub use life_run::LifeRun;
pub use life_times::LifeTimes;
pub use look::{Look, hex_color};
pub use road_life::{CampFire, RoadLife};
pub use sea_life::{SeaLife, turned_yxz};
pub use talk::Hail;
pub use tap_room_life::TapRoomLife;
pub use town_life::TownLife;
pub use water_marks::WaterMarks;
pub use wild_life::WildLife;
pub use working_life::WorkingLife;
