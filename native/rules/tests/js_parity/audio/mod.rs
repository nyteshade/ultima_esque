//! Ports of `rules::audio` held to their JavaScript originals, one rule to a file.
//! `values.rs` is what they share: how the fixtures' scenes, filters and draws are read
//! and how a rule's answer is written as the JavaScript value it stands for.

mod automation;
mod listener;
mod noise_plan;
mod soundscape_events;
mod soundscape_levels;
mod thunder_roll;
mod values;
mod wildlife_calls;
