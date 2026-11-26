//! Render a triangle with no window and no event loop, and save it as a PNG.
//!
//! Usage: `offscreen [output.png]`

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use wgpu_probe::{Gpu, PassTimer, ProbeError, Triangle, read_rgba8, write_rgba8_png};

/// Width of the picture, in pixels. Deliberately not a multiple of 64: its rows are then not a
/// multiple of 256 bytes, so the readback's row padding is exercised, not skipped by luck.
const WIDTH: u32 = 800;

/// Height of the picture, in pixels. With `WIDTH`, a 4:3 picture small enough to read at a
/// glance.
const HEIGHT: u32 = 600;

/// Format of the render target: 8-bit RGBA that encodes to sRGB on write, so the bytes read
/// back are exactly what a PNG stores.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// Where the picture goes when no path is given: the current directory.
const DEFAULT_OUTPUT: &str = "triangle.png";

/// Nanoseconds in a microsecond, for printing the pass time.
const NANOSECONDS_PER_MICROSECOND: f64 = 1000.0;

/// Render the triangle, time the pass, and write the picture to `output`.
fn run(output: &Path) -> Result<(), ProbeError> {
  // No window system is involved, so the instance gets no display handle.
  let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
  let gpu = pollster::block_on(Gpu::request(&instance, None))?;
  gpu.print_info();

  let target = gpu.device.create_texture(&wgpu::TextureDescriptor {
    label: Some("offscreen target"),
    size: wgpu::Extent3d {
      width: WIDTH,
      height: HEIGHT,
      depth_or_array_layers: 1,
    },
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: FORMAT,
    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    view_formats: &[],
  });
  let target_view = target.create_view(&wgpu::TextureViewDescriptor::default());

  let triangle = Triangle::new(&gpu.device, FORMAT);
  let timer = gpu.timestamp_queries.then(|| PassTimer::new(&gpu.device));

  let mut encoder = gpu
    .device
    .create_command_encoder(&wgpu::CommandEncoderDescriptor {
      label: Some("offscreen frame"),
    });
  triangle.draw(
    &mut encoder,
    &target_view,
    timer.as_ref().map(PassTimer::timestamp_writes),
  );
  gpu.queue.submit([encoder.finish()]);
  gpu.check_errors()?;

  let nanoseconds = match &timer {
    Some(timer) => timer.read_nanoseconds(&gpu.device, &gpu.queue)?,
    None => None,
  };
  match nanoseconds {
    Some(nanoseconds) => {
      println!(
        "gpu time, triangle pass: {:.1} us",
        nanoseconds / NANOSECONDS_PER_MICROSECOND
      );
    }
    None => println!("gpu time, triangle pass: unavailable (the GPU recorded no timestamps)"),
  }

  let pixels = read_rgba8(&gpu, &target)?;
  write_rgba8_png(output, WIDTH, HEIGHT, &pixels)?;
  println!("wrote {} ({WIDTH}x{HEIGHT})", output.display());

  Ok(())
}

fn main() -> ExitCode {
  let output = std::env::args_os()
    .nth(1)
    .map_or_else(|| PathBuf::from(DEFAULT_OUTPUT), PathBuf::from);

  match run(&output) {
    Ok(()) => ExitCode::SUCCESS,
    Err(error) => {
      eprintln!("offscreen: {error}");

      ExitCode::FAILURE
    }
  }
}
