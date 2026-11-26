//! One frame's line in a bench's frame log.

use game::{FrameLine, FrameLog};
use render::SceneReport;

#[test]
fn the_header_names_a_column_for_every_part_between_the_times_and_the_counts() {
  assert_eq!(
    FrameLine::header(&["terrain", "sky"]),
    "frame\tbegan_unix_ms\tbegan_ms\tcpu_ms\twhole_ms\tgpu_terrain_ms\tgpu_sky_ms\t\
     gpu_frame_began_ms\tgpu_frame_ended_ms\tchunks_uploaded\tchunks_drawn\t\
     shadow_chunks_drawn\ttriangles"
  );
}

#[test]
fn a_line_holds_the_frame_in_the_headers_order_with_a_dash_for_a_part_with_no_time() {
  let line = FrameLine {
    index: 7,
    began_unix_milliseconds: 1500.25,
    began_milliseconds: 58.0,
    cpu_milliseconds: 0.1234,
    whole_milliseconds: 9.5,
    gpu_milliseconds: vec![Some(0.5), None],
    gpu_span_milliseconds: Some((600_000.25, 600_003.5)),
    report: SceneReport {
      chunks_built: 3,
      chunks_drawn: 50,
      chunks_waiting: 0,
      chunks_let_go: 0,
      triangles_drawn: 1_638_400,
      shadow_chunks_drawn: 12,
      ..SceneReport::default()
    },
  };

  assert_eq!(
    line.text(),
    "7\t1500.250\t58.000\t0.123\t9.500\t0.500\t-\t600000.250\t600003.500\t3\t50\t12\t1638400"
  );
  assert_eq!(
    line.text().split('\t').count(),
    FrameLine::header(&["terrain", "sky"]).split('\t').count()
  );

  // A frame the GPU did not record whole has a dash for both ends of its span.
  let unrecorded = FrameLine {
    gpu_span_milliseconds: None,
    ..line
  };

  assert_eq!(
    unrecorded.text(),
    "7\t1500.250\t58.000\t0.123\t9.500\t0.500\t-\t-\t-\t3\t50\t12\t1638400"
  );
}

#[test]
fn a_log_that_cannot_be_created_is_an_error_naming_the_file() {
  let error = FrameLog::create("/no/such/folder/frames.tsv".as_ref(), &["terrain"]).unwrap_err();

  assert!(
    error.to_string().contains("/no/such/folder/frames.tsv"),
    "{error}"
  );
}
