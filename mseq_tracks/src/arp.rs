use alloc::vec::Vec;
#[cfg(feature = "std")]
use std::io::Read;

use mseq_core::{DeteTrack, MidiNote, Note};

use crate::Rate;

/// Create a new arpeggiator track following the notes in `pattern`, one note every `rate`, each
/// held for half of it. The `root` note is used for transposition. The track will be played on
/// the MIDI channel with `channel_id`.
pub fn new(
    pattern: Vec<MidiNote>,
    rate: Rate,
    root: Note,
    channel_id: u8,
    name: &str,
) -> DeteTrack {
    let ticks = rate.ticks();
    let notes = pattern
        .iter()
        .enumerate()
        .map(|(s, t)| (*t, ticks * s as u32, ticks / 2))
        .collect();
    let len = pattern.len() as u32 * ticks;
    DeteTrack::new(len, notes, root, channel_id, name)
}

#[cfg(feature = "std")]
use std::path::Path;

#[cfg(feature = "std")]
use crate::TrackError;
/// Load an arpeggiator track from a csv file (`filename`), one note every `rate`. Refer to
/// this [`example`] for an example file. The `root` note is used for transposition. The track
/// will be played on the MIDI channel with `channel_id`.
///
/// [`example`]: https://github.com/MF-Room/mseq/tree/main/examples/res/arp_0.csv
#[cfg(feature = "std")]
pub fn load_from_file<P: AsRef<Path>>(
    filename: P,
    rate: Rate,
    root: Note,
    channel_id: u8,
    name: &str,
) -> Result<DeteTrack, TrackError> {
    let mut rdr = csv::Reader::from_path(filename)?;
    load_from_reader(&mut rdr, rate, root, channel_id, name)
}

#[cfg(feature = "std")]
pub(crate) fn load_from_reader<R: Read>(
    rdr: &mut csv::Reader<R>,
    rate: Rate,
    root: Note,
    channel_id: u8,
    name: &str,
) -> Result<DeteTrack, TrackError> {
    let pattern = rdr
        .deserialize::<MidiNote>()
        .collect::<Result<Vec<_>, _>>()?;
    Ok(new(pattern, rate, root, channel_id, name))
}
