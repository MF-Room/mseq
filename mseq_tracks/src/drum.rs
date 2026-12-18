#[cfg(feature = "std")]
use alloc::string::{String, ToString};
#[cfg(feature = "std")]
use alloc::vec::Vec;
#[cfg(feature = "std")]
use std::io::Read;

use mseq_core::{DeteTrack, MidiNote};

use crate::Rate;

/// Create the track of one drum from its `hits`, one per step of length `rate`: 0 is a rest, 1 to
/// 127 a hit at that velocity (a higher value plays at 127). Each hit lasts half a step, and the
/// track loops after its last step. `note` is the MIDI note number of the drum, from 0 to 127 (36
/// is the kick of a General MIDI kit; a higher value plays 127). The track will be played on the
/// MIDI channel with `channel_id`.
pub fn new(hits: &[u8], note: u8, rate: Rate, channel_id: u8, name: &str) -> DeteTrack {
    let note = note.min(127);
    let ticks = rate.ticks();
    let notes = hits
        .iter()
        .enumerate()
        .filter(|(_, vel)| **vel > 0)
        .map(|(step, vel)| {
            let hit = MidiNote::from_midi_value(note, (*vel).min(127));
            (hit, ticks * step as u32, ticks / 2)
        })
        .collect();
    let root = MidiNote::from_midi_value(note, 0).note;
    DeteTrack::new(ticks * hits.len() as u32, notes, root, channel_id, name)
}

#[cfg(feature = "std")]
use std::path::Path;

#[cfg(feature = "std")]
use crate::TrackError;

/// Load a drum grid from a csv file (`filename`): one track per drum, in the order of the file's
/// columns, each named after its drum. Refer to this [`example`] for an example file.
///
/// The first row names the drums, one per column, and `kit` gives the MIDI note number of each
/// name. Each following row is a step of length `rate`, and each cell the velocity of its drum on
/// that step: 0 is a rest, 1 to 127 a hit. A blank cell ends its drum's loop, so that each drum
/// can loop at its own length; the cells below it must stay blank. Lines starting with `#` are
/// comments, and the spaces around a cell are ignored.
///
/// ```text
/// # Sixteenths: the kick loops every 4 steps, the hats every 3.
/// kick, closed
///  100,     80
///    0,      0
///    0,     45
///    0,
/// ```
///
/// The tracks will be played on the MIDI channel with `channel_id`.
///
/// [`example`]: https://github.com/MF-Room/mseq/tree/main/examples/res/drum_0.csv
#[cfg(feature = "std")]
pub fn load_from_file<P: AsRef<Path>>(
    filename: P,
    kit: &[(&str, u8)],
    rate: Rate,
    channel_id: u8,
) -> Result<Vec<DeteTrack>, TrackError> {
    let file = fs_err::File::open(filename.as_ref())?;
    load_from_reader(file, kit, rate, channel_id)
}

/// One column of a drum grid, while it is read.
#[cfg(feature = "std")]
struct Column {
    name: String,
    note: u8,
    hits: Vec<u8>,
    /// A blank cell ended the drum's loop.
    ended: bool,
}

#[cfg(feature = "std")]
pub(crate) fn load_from_reader<R: Read>(
    reader: R,
    kit: &[(&str, u8)],
    rate: Rate,
    channel_id: u8,
) -> Result<Vec<DeteTrack>, TrackError> {
    let mut rdr = csv::ReaderBuilder::new()
        .comment(Some(b'#'))
        .trim(csv::Trim::All)
        .from_reader(reader);

    let mut columns: Vec<Column> = Vec::new();
    for name in rdr.headers()? {
        let &(_, note) = kit
            .iter()
            .find(|(drum, _)| *drum == name)
            .ok_or_else(|| TrackError::UnknownDrum(name.to_string()))?;
        if columns.iter().any(|c| c.name == name) {
            return Err(TrackError::DuplicateDrum(name.to_string()));
        }
        columns.push(Column {
            name: name.to_string(),
            note,
            hits: Vec::new(),
            ended: false,
        });
    }

    for (step, record) in (1..).zip(rdr.records()) {
        let record = record?;
        for (column, cell) in columns.iter_mut().zip(record.iter()) {
            if cell.is_empty() {
                column.ended = true;
            } else if column.ended {
                return Err(TrackError::CellAfterEnd {
                    drum: column.name.clone(),
                    step,
                });
            } else {
                let vel = cell.parse::<u8>().ok().filter(|vel| *vel <= 127);
                column.hits.push(vel.ok_or_else(|| TrackError::BadVelocity {
                    drum: column.name.clone(),
                    step,
                    cell: cell.to_string(),
                })?);
            }
        }
    }

    columns
        .iter()
        .map(|c| {
            if c.hits.is_empty() {
                Err(TrackError::EmptyDrum(c.name.clone()))
            } else {
                Ok(new(&c.hits, c.note, rate, channel_id, &c.name))
            }
        })
        .collect()
}

#[cfg(all(test, feature = "std"))]
mod tests {
    use super::*;
    use mseq_core::Track;

    const KIT: &[(&str, u8)] = &[("kick", 36), ("closed", 42), ("open", 46)];

    fn load(grid: &str) -> Result<Vec<DeteTrack>, TrackError> {
        load_from_reader(grid.as_bytes(), KIT, Rate::Sixteenth, 10)
    }

    /// The velocity of each step of `track` over `steps` sixteenths, 0 for a rest.
    fn velocities(track: &DeteTrack, steps: u32) -> Vec<u8> {
        (0..steps)
            .map(|s| match track.get_notes_start_at_step(6 * s).as_slice() {
                [] => 0,
                [(note, 3)] => note.vel,
                other => panic!("Unexpected notes at step {s}: {other:?}"),
            })
            .collect()
    }

    #[test]
    fn comments_spaces_and_loops() {
        let grid = "# a grid\n  closed , open\n 80, 0\n# a comment between rows\n0, 110\n45,\n";
        let tracks = load(grid).unwrap();
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].get_name(), "closed");
        assert_eq!(velocities(&tracks[0], 6), [80, 0, 45, 80, 0, 45]);
        assert_eq!(tracks[1].get_name(), "open");
        assert_eq!(velocities(&tracks[1], 4), [0, 110, 0, 110]);
        let open = tracks[1].get_notes_start_at_step(6);
        assert_eq!(open[0].0.midi_value(), 46);
    }

    #[test]
    fn unknown_drum() {
        assert!(matches!(
            load("kick,snare\n1,1\n"),
            Err(TrackError::UnknownDrum(d)) if d == "snare"
        ));
    }

    #[test]
    fn duplicate_drum() {
        assert!(matches!(
            load("kick,kick\n1,1\n"),
            Err(TrackError::DuplicateDrum(d)) if d == "kick"
        ));
    }

    #[test]
    fn velocity_above_127() {
        assert!(matches!(
            load("kick,open\n1,1\n0,128\n"),
            Err(TrackError::BadVelocity { drum, step: 2, cell }) if drum == "open" && cell == "128"
        ));
    }

    #[test]
    fn velocity_not_a_number() {
        assert!(matches!(
            load("kick\n# x is not a hit\n1\n# nor y\nx\n"),
            Err(TrackError::BadVelocity { drum, step: 2, cell }) if drum == "kick" && cell == "x"
        ));
    }

    #[test]
    fn cell_after_end() {
        assert!(matches!(
            load("kick,open\n1,1\n,1\n0,1\n"),
            Err(TrackError::CellAfterEnd { drum, step: 3 }) if drum == "kick"
        ));
    }

    #[test]
    fn empty_drum() {
        assert!(matches!(
            load("kick,open\n1,\n1,\n"),
            Err(TrackError::EmptyDrum(d)) if d == "open"
        ));
        assert!(matches!(
            load("kick\n"),
            Err(TrackError::EmptyDrum(d)) if d == "kick"
        ));
    }
}
