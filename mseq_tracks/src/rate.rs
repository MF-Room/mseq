use mseq_core::TICKS_PER_BEAT;
use serde::{Deserialize, Serialize};

/// The length of one step of a pattern: one note of an arpeggio, one cell of a drum grid.
///
/// mseq's clock runs at [`TICKS_PER_BEAT`], 24 ticks a quarter note (the steps of
/// [`Context::get_step`]);
/// [`Rate::ticks`] gives each rate in those ticks. In a file, a rate is written as on a drum
/// machine: `1/4`, `1/8`, `1/8T`, `1/16` or `1/16T`.
///
/// [`Context::get_step`]: mseq_core::Context::get_step
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Rate {
    /// A quarter note, 24 ticks.
    #[serde(rename = "1/4")]
    Quarter,
    /// An eighth note, 12 ticks.
    #[serde(rename = "1/8")]
    Eighth,
    /// An eighth-note triplet, 8 ticks: three in a quarter note.
    #[serde(rename = "1/8T")]
    EighthTriplet,
    /// A sixteenth note, 6 ticks.
    #[default]
    #[serde(rename = "1/16")]
    Sixteenth,
    /// A sixteenth-note triplet, 4 ticks: six in a quarter note.
    #[serde(rename = "1/16T")]
    SixteenthTriplet,
}

impl Rate {
    /// The length of the step in clock ticks, 24 a quarter note.
    pub const fn ticks(self) -> u32 {
        match self {
            Rate::Quarter => TICKS_PER_BEAT,
            Rate::Eighth => TICKS_PER_BEAT / 2,
            Rate::EighthTriplet => TICKS_PER_BEAT / 3,
            Rate::Sixteenth => TICKS_PER_BEAT / 4,
            Rate::SixteenthTriplet => TICKS_PER_BEAT / 6,
        }
    }
}
