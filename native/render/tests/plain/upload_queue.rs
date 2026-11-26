//! Finished chunks are handed to the GPU a few a frame.

use render::UploadQueue;

#[test]
fn a_row_of_chunks_finished_together_goes_up_a_few_a_frame_in_the_order_it_was_finished() {
  let mut queue = UploadQueue::default();

  // Fifteen chunks come into view together when the camera crosses into a new row: the
  // width of the view in chunks.
  for chunk in 0..15 {
    queue.push(chunk, chunk * 10);
  }

  assert_eq!(queue.waiting(), 15);
  assert!(queue.holds(&7) && !queue.holds(&15));

  let mut frames = Vec::new();

  while queue.waiting() > 0 {
    frames.push(queue.take(false));
  }

  // No frame takes more than its share, and nothing is lost or reordered.
  assert!(
    frames
      .iter()
      .all(|frame| !frame.is_empty() && frame.len() <= UploadQueue::<i32, i32>::PER_FRAME)
  );
  assert_eq!(
    frames.len(),
    15_usize.div_ceil(UploadQueue::<i32, i32>::PER_FRAME)
  );
  assert_eq!(
    frames.concat(),
    (0..15).map(|chunk| (chunk, chunk * 10)).collect::<Vec<_>>()
  );
  assert!(!queue.holds(&7));
}

#[test]
fn a_view_that_waits_for_all_its_ground_takes_everything_at_once() {
  let mut queue = UploadQueue::default();

  for chunk in 0..9 {
    queue.push(chunk, ());
  }

  assert_eq!(queue.take(true).len(), 9);
  assert_eq!(queue.waiting(), 0);
  assert!(queue.take(false).is_empty());
}

#[test]
fn the_share_of_a_frame_keeps_up_with_the_fastest_flight() {
  // At the boost speed of 1000 m/s a new row of chunks, 320 m deep and at most 15 wide (or
  // two rows at once on a diagonal), comes into view every 0.32 s, which is 38 frames at 120
  // a second: the queue must empty faster than it fills.
  let rows_at_once = 2;
  let chunks_a_row = 15;
  let frames_between_rows = 38;

  assert!(UploadQueue::<i32, i32>::PER_FRAME * frames_between_rows >= rows_at_once * chunks_a_row);
}
