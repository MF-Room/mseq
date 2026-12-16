# mseq_tracks

[![doc](https://docs.rs/mseq_tracks/badge.svg)](https://docs.rs/mseq_tracks) [![crates.io](https://img.shields.io/crates/v/mseq_tracks.svg)](https://crates.io/crates/mseq_tracks)

Track builders and loaders for the [`mseq`](https://crates.io/crates/mseq) sequencer. This crate
turns high level musical descriptions (acid patterns, arpeggios, clock dividers, drum grids, MIDI
files) into the `DeteTrack` type that the sequencer plays.

You do not normally depend on it directly: `mseq` re-exports every module below, so
`mseq::acid::load_from_file(..)` works out of the box.

## Track Types

| Module | Produces | Built from |
|---|---|---|
| `acid` | TB-303 style patterns, with rests and ties | `acid::new` or a CSV file |
| `arp` | Arpeggios at any `Rate`, triplets included | `arp::new` or a CSV file |
| `div` | Clock divider patterns triggering a single note | `div::new` or a CSV file |
| `drum` | One track per drum, a velocity per step, each drum looping at its own length | `drum::new` or a CSV grid |
| `midi` | A single track MIDI file | `midi::load_from_file` |

Every entry returns a `DeteTrack`, ready to be played from `Conductor::update`.

`Rate` is the length of a step for `arp` and `drum`: `Quarter`, `Eighth`, `EighthTriplet`,
`Sixteenth` or `SixteenthTriplet` (`1/4`, `1/8`, `1/8T`, `1/16`, `1/16T` in a file).

## Drum Grids

One column per drum, one row per step, a velocity in each cell: 0 is a rest, 1 to 127 a hit. A
blank cell ends its drum's loop, so each drum can loop at its own length. Lines starting with
`#` are comments.

```text
# Sixteenths: the kick loops every 4 steps, the closed hat every 3.
kick, closed
 100,     80
   0,      0
   0,     45
   0,
```

```rust
use mseq::{Rate, Track};

// The column names, and the MIDI note of each drum
let kit = [("kick", 36), ("closed", 42)];
let mut drums = mseq::drum::load_from_file("grid.csv", &kit, Rate::Sixteenth, 10).unwrap();

// From Conductor::update, play every drum at the current step:
let instructions: Vec<_> = drums.iter_mut().flat_map(|d| d.play_step(ctx.get_step())).collect();
```

## Example

```rust
use mseq::{Note, Track};

let mut acid = mseq::acid::load_from_file("examples/res/acid_0.csv", Note::A, 1, "my_acid").unwrap();

// From Conductor::update, play the track at the current step:
let instructions = acid.play_step(ctx.get_step());
```

Sample CSV files live in [examples/res](https://github.com/MF-Room/mseq/tree/main/examples/res).

## Feature Flags

- `std` (default): file loading and the `TrackError` type. Without it the crate is `no_std`,
  the `midi` module disappears, and only the in-memory builders `acid::new`,
  `arp::new`, `div::new` and `drum::new` remain.

## License

Licensed under the GNU Lesser General Public License, version 2.1 only (`LGPL-2.1-only`). See
[LICENSE](https://github.com/MF-Room/mseq/blob/main/mseq_tracks/LICENSE).

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in mseq_tracks by
you shall be licensed as LGPL-2.1-only, without any additional terms or conditions.
