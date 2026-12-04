# mseq_core

[![doc](https://docs.rs/mseq_core/badge.svg)](https://docs.rs/mseq_core) [![crates.io](https://img.shields.io/crates/v/mseq_core.svg)](https://crates.io/crates/mseq_core)

Core framework for building custom MIDI sequencers.
`mseq_core` provides the foundational traits and utilities needed to implement
your own MIDI sequencer, with a focus on portability and modularity.
This crate is built with `#![no_std]`, making it suitable for embedded platforms
as well as standard operating systems.

It is the portable engine only: it has no MIDI I/O and no run loop of its own, so it is always
used through a platform layer. On a desktop OS, use [`mseq`](https://crates.io/crates/mseq),
which wraps this crate and provides both.

## Getting Started

To create a custom sequencer, you typically:

- Implement the `Conductor` trait to define your sequencer's control logic.
  The sequencer starts paused, so call `context.start()` from `init` to get it playing.
- Define one or more tracks by either:
  - Implementing the `Track` trait for custom behavior.
  - Instantiating `DeteTrack` for deterministic, looping patterns.

## Architecture

You implement a `Conductor`, and optionally one or more `Track`s. The engine calls `init` once at
startup, `update` on every MIDI clock pulse, and `handle_input` whenever a MIDI message comes in.
Each of these calls receives a `Context` and returns a `Vec<Instruction>`: control changes and raw
messages are forwarded straight to the output, while notes are played on the step grid with their
note-offs scheduled for you. Transport (`start`, `pause`, `resume`, `quit`) is driven through the
`Context`. In slave mode, the engine also calls `context_changed` when the context changes between
two clock pulses; it only reads the context and returns nothing. This is the whole surface you deal
with:

<p align="center">
  <img src="https://raw.githubusercontent.com/MF-Room/mseq/main/docs/architecture.svg"
       alt="mseq_core: what the user implements and what the engine does with it" width="100%">
</p>

## Platform Support

- For OS-based systems, use the [`mseq`](https://crates.io/crates/mseq) crate, a reference implementation of `mseq_core` for standard platforms.
- For embedded development (e.g., STM32F4), see [`mseq_rt`](https://github.com/MF-Room/mseq_rt), which runs an app built on `mseq_core` on the MSeq board (STM32F413) as well as on the desktop.

## Crate Features

- No `std` dependency (`#![no_std]` compatible).
- Modular and extensible design.
- Reusable across multiple platforms.

## Feature Flags

- `get-size` (off by default): derives `GetSize` from
  [`get-size2`](https://crates.io/crates/get-size2) on `Note`, `MidiNote` and `DeteTrack`, so that
  tracks can be kept in a store that measures the values it caches, such as
  [`objshelf`](https://crates.io/crates/objshelf).

## License

Licensed under the GNU Lesser General Public License, version 2.1 only (`LGPL-2.1-only`). See
[LICENSE](https://github.com/MF-Room/mseq/blob/main/mseq_core/LICENSE).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in mseq_core by
you shall be licensed as LGPL-2.1-only, without any additional terms or conditions.
