//! The bubbles a diver breathes out. Mirrors `renderer/bubble-stream.js`.
//!
//! - `bubble_stream.rs`: [`BubbleStream`], when a bubble is breathed out, how it rises and
//!   when it is gone.
//! - `shown_bubble.rs`: [`ShownBubble`], one bubble as it shows now.

mod bubble_stream;
mod shown_bubble;

pub use bubble_stream::{
  BUBBLE_COLOR, BUBBLE_COUNT, BUBBLE_OPACITY, BUBBLE_ROUGHNESS, BubbleStream,
};
pub use shown_bubble::ShownBubble;
