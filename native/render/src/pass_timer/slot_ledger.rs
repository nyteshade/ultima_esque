//! Which timer slot each frame holds, and what became of the frames that held one.

/// The bookkeeping of a `PassTimer`'s slots, kept apart from the GPU objects so that it can
/// be tested without a GPU.
///
/// A frame takes the lowest slot that no frame holds, and a new one when every slot is held.
/// So a slot is only ever added when all the others are in use at once, which makes the
/// number of slots also the most that were ever held together: [`SlotLedger::most_held`].
/// There is a most it may ever add; a frame that finds that many held is turned away.
#[derive(Debug)]
pub(super) struct SlotLedger {
  /// One entry per slot that exists: whether a frame holds it.
  held: Vec<bool>,
  /// The most slots there may ever be.
  most_slots: usize,
  /// Frames that took a slot.
  begun: u64,
  /// Frames whose times were read and whose slot was given back.
  arrived: u64,
  /// Frames that asked for a slot when `most_slots` were held.
  turned_away: u64,
}

impl SlotLedger {
  /// A ledger with no slots yet, which may grow to `most_slots`.
  pub(super) fn new(most_slots: usize) -> Self {
    Self {
      held: Vec::new(),
      most_slots,
      begun: 0,
      arrived: 0,
      turned_away: 0,
    }
  }

  /// Takes a slot for a frame about to be recorded and returns its number: the lowest that is
  /// not held, or one more than the highest when all are held. The caller makes the slot's
  /// buffers when the number is new, that is, equal to [`SlotLedger::most_held`] as it was
  /// before the call. `None`, and one more frame turned away, when as many slots as there
  /// may be are all held.
  pub(super) fn take(&mut self) -> Option<usize> {
    if let Some(slot) = self.held.iter().position(|held| !held) {
      if let Some(held) = self.held.get_mut(slot) {
        *held = true;
      }

      self.begun += 1;

      return Some(slot);
    }

    if self.held.len() >= self.most_slots {
      self.turned_away += 1;

      return None;
    }

    self.held.push(true);
    self.begun += 1;

    Some(self.held.len() - 1)
  }

  /// Gives `slot` back because its frame's times were read. A slot no frame holds, or one
  /// that does not exist, is left alone.
  pub(super) fn arrived(&mut self, slot: usize) {
    if self.release(slot) {
      self.arrived += 1;
    }
  }

  /// Gives `slot` back because its frame's times could not be read. The frame stays counted
  /// in [`SlotLedger::without_times`].
  pub(super) fn lost(&mut self, slot: usize) {
    self.release(slot);
  }

  /// The most slots that were ever held at once, which is also how many exist.
  pub(super) fn most_held(&self) -> usize {
    self.held.len()
  }

  /// Frames whose times have not been read: those still on their way, those whose times
  /// were lost, and those that were turned away.
  pub(super) fn without_times(&self) -> u64 {
    self.begun - self.arrived + self.turned_away
  }

  /// Marks `slot` as held by no frame. `true` if a frame held it.
  fn release(&mut self, slot: usize) -> bool {
    match self.held.get_mut(slot) {
      Some(held) => std::mem::replace(held, false),
      None => false,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::SlotLedger;

  #[test]
  fn a_frame_takes_the_lowest_slot_no_frame_holds() {
    let mut ledger = SlotLedger::new(1000);

    assert_eq!(ledger.take(), Some(0));
    assert_eq!(ledger.take(), Some(1));
    assert_eq!(ledger.take(), Some(2));

    ledger.arrived(1);
    ledger.arrived(0);

    assert_eq!(ledger.take(), Some(0));
    assert_eq!(ledger.take(), Some(1));
  }

  #[test]
  fn a_slot_is_added_only_when_every_slot_is_held_so_their_number_is_the_most_held_at_once() {
    let mut ledger = SlotLedger::new(1000);

    assert_eq!(ledger.most_held(), 0);

    // A run that waits for each frame before the next holds one slot however long it is.
    for _ in 0..1000 {
      let slot = ledger.take().unwrap();

      assert_eq!(slot, 0);
      ledger.arrived(slot);
    }

    assert_eq!(ledger.most_held(), 1);

    // Five frames on their way at once need five, and no frame goes without.
    let slots: Vec<usize> = (0..5).map(|_| ledger.take().unwrap()).collect();

    assert_eq!(slots, [0, 1, 2, 3, 4]);
    assert_eq!(ledger.most_held(), 5);

    for slot in slots {
      ledger.arrived(slot);
    }

    // Fewer at once later does not shrink the count, and takes no new slot.
    assert_eq!(ledger.take(), Some(0));
    assert_eq!(ledger.most_held(), 5);
  }

  #[test]
  fn frames_without_times_are_those_on_their_way_and_those_that_were_lost() {
    let mut ledger = SlotLedger::new(1000);
    let first = ledger.take().unwrap();
    let second = ledger.take().unwrap();
    let third = ledger.take().unwrap();

    assert_eq!(ledger.without_times(), 3);

    ledger.arrived(first);
    assert_eq!(ledger.without_times(), 2);

    // A lost frame frees its slot and stays counted.
    ledger.lost(second);
    assert_eq!(ledger.without_times(), 2);
    assert_eq!(ledger.take(), Some(first));

    ledger.arrived(first);
    ledger.arrived(third);
    assert_eq!(ledger.without_times(), 1);
  }

  #[test]
  fn giving_back_a_slot_twice_or_one_that_does_not_exist_counts_nothing() {
    let mut ledger = SlotLedger::new(1000);
    let slot = ledger.take().unwrap();

    ledger.arrived(slot);
    ledger.arrived(slot);
    ledger.arrived(99);
    ledger.lost(99);

    assert_eq!(ledger.without_times(), 0);
    assert_eq!(ledger.most_held(), 1);
  }

  #[test]
  fn a_frame_that_finds_as_many_slots_as_there_may_be_all_held_is_turned_away_and_counted() {
    let mut ledger = SlotLedger::new(2);
    let first = ledger.take().unwrap();
    let second = ledger.take().unwrap();

    assert_eq!(ledger.take(), None);
    assert_eq!(ledger.take(), None);
    assert_eq!(ledger.most_held(), 2);

    ledger.arrived(first);
    ledger.arrived(second);

    // Both that held a slot arrived; the two turned away stay without times for good.
    assert_eq!(ledger.without_times(), 2);
    // A slot given back is there for the next frame.
    assert_eq!(ledger.take(), Some(first));
  }
}
