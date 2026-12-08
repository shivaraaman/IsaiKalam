//! The play queue: ordered entries, the current position, repeat and shuffle.
//!
//! Every queued track gets its own [`EntryId`], so one track can be queued many
//! times and the UI can still tell the copies apart. Indexes are always in play
//! order (the shuffled order while shuffled).

use std::collections::HashMap;

use crate::error::{CoreError, Result};
use crate::models::{EntryId, TrackId};
use crate::playback::shuffle::{shuffle_slice, SplitMix64};

/// What happens when a track or the whole queue ends.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum RepeatMode {
    /// Play through the queue once, then stop.
    #[default]
    Off,
    /// Replay the current track when it ends; Next still skips.
    One,
    /// Repeat the whole queue: the first entry follows the last.
    All,
}

impl RepeatMode {
    /// The mode after one press of the repeat button: Off -> All -> One -> Off.
    #[must_use]
    pub fn cycle(self) -> RepeatMode {
        match self {
            RepeatMode::Off => RepeatMode::All,
            RepeatMode::All => RepeatMode::One,
            RepeatMode::One => RepeatMode::Off,
        }
    }
}

/// One slot in the queue: a track plus an id that is unique within the queue.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueueEntry {
    /// Unique within its queue; starts at 1, increases and is never reused.
    pub entry_id: EntryId,
    /// The queued track.
    pub track_id: TrackId,
}

/// The play queue.
///
/// There is a current entry exactly when the queue is not empty. While
/// shuffled, the queue also remembers the original order, so
/// [`Queue::unshuffle`] can restore it.
#[derive(Debug, Clone, Default)]
pub struct Queue {
    /// Entries in play order (the shuffled order while shuffled).
    entries: Vec<QueueEntry>,
    /// Play-order index of the current entry; `None` only when empty.
    current: Option<usize>,
    /// What happens at the end of a track or of the queue.
    repeat_mode: RepeatMode,
    /// Entry ids in the original order; `Some` exactly while shuffled.
    original_order: Option<Vec<EntryId>>,
    /// The last entry id handed out (0 = none yet).
    last_entry_id: EntryId,
}

impl Queue {
    /// An empty queue (repeat off, not shuffled).
    pub fn new() -> Self {
        Self::default()
    }

    /// A queue of these tracks in order; the first one is current.
    pub fn from_track_ids(track_ids: impl IntoIterator<Item = impl Into<TrackId>>) -> Self {
        let mut queue = Self::new();
        queue.add_all(track_ids);
        queue
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True when the queue has no entries.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entries in play order (the shuffled order while shuffled).
    pub fn entries(&self) -> &[QueueEntry] {
        &self.entries
    }

    /// The track ids in play order, ready to hand to the platform player.
    pub fn track_ids(&self) -> Vec<TrackId> {
        self.entries.iter().map(|e| e.track_id.clone()).collect()
    }

    /// Play-order index of the current entry; `None` when the queue is empty.
    pub fn current_index(&self) -> Option<usize> {
        self.current
    }

    /// The current entry; `None` when the queue is empty.
    pub fn current(&self) -> Option<&QueueEntry> {
        self.current.and_then(|index| self.entries.get(index))
    }

    /// The repeat mode.
    pub fn repeat_mode(&self) -> RepeatMode {
        self.repeat_mode
    }

    /// Sets the repeat mode.
    pub fn set_repeat_mode(&mut self, mode: RepeatMode) {
        self.repeat_mode = mode;
    }

    /// True while the play order is shuffled.
    pub fn is_shuffled(&self) -> bool {
        self.original_order.is_some()
    }

    /// The user pressed Next: moves to the following entry and returns it.
    ///
    /// At the last entry, [`RepeatMode::All`] wraps to the first; `Off` and
    /// `One` return `None` and keep the current entry (playback stops).
    /// `One` does not block a skip. Returns `None` on an empty queue.
    #[allow(clippy::should_implement_trait)] // A media-control verb, not an iterator.
    pub fn next(&mut self) -> Option<&QueueEntry> {
        let index = self.current?;
        let target = if index + 1 < self.entries.len() {
            index + 1
        } else if self.repeat_mode == RepeatMode::All {
            0
        } else {
            return None;
        };
        self.current = Some(target);
        self.entries.get(target)
    }

    /// The current track ended on its own: returns the entry to play next.
    ///
    /// [`RepeatMode::One`] returns the same entry; `All` moves on and wraps;
    /// `Off` moves on, or returns `None` at the last entry (current unchanged).
    pub fn on_track_completed(&mut self) -> Option<&QueueEntry> {
        match self.repeat_mode {
            RepeatMode::One => self.current(),
            RepeatMode::Off | RepeatMode::All => self.next(),
        }
    }

    /// The user pressed Previous: moves to the preceding entry and returns it.
    ///
    /// At the first entry, [`RepeatMode::All`] wraps to the last; `Off` and
    /// `One` stay on the first entry and return it (restart). Returns `None`
    /// on an empty queue.
    pub fn previous(&mut self) -> Option<&QueueEntry> {
        let index = self.current?;
        let target = if index > 0 {
            index - 1
        } else if self.repeat_mode == RepeatMode::All {
            self.entries.len().saturating_sub(1)
        } else {
            0
        };
        self.current = Some(target);
        self.entries.get(target)
    }

    /// Makes the entry at play-order `index` current and returns it.
    ///
    /// Errors: [`CoreError::EmptyQueue`] on an empty queue,
    /// [`CoreError::IndexOutOfRange`] when `index >= len`.
    pub fn jump_to(&mut self, index: usize) -> Result<&QueueEntry> {
        let len = self.entries.len();
        if len == 0 {
            return Err(CoreError::EmptyQueue);
        }
        let entry = self
            .entries
            .get(index)
            .ok_or(CoreError::IndexOutOfRange { index, len })?;
        self.current = Some(index);
        Ok(entry)
    }

    /// Makes the entry with `entry_id` current and returns it.
    ///
    /// Errors: [`CoreError::EntryNotFound`] when no entry has this id.
    pub fn jump_to_entry(&mut self, entry_id: EntryId) -> Result<&QueueEntry> {
        let index = self
            .position_of(entry_id)
            .ok_or(CoreError::EntryNotFound { entry_id })?;
        self.jump_to(index)
    }

    /// Appends a track and returns its new entry id; on an empty queue it becomes current.
    ///
    /// While shuffled it is also appended to the end of the original order.
    pub fn add(&mut self, track_id: impl Into<TrackId>) -> EntryId {
        let entry = self.new_entry(track_id.into());
        let entry_id = entry.entry_id;
        self.entries.push(entry);
        if let Some(order) = &mut self.original_order {
            order.push(entry_id);
        }
        if self.current.is_none() {
            self.current = Some(self.entries.len() - 1);
        }
        entry_id
    }

    /// Appends tracks in order and returns their new entry ids.
    pub fn add_all(
        &mut self,
        track_ids: impl IntoIterator<Item = impl Into<TrackId>>,
    ) -> Vec<EntryId> {
        track_ids.into_iter().map(|id| self.add(id)).collect()
    }

    /// Inserts a track right after the current entry and returns its new entry id.
    ///
    /// On an empty queue it becomes the only entry and current. While shuffled
    /// it is also inserted right after the current entry in the original order.
    pub fn play_next(&mut self, track_id: impl Into<TrackId>) -> EntryId {
        let Some(current) = self.current else {
            return self.add(track_id);
        };
        let current_id = self.current_entry_id();
        let entry = self.new_entry(track_id.into());
        let entry_id = entry.entry_id;
        self.entries.insert(current + 1, entry);
        if let Some(order) = &mut self.original_order {
            let at = current_id
                .and_then(|id| order.iter().position(|&other| other == id))
                .map_or(order.len(), |position| position + 1);
            order.insert(at, entry_id);
        }
        entry_id
    }

    /// Removes the entry with `entry_id` and returns it.
    ///
    /// Removing an entry other than the current one keeps the same current
    /// entry. Removing the current entry makes the following entry current, or
    /// the previous one if it was last, or none when the queue becomes empty.
    ///
    /// Errors: [`CoreError::EntryNotFound`] when no entry has this id.
    pub fn remove(&mut self, entry_id: EntryId) -> Result<QueueEntry> {
        let index = self
            .position_of(entry_id)
            .ok_or(CoreError::EntryNotFound { entry_id })?;
        let removed = self.entries.remove(index);
        if let Some(order) = &mut self.original_order {
            order.retain(|&id| id != entry_id);
        }
        let len = self.entries.len();
        self.current = match self.current {
            _ if len == 0 => None,
            Some(current) if index < current => Some(current - 1),
            Some(current) if index == current => Some(index.min(len - 1)),
            other => other,
        };
        Ok(removed)
    }

    /// Moves the entry at play-order index `from` so that it ends up at `to`.
    ///
    /// The current entry stays current (its index may change). While shuffled
    /// only the play order changes, not the original order.
    ///
    /// Errors: [`CoreError::IndexOutOfRange`] when `from` or `to` is not below `len`.
    pub fn move_entry(&mut self, from: usize, to: usize) -> Result<()> {
        let len = self.entries.len();
        for index in [from, to] {
            if index >= len {
                return Err(CoreError::IndexOutOfRange { index, len });
            }
        }
        let current_id = self.current_entry_id();
        let entry = self.entries.remove(from);
        self.entries.insert(to, entry);
        self.current = current_id.and_then(|id| self.position_of(id));
        Ok(())
    }

    /// Shuffles the play order from `seed` and turns shuffle on.
    ///
    /// The current entry moves to play position 0; the other entries follow in
    /// their original order permuted by [`shuffled_indices`](crate::playback::shuffled_indices)
    /// with the same seed. Same queue and seed give the same order on every
    /// platform. Shuffling again reshuffles from the original order.
    pub fn shuffle(&mut self, seed: u64) {
        let original = match self.original_order.take() {
            Some(order) => order,
            None => self.entries.iter().map(|e| e.entry_id).collect(),
        };
        let current_id = self.current_entry_id();
        let mut rest: Vec<EntryId> = original
            .iter()
            .copied()
            .filter(|&id| Some(id) != current_id)
            .collect();
        shuffle_slice(&mut rest, &mut SplitMix64::new(seed));
        let play_order: Vec<EntryId> = current_id.into_iter().chain(rest).collect();
        self.reorder(&play_order);
        self.current = if self.entries.is_empty() {
            None
        } else {
            Some(0)
        };
        self.original_order = Some(original);
    }

    /// Turns shuffle off and restores the original order; the current entry stays current.
    ///
    /// Entries added while shuffled are included (`add` at the end, `play_next`
    /// after the entry that was current) and removed ones stay removed.
    pub fn unshuffle(&mut self) {
        if let Some(original) = self.original_order.take() {
            let current_id = self.current_entry_id();
            self.reorder(&original);
            self.current = current_id.and_then(|id| self.position_of(id));
        }
    }

    /// Removes every entry. Keeps the repeat mode, turns shuffle off; entry ids are not reused.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.current = None;
        self.original_order = None;
    }

    /// A new entry with the next entry id.
    fn new_entry(&mut self, track_id: TrackId) -> QueueEntry {
        // u64 ids do not run out in practice; wrapping only avoids a debug-build panic.
        self.last_entry_id = self.last_entry_id.wrapping_add(1);
        QueueEntry {
            entry_id: self.last_entry_id,
            track_id,
        }
    }

    /// Play-order index of the entry with `entry_id`.
    fn position_of(&self, entry_id: EntryId) -> Option<usize> {
        self.entries.iter().position(|e| e.entry_id == entry_id)
    }

    /// Entry id of the current entry.
    fn current_entry_id(&self) -> Option<EntryId> {
        self.current().map(|e| e.entry_id)
    }

    /// Sorts the entries into the order of `ids`. Entries missing from `ids`
    /// (never expected) keep their relative order at the end instead of being lost.
    fn reorder(&mut self, ids: &[EntryId]) {
        let rank: HashMap<EntryId, usize> =
            ids.iter().enumerate().map(|(i, &id)| (id, i)).collect();
        self.entries
            .sort_by_key(|e| rank.get(&e.entry_id).copied().unwrap_or(usize::MAX));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::ErrorKind;
    use crate::playback::shuffle::shuffled_indices;

    const MODES: [RepeatMode; 3] = [RepeatMode::Off, RepeatMode::One, RepeatMode::All];

    fn track(entry: Option<&QueueEntry>) -> Option<&str> {
        entry.map(|e| e.track_id.as_str())
    }

    fn entry_ids(queue: &Queue) -> Vec<EntryId> {
        queue.entries().iter().map(|e| e.entry_id).collect()
    }

    fn numbered(len: usize) -> Queue {
        Queue::from_track_ids((0..len).map(|i| format!("t{i}")))
    }

    #[test]
    fn repeat_mode_defaults_to_off_and_cycles_like_spotify() {
        assert_eq!(RepeatMode::default(), RepeatMode::Off);
        assert_eq!(RepeatMode::Off.cycle(), RepeatMode::All);
        assert_eq!(RepeatMode::All.cycle(), RepeatMode::One);
        assert_eq!(RepeatMode::One.cycle(), RepeatMode::Off);
    }

    #[test]
    fn new_and_from_track_ids_set_up_the_current_entry() {
        let empty = Queue::new();
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.current_index(), None);
        assert!(empty.current().is_none());
        assert_eq!(empty.repeat_mode(), RepeatMode::Off);
        assert!(!empty.is_shuffled());
        assert!(Queue::from_track_ids(Vec::<String>::new())
            .current()
            .is_none());

        let queue = Queue::from_track_ids(["a", "b", "c"]);
        assert_eq!(queue.len(), 3);
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(track(queue.current()), Some("a"));
        assert_eq!(queue.track_ids(), ["a", "b", "c"]);
        assert_eq!(entry_ids(&queue), [1, 2, 3]);
    }

    #[test]
    fn empty_queue_navigation_returns_none_or_errors() {
        for mode in MODES {
            let mut queue = Queue::new();
            queue.set_repeat_mode(mode);
            assert!(queue.next().is_none());
            assert!(queue.previous().is_none());
            assert!(queue.on_track_completed().is_none());
            assert_eq!(queue.jump_to(0).unwrap_err().kind(), ErrorKind::EmptyQueue);
            assert_eq!(
                queue.jump_to_entry(1).unwrap_err().kind(),
                ErrorKind::EntryNotFound
            );
            assert_eq!(
                queue.remove(1).unwrap_err().kind(),
                ErrorKind::EntryNotFound
            );
            assert_eq!(
                queue.move_entry(0, 0).unwrap_err().kind(),
                ErrorKind::IndexOutOfRange
            );
            assert_eq!(queue.current_index(), None);
            assert!(queue.track_ids().is_empty());
        }
    }

    #[test]
    fn one_track_queue_under_each_repeat_mode() {
        let mut queue = Queue::from_track_ids(["a"]);

        queue.set_repeat_mode(RepeatMode::Off);
        assert!(queue.next().is_none());
        assert_eq!(track(queue.previous()), Some("a"));
        assert!(queue.on_track_completed().is_none());
        assert_eq!(queue.current_index(), Some(0));

        queue.set_repeat_mode(RepeatMode::One);
        assert!(queue.next().is_none());
        assert_eq!(track(queue.previous()), Some("a"));
        assert_eq!(track(queue.on_track_completed()), Some("a"));
        assert_eq!(queue.current_index(), Some(0));

        queue.set_repeat_mode(RepeatMode::All);
        assert_eq!(track(queue.next()), Some("a"));
        assert_eq!(track(queue.previous()), Some("a"));
        assert_eq!(track(queue.on_track_completed()), Some("a"));
        assert_eq!(queue.current_index(), Some(0));
    }

    #[test]
    fn repeat_off_restarts_the_first_entry_and_stops_after_the_last() {
        let mut queue = Queue::from_track_ids(["a", "b", "c"]);
        assert_eq!(track(queue.previous()), Some("a"));
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(track(queue.next()), Some("b"));
        assert_eq!(track(queue.on_track_completed()), Some("c"));
        assert!(queue.next().is_none());
        assert!(queue.on_track_completed().is_none());
        assert_eq!(queue.current_index(), Some(2));
        assert_eq!(track(queue.previous()), Some("b"));
    }

    #[test]
    fn repeat_one_replays_on_completion_but_lets_the_user_skip() {
        let mut queue = Queue::from_track_ids(["a", "b", "c"]);
        queue.set_repeat_mode(RepeatMode::One);
        assert_eq!(track(queue.previous()), Some("a"));
        assert_eq!(track(queue.on_track_completed()), Some("a"));
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(track(queue.next()), Some("b"));
        assert_eq!(track(queue.next()), Some("c"));
        assert_eq!(track(queue.on_track_completed()), Some("c"));
        assert!(queue.next().is_none());
        assert_eq!(queue.current_index(), Some(2));
        assert_eq!(track(queue.previous()), Some("b"));
    }

    #[test]
    fn repeat_all_wraps_at_both_ends() {
        let mut queue = Queue::from_track_ids(["a", "b", "c"]);
        queue.set_repeat_mode(RepeatMode::All);
        assert_eq!(track(queue.previous()), Some("c"));
        assert_eq!(queue.current_index(), Some(2));
        assert_eq!(track(queue.next()), Some("a"));
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(track(queue.on_track_completed()), Some("b"));
        assert_eq!(track(queue.on_track_completed()), Some("c"));
        assert_eq!(track(queue.on_track_completed()), Some("a"));
    }

    #[test]
    fn duplicate_tracks_get_distinct_entry_ids_that_are_never_reused() {
        let mut queue = Queue::from_track_ids(["a", "a", "b"]);
        assert_eq!(entry_ids(&queue), [1, 2, 3]);
        assert_eq!(queue.add("a"), 4);
        assert_eq!(queue.add_all(["a", "c"]), [5, 6]);
        assert_eq!(queue.play_next("a"), 7);
        queue.remove(6).unwrap();
        assert_eq!(queue.add("d"), 8);
        queue.clear();
        assert_eq!(queue.add("e"), 9);
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(Queue::default().add("x"), 1);
    }

    #[test]
    fn jump_to_and_jump_to_entry_select_one_copy_of_a_duplicate() {
        let mut queue = Queue::from_track_ids(["a", "b", "a"]);
        assert_eq!(queue.jump_to(2).unwrap().entry_id, 3);
        assert_eq!(queue.current_index(), Some(2));
        assert_eq!(queue.jump_to_entry(1).unwrap().track_id, "a");
        assert_eq!(queue.current_index(), Some(0));
        assert!(matches!(
            queue.jump_to(3).unwrap_err(),
            CoreError::IndexOutOfRange { index: 3, len: 3 }
        ));
        assert!(matches!(
            queue.jump_to_entry(42).unwrap_err(),
            CoreError::EntryNotFound { entry_id: 42 }
        ));
        assert_eq!(queue.current_index(), Some(0));
    }

    #[test]
    fn remove_before_current_keeps_the_current_entry() {
        let mut queue = Queue::from_track_ids(["a", "b", "c", "d"]);
        queue.jump_to(2).unwrap();
        let removed = queue.remove(1).unwrap();
        assert_eq!(
            removed,
            QueueEntry {
                entry_id: 1,
                track_id: "a".into()
            }
        );
        assert_eq!(track(queue.current()), Some("c"));
        assert_eq!(queue.current_index(), Some(1));
    }

    #[test]
    fn remove_after_current_keeps_the_current_entry() {
        let mut queue = Queue::from_track_ids(["a", "b", "c", "d"]);
        queue.jump_to(1).unwrap();
        queue.remove(4).unwrap();
        assert_eq!(queue.track_ids(), ["a", "b", "c"]);
        assert_eq!(track(queue.current()), Some("b"));
        assert_eq!(queue.current_index(), Some(1));
    }

    #[test]
    fn remove_current_makes_the_following_entry_current() {
        let mut queue = Queue::from_track_ids(["a", "b", "c", "d"]);
        queue.jump_to(1).unwrap();
        queue.remove(2).unwrap();
        assert_eq!(track(queue.current()), Some("c"));
        assert_eq!(queue.current_index(), Some(1));
    }

    #[test]
    fn remove_current_last_entry_makes_the_previous_one_current() {
        let mut queue = Queue::from_track_ids(["a", "b", "c", "d"]);
        queue.jump_to(3).unwrap();
        queue.remove(4).unwrap();
        assert_eq!(track(queue.current()), Some("c"));
        assert_eq!(queue.current_index(), Some(2));
        assert_eq!(
            queue.remove(4).unwrap_err().kind(),
            ErrorKind::EntryNotFound
        );
    }

    #[test]
    fn removing_the_only_entry_empties_the_queue() {
        let mut queue = Queue::from_track_ids(["a"]);
        assert_eq!(queue.remove(1).unwrap().track_id, "a");
        assert!(queue.is_empty());
        assert_eq!(queue.current_index(), None);
        assert!(queue.next().is_none());
        assert_eq!(queue.add("b"), 2);
        assert_eq!(track(queue.current()), Some("b"));
    }

    #[test]
    fn move_entry_keeps_the_current_entry() {
        let mut queue = Queue::from_track_ids(["a", "b", "c", "d", "e"]);
        queue.jump_to(2).unwrap();
        queue.move_entry(0, 4).unwrap();
        assert_eq!(queue.track_ids(), ["b", "c", "d", "e", "a"]);
        assert_eq!(track(queue.current()), Some("c"));
        assert_eq!(queue.current_index(), Some(1));
        queue.move_entry(4, 0).unwrap();
        assert_eq!(queue.track_ids(), ["a", "b", "c", "d", "e"]);
        assert_eq!(queue.current_index(), Some(2));
        queue.move_entry(2, 4).unwrap();
        assert_eq!(queue.track_ids(), ["a", "b", "d", "e", "c"]);
        assert_eq!(queue.current_index(), Some(4));
        queue.move_entry(3, 3).unwrap();
        assert_eq!(queue.track_ids(), ["a", "b", "d", "e", "c"]);
        assert!(matches!(
            queue.move_entry(5, 0).unwrap_err(),
            CoreError::IndexOutOfRange { index: 5, len: 5 }
        ));
        assert!(matches!(
            queue.move_entry(0, 7).unwrap_err(),
            CoreError::IndexOutOfRange { index: 7, len: 5 }
        ));
        assert_eq!(queue.track_ids(), ["a", "b", "d", "e", "c"]);
        assert_eq!(track(queue.current()), Some("c"));
    }

    #[test]
    fn play_next_inserts_right_after_the_current_entry() {
        let mut queue = Queue::from_track_ids(["a", "b", "c"]);
        queue.jump_to(1).unwrap();
        let x = queue.play_next("x");
        assert_eq!(queue.track_ids(), ["a", "b", "x", "c"]);
        let y = queue.play_next("y");
        assert_eq!(queue.track_ids(), ["a", "b", "y", "x", "c"]);
        assert_eq!(track(queue.current()), Some("b"));
        assert_eq!(queue.next().map(|e| e.entry_id), Some(y));
        assert_eq!(queue.next().map(|e| e.entry_id), Some(x));
    }

    #[test]
    fn add_and_play_next_on_an_empty_queue_become_current() {
        let mut queue = Queue::new();
        assert_eq!(queue.play_next("a"), 1);
        assert_eq!(queue.current_index(), Some(0));
        assert_eq!(track(queue.current()), Some("a"));

        let mut queue = Queue::new();
        queue.add("b");
        assert_eq!(track(queue.current()), Some("b"));
        queue.add("c");
        assert_eq!(track(queue.current()), Some("b"));
    }

    #[test]
    fn seeded_shuffle_is_deterministic_and_keeps_the_current_entry_first() {
        let mut first = numbered(20);
        first.jump_to(7).unwrap();
        let current = first.current().cloned();
        let mut second = first.clone();
        first.shuffle(42);
        second.shuffle(42);
        assert!(first.is_shuffled());
        assert_eq!(first.entries(), second.entries());
        assert_eq!(first.current_index(), Some(0));
        assert_eq!(first.current().cloned(), current);
        let mut sorted = entry_ids(&first);
        sorted.sort_unstable();
        assert_eq!(sorted, (1..=20).collect::<Vec<EntryId>>());
    }

    #[test]
    fn queue_shuffle_applies_shuffled_indices_to_the_other_entries() {
        let mut queue = numbered(10);
        queue.jump_to(3).unwrap();
        let original = queue.track_ids();
        queue.shuffle(99);
        let rest: Vec<String> = original
            .iter()
            .enumerate()
            .filter(|&(i, _)| i != 3)
            .map(|(_, id)| id.clone())
            .collect();
        let mut expected = vec![original[3].clone()];
        expected.extend(
            shuffled_indices(rest.len(), 99)
                .into_iter()
                .map(|i| rest[i].clone()),
        );
        assert_eq!(queue.track_ids(), expected);
    }

    #[test]
    fn different_seeds_give_different_orders_for_twenty_entries() {
        let mut one = numbered(20);
        let mut two = one.clone();
        one.shuffle(1);
        two.shuffle(2);
        assert_ne!(one.entries(), two.entries());
        assert_eq!(one.entries()[0], two.entries()[0]);
    }

    #[test]
    fn shuffling_again_reshuffles_from_the_original_order() {
        let mut queue = numbered(12);
        queue.jump_to(4).unwrap();
        let mut fresh = queue.clone();
        queue.shuffle(5);
        queue.move_entry(3, 9).unwrap();
        queue.shuffle(6);
        fresh.shuffle(6);
        assert_eq!(queue.entries(), fresh.entries());
        queue.unshuffle();
        assert_eq!(queue.track_ids(), numbered(12).track_ids());
        assert_eq!(queue.current_index(), Some(4));
    }

    #[test]
    fn unshuffle_restores_the_original_order_with_changes_made_while_shuffled() {
        let mut queue = Queue::from_track_ids(["a", "b", "c", "d", "e", "f"]);
        queue.jump_to(2).unwrap();
        queue.shuffle(2024);
        assert_eq!(track(queue.current()), Some("c"));
        assert_eq!(queue.add("g"), 7);
        assert_eq!(queue.play_next("x"), 8);
        assert_eq!(queue.entries()[1].track_id, "x");
        queue.remove(2).unwrap();
        let last = queue.len() - 1;
        queue.move_entry(1, last).unwrap();
        assert!(queue.next().is_some());
        let current = queue.current().cloned();
        queue.unshuffle();
        assert!(!queue.is_shuffled());
        assert_eq!(queue.track_ids(), ["a", "c", "x", "d", "e", "f", "g"]);
        assert_eq!(queue.current().cloned(), current);
        queue.unshuffle();
        assert_eq!(queue.track_ids(), ["a", "c", "x", "d", "e", "f", "g"]);
    }

    #[test]
    fn shuffling_empty_and_one_entry_queues_is_safe() {
        let mut empty = Queue::new();
        empty.shuffle(7);
        assert!(empty.is_shuffled());
        assert!(empty.is_empty());
        assert_eq!(empty.current_index(), None);
        let id = empty.add("a");
        assert_eq!(empty.current_index(), Some(0));
        empty.unshuffle();
        assert!(!empty.is_shuffled());
        assert_eq!(entry_ids(&empty), [id]);

        let mut one = Queue::from_track_ids(["solo"]);
        one.shuffle(7);
        assert!(one.is_shuffled());
        assert_eq!(one.track_ids(), ["solo"]);
        assert_eq!(one.current_index(), Some(0));
        one.unshuffle();
        assert_eq!(one.track_ids(), ["solo"]);
        assert_eq!(one.current_index(), Some(0));
    }

    #[test]
    fn clear_keeps_repeat_mode_and_turns_shuffle_off() {
        let mut queue = numbered(5);
        queue.set_repeat_mode(RepeatMode::All);
        queue.shuffle(3);
        queue.clear();
        assert!(queue.is_empty());
        assert_eq!(queue.current_index(), None);
        assert!(!queue.is_shuffled());
        assert_eq!(queue.repeat_mode(), RepeatMode::All);
        assert!(queue.next().is_none());
        assert_eq!(queue.add("z"), 6);
        assert_eq!(queue.current_index(), Some(0));
    }
}
