//! The pictures the glow is worked out in.

use super::bloom_kernel::BloomKernel;
use super::post_texture::{post_texture, scaled};
use crate::scene::HdrTarget;

/// The glow starts at this share of the picture's width and height. Same value as
/// `_resolutionScale` in three.js's `BloomNode.js`.
const FIRST_SHARE: f64 = 0.5;

/// Each size of the glow is this share of the one before. Same value as the
/// `Math.floor(resx / 2)` in `BloomNode.js`.
const NEXT_SHARE: f64 = 0.5;

/// One size of the glow: the picture blurred across, and that blurred down.
pub(super) struct BloomLevel {
  /// Width and height, in pixels.
  pub(super) size: (u32, u32),
  /// Blurred across.
  pub(super) across: wgpu::TextureView,
  /// Then blurred down: this size's share of the glow.
  pub(super) down: wgpu::TextureView,
}

/// Every picture of the glow, for one size of the full picture.
pub(super) struct BloomTargets {
  /// What is bright enough to glow, at half the picture's size.
  pub(super) bright: wgpu::TextureView,
  /// The five sizes, the largest and sharpest first.
  pub(super) levels: Vec<BloomLevel>,
}

impl BloomTargets {
  /// The glow is light, so its pictures hold what the lit picture holds.
  pub(super) const FORMAT: wgpu::TextureFormat = HdrTarget::FORMAT;

  /// The pictures for a full picture `width` by `height` pixels.
  pub(super) fn new(device: &wgpu::Device, (width, height): (u32, u32)) -> Self {
    let mut size = (scaled(width, FIRST_SHARE), scaled(height, FIRST_SHARE));
    let bright = post_texture(device, "glow source", Self::FORMAT, size);
    let levels = BloomKernel::RADII
      .iter()
      .map(|_| {
        let level = BloomLevel {
          size,
          across: post_texture(device, "glow blurred across", Self::FORMAT, size),
          down: post_texture(device, "glow blurred down", Self::FORMAT, size),
        };

        size = (scaled(size.0, NEXT_SHARE), scaled(size.1, NEXT_SHARE));

        level
      })
      .collect();

    Self { bright, levels }
  }
}
