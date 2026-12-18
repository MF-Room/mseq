//! # MSeq Tracks
//!
//! Track builders and loaders for the [`mseq`](https://crates.io/crates/mseq) sequencer.
//! This crate turns high level musical descriptions (acid patterns, arpeggios, dividers, drum
//! grids, MIDI files) into the [`DeteTrack`] type that the sequencer plays. [`Rate`] sets the
//! length of a step, for the arpeggios and the drum grids.
//!
//! You do not normally depend on it directly: `mseq` re-exports every module below, so
//! `mseq::acid::load_from_file(..)` works out of the box.
//!
//! [`DeteTrack`]: mseq_core::DeteTrack

#![warn(missing_docs)]
#![cfg_attr(not(feature = "std"), no_std)]

extern crate alloc;

/// The `acid` module provides tools for generating and loading acid-style
/// tracks into MSeq.
pub mod acid;
/// The `arp` module provides tools for generating and loading arp-style
/// tracks into MSeq.
pub mod arp;
/// The `div` module provides tools for generating and loading clock divider-style
/// tracks into MSeq.
pub mod div;
/// The `drum` module provides tools for generating and loading drum grids into MSeq: one track
/// per drum, one velocity per step.
pub mod drum;
mod rate;

pub use rate::Rate;

#[cfg(feature = "std")]
/// The `midi` module provides tools for generating and loading MIDI
/// tracks into MSeq.
pub mod midi;

#[cfg(feature = "std")]
use thiserror::Error;

/// An error type representing issues that may occur when loading or generating
/// tracks.
#[cfg(feature = "std")]
#[derive(Error, Debug)]
pub enum TrackError {
    /// Error type related to CSV file parsing
    #[cfg(feature = "std")]
    #[error("Failed to parse csv file [{f}: {l}]\n\t{0}", f=file!(), l=line!())]
    Reading(#[from] csv::Error),
    /// I/O error while reading from file
    #[cfg(feature = "std")]
    #[error("Failed to read file: {0}")]
    Io(#[from] std::io::Error),
    /// MIDI parsing error from `midly`
    #[cfg(feature = "std")]
    #[error("Midly error: {0}")]
    Midly(#[from] midly::Error),
    /// Error indicating that a note was started multiple times without being released (MIDI files only).
    #[cfg(feature = "std")]
    #[error("Cannot play the same note before it ends")]
    DuplicateNote,
    /// Error raised when a note-off event occurs for a note that was never started (MIDI files only).
    #[cfg(feature = "std")]
    #[error("Cannot end a note before playing it")]
    WrongNoteOff,
    /// Error raised when the MIDI file does not contain exactly one track.
    #[cfg(feature = "std")]
    #[error("Midi file doesn't contain exactly one track")]
    BadFormat,
    /// Error raised when the MIDI file's timing isn't supported: timecode, or fewer than
    /// [`TICKS_PER_BEAT`](mseq_core::TICKS_PER_BEAT) ticks a beat.
    #[cfg(feature = "std")]
    #[error("Unsupported timing specification")]
    BadTiming,
    /// Error raised when a drum grid's column names a drum that the kit doesn't have.
    #[cfg(feature = "std")]
    #[error("Drum {0} is not in the kit")]
    UnknownDrum(String),
    /// Error raised when a drum grid has two columns for the same drum.
    #[cfg(feature = "std")]
    #[error("Drum {0} has two columns")]
    DuplicateDrum(String),
    /// Error raised when a drum grid's column has no step: no row, or a blank first cell.
    #[cfg(feature = "std")]
    #[error("Drum {0} has no step")]
    EmptyDrum(String),
    /// Error raised when a drum grid's cell is neither blank nor a velocity from 0 to 127.
    #[cfg(feature = "std")]
    #[error("Drum {drum}, step {step}: {cell} is not a velocity (0 to 127)")]
    BadVelocity {
        /// The drum of the column.
        drum: String,
        /// The step of the cell: its row, after the drum names, counted from 1.
        step: u32,
        /// The cell's text.
        cell: String,
    },
    /// Error raised when a drum grid's cell follows a blank one in its column: the blank cell
    /// ended the drum's loop.
    #[cfg(feature = "std")]
    #[error("Drum {drum}, step {step}: a cell after the end of the loop (a blank cell above)")]
    CellAfterEnd {
        /// The drum of the column.
        drum: String,
        /// The step of the cell: its row, after the drum names, counted from 1.
        step: u32,
    },
}
