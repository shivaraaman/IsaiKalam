//! Playback rules: the play queue, repeat modes and seeded shuffling.
//!
//! Dart owns the live player; this module decides what plays next and in
//! which order, so the rules are the same on every platform.

#![warn(missing_docs)]

pub mod queue;
pub mod shuffle;

pub use queue::{Queue, QueueEntry, RepeatMode};
pub use shuffle::{shuffled_indices, SplitMix64};
