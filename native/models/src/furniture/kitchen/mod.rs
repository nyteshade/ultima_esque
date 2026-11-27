//! The furniture of a kitchen and a wash house, one piece per file.

mod butter_churn;
mod cooking_hearth;
mod fire_tools;
mod firewood;
mod wash_tub;
mod work_table;

pub(super) use butter_churn::{butter_churn, butter_churn_extent};
pub(super) use cooking_hearth::{cooking_hearth, cooking_hearth_extent};
pub(super) use fire_tools::{fire_tools, fire_tools_extent};
pub(super) use firewood::{firewood, firewood_extent};
pub(super) use wash_tub::{wash_tub, wash_tub_extent};
pub(super) use work_table::{work_table, work_table_extent};
