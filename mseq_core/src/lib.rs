//! # mseq_core
//!
//! Core framework for building custom MIDI sequencers.
//!
//! `mseq_core` provides the foundational traits and utilities needed to implement
//! your own MIDI sequencer, with a focus on portability and modularity.
//!
//! This crate is built with `#![no_std]`, making it suitable for embedded platforms
//! as well as standard operating systems.
//!
//! It is the portable engine only: it has no MIDI I/O and no run loop of its own, so it is always
//! used through a platform layer. On a desktop OS, use [`mseq`](https://crates.io/crates/mseq),
//! which wraps this crate and provides both.
//!
//! ## Getting Started
//!
//! To create a custom sequencer, you typically:
//!
//! - Implement the [`Conductor`] trait to define your sequencer's control logic.
//!   The sequencer starts paused, so call [`Context::start`] from [`Conductor::init`] to get it
//!   playing.
//! - Define one or more tracks by either:
//!   - Implementing the [`Track`] trait for custom behavior.
//!   - Instantiating [`DeteTrack`] for deterministic, looping patterns.
//!
//! ## Architecture
//!
//! See the [schematic](https://github.com/MF-Room/mseq/blob/main/mseq_core/README.md#architecture)
//! of what you implement and what the engine does with it.
//!
//! ## Platform Support
//!
//! - For OS-based systems, use the [`mseq`](https://crates.io/crates/mseq) crate, a reference implementation of `mseq_core` for standard platforms.
//! - For embedded development (e.g., STM32F4), see [`mseq_rt`](https://github.com/MF-Room/mseq_rt), which runs an app built on `mseq_core` on the MSeq board (STM32F413) as well as on the desktop.
//!
//! ## Crate Features
//!
//! - No `std` dependency (`#![no_std]` compatible).
//! - Modular and extensible design.
//! - Reusable across multiple platforms.
//!
//! ## Feature Flags
//!
//! - `get-size` (off by default): derives `GetSize` from
//!   [`get-size2`](https://crates.io/crates/get-size2) on [`Note`], [`MidiNote`] and
//!   [`DeteTrack`], so that tracks can be kept in a store that measures the values it caches, such
//!   as [`objshelf`](https://crates.io/crates/objshelf).

#![warn(missing_docs)]
#![no_std]

extern crate alloc;

mod bpm;
mod conductor;
mod context;
mod midi;
mod midi_controller;
mod midi_out;
mod note;
mod track;

pub use conductor::Conductor;
pub use context::*;
pub use midi::*;
pub use midi_controller::*;
pub use midi_out::MidiOut;
pub use note::Note;
pub use track::*;
