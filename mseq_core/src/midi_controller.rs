use alloc::vec;
use alloc::vec::Vec;
use core::hash::{Hash, Hasher};

use hashbrown::{HashMap, HashSet};
use log::error;

use crate::MidiMessage;
use crate::midi::{MidiNote, is_valid_channel};
use crate::midi_out::MidiOut;

const MAX_MIDI_CHANNEL: u8 = 16;

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
struct NotePlay {
    midi_note: MidiNote,
    channel_id: u8,
}

impl Hash for NotePlay {
    fn hash<H: Hasher>(&self, state: &mut H) {
        (self.midi_note.midi_value() as u32 + MAX_MIDI_CHANNEL as u32 * self.channel_id as u32)
            .hash(state);
    }
}

/// Represents instructions that can be interpreted and processed by the [`MidiController`].
///
/// These instructions are used to generate and send MIDI messages.
#[derive(PartialEq, Debug, Clone, Copy)]
pub enum Instruction {
    /// Plays a note for a specified duration on a given MIDI channel.
    PlayNote {
        /// The MIDI note to play.
        midi_note: MidiNote,
        /// Duration of the note in MIDI clock ticks, [`TICKS_PER_BEAT`](crate::TICKS_PER_BEAT) a
        /// quarter note.
        len: u32,
        /// The MIDI channel to send the message on (1–16).
        channel_id: u8,
    },
    /// Starts playing a MIDI note without specifying a duration.
    ///
    /// Requires a corresponding [`Instruction::StopNote`] to stop the note.
    StartNote {
        /// The MIDI note to start.
        midi_note: MidiNote,
        /// MIDI channel (1–16) to use.
        channel_id: u8,
    },
    /// Stops a previously started MIDI note.
    StopNote {
        /// The MIDI note to stop.
        midi_note: MidiNote,
        /// MIDI channel (1–16) used when the note was started.
        channel_id: u8,
    },
    /// Sends a MIDI Control Change (CC) message.
    SendCC {
        /// MIDI channel (1–16).
        channel_id: u8,
        /// The controller number (0–127).
        parameter: u8,
        /// The controller value (0–127).
        value: u8,
    },
    /// Sends a MIDI Pitch Bend message.
    SendPitchBend {
        /// MIDI channel (1–16).
        channel_id: u8,
        /// The pitch bend value (0–16,383).
        value: u16,
    },
    /// Stops all currently playing notes.
    StopAllNotes,
    /// Sends a raw MIDI message directly.
    MidiMessage {
        /// The raw MIDI message to send.
        midi_message: MidiMessage,
    },
    /// Sends a MIDI Continue message to resume playback.
    ///
    /// This instruction is not intended to be called manually.
    /// Prefer calling [`crate::Context::resume`] instead.
    Continue,
    /// Sends a MIDI Start message to begin playback from the start.
    ///
    /// This instruction is not intended to be called manually.
    /// Prefer calling [`crate::Context::start`] instead.
    Start,
    /// Sends a MIDI Stop message to halt playback.
    ///
    /// This instruction is not intended to be called manually.
    /// Prefer calling [`crate::Context::pause`] instead.
    Stop,
}

impl Instruction {
    /// Transposes the note in the instruction by the given number of `semitones`.
    ///
    /// This function is only applicable when the [`Instruction`] variant is
    /// [`Instruction::PlayNote`], [`Instruction::StartNote`], or [`Instruction::StopNote`].
    pub fn transpose(&mut self, semitones: i8) {
        match self {
            Instruction::PlayNote {
                midi_note,
                len: _,
                channel_id: _,
            } => *midi_note = midi_note.transpose(semitones),
            Instruction::StartNote {
                midi_note,
                channel_id: _,
            } => *midi_note = midi_note.transpose(semitones),
            Instruction::StopNote {
                midi_note,
                channel_id: _,
            } => *midi_note = midi_note.transpose(semitones),
            _ => (),
        }
    }
}

/// Provides a reusable MIDI interface and core logic across different platforms.
///
/// This struct is intended for internal use only and should not be accessed directly by users.
/// Instead, users should:
/// - Use your implementation of [`Conductor`] to send MIDI messages.
/// - Use the [`Context`] to access system settings.
///
/// [`Conductor`]: crate::conductor::Conductor
/// [`Context`]: crate::Context
pub struct MidiController<T: MidiOut> {
    /// Clocks played so far: the time base of the note-offs. It is not the sequencer's step, which
    /// a Start resets, so that a Start does not move the end of the notes playing.
    tick: u32,

    // Every note currently being played triggered by play_note. The key is the tick at which to
    // stop the note.
    play_note_set: HashMap<u32, Vec<NotePlay>>,

    // Every note currently being played triggered by start_note.
    start_note_set: HashSet<NotePlay>,

    // Notes to play at the next update call. Their note-off is scheduled, or they join
    // `start_note_set`, once their note-on is sent: until then nothing of them is on the wire.
    notes_to_play: Vec<PendingNote>,

    midi_out: T,
}

/// A note requested for the next clock.
struct PendingNote {
    note_play: NotePlay,
    /// Its length in ticks for [`Instruction::PlayNote`], `None` for [`Instruction::StartNote`],
    /// which plays until its [`Instruction::StopNote`].
    len: Option<u32>,
}

impl<T: MidiOut> MidiController<T> {
    /// This function is not intended to be called directly by the user.
    ///
    /// It exists to facilitate code reuse across different environments and platforms.
    pub fn new(midi_out: T) -> Self {
        Self {
            tick: 0,
            play_note_set: HashMap::new(),
            start_note_set: HashSet::new(),
            notes_to_play: vec![],
            midi_out,
        }
    }

    pub(crate) fn execute(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::PlayNote {
                midi_note,
                len,
                channel_id,
            } => self.play_note(midi_note, len, channel_id),
            Instruction::StartNote {
                midi_note,
                channel_id,
            } => self.start_note(midi_note, channel_id),
            Instruction::StopNote {
                midi_note,
                channel_id,
            } => self.stop_note(midi_note, channel_id),
            Instruction::SendCC {
                channel_id,
                parameter,
                value,
            } => self.send_cc(channel_id, parameter, value),
            Instruction::SendPitchBend { channel_id, value } => {
                self.send_pitch_bend(channel_id, value)
            }
            Instruction::StopAllNotes => self.stop_all_notes(),
            Instruction::Continue => self.send_continue(),
            Instruction::Start => self.start(),
            Instruction::Stop => self.stop(),
            Instruction::MidiMessage { midi_message } => self.send_message(midi_message),
        }
    }

    /// Requests the MIDI controller to play a note at the next clock. Specify the length (`len`)
    /// of the note and the MIDI channel id (`channel_id`) on which to send the note.
    fn play_note(&mut self, midi_note: MidiNote, len: u32, channel_id: u8) {
        if len == 0 || !is_valid_channel(channel_id) {
            return;
        }
        self.notes_to_play.push(PendingNote {
            note_play: NotePlay {
                midi_note,
                channel_id,
            },
            len: Some(len),
        });
    }

    /// Requests the MIDI controller to start playing a note at the next clock. Specify the MIDI
    /// channel id (`channel_id`). The note will not stop until [`MidiController::stop_note`] is
    /// called with the same note, octave and MIDI channel id.
    fn start_note(&mut self, midi_note: MidiNote, channel_id: u8) {
        if !is_valid_channel(channel_id) {
            return;
        }
        self.notes_to_play.push(PendingNote {
            note_play: NotePlay {
                midi_note,
                channel_id,
            },
            len: None,
        });
    }

    /// Requests the MIDI controller to stop playing a note that was started by
    /// [`MidiController::start_note`]. The note will stop only if the note, octave and MIDI
    /// channel are identical to what was used in [`MidiController::start_note`].
    ///
    /// A note started since the last clock has not been sent yet: it is cancelled instead, as its
    /// note-off would otherwise go out before its note-on and leave it playing.
    fn stop_note(&mut self, midi_note: MidiNote, channel_id: u8) {
        if !is_valid_channel(channel_id) {
            return;
        }
        let note_play = NotePlay {
            midi_note,
            channel_id,
        };
        if let Some(i) = self
            .notes_to_play
            .iter()
            .position(|pending| pending.len.is_none() && pending.note_play == note_play)
        {
            self.notes_to_play.remove(i);
            return;
        }
        self.start_note_set.remove(&note_play);
        // Sent at the next clock, with the note-offs due then.
        self.play_note_set
            .entry(self.tick)
            .or_default()
            .push(note_play);
    }

    /// This function directly sends a MIDI message.
    fn send_cc(&mut self, channel_id: u8, parameter: u8, value: u8) {
        if !is_valid_channel(channel_id) {
            return;
        }
        if let Err(e) = self.midi_out.send_cc(channel_id, parameter, value) {
            error!("MIDI: {e}");
        }
    }

    /// This function directly sends a MIDI message.
    fn send_pitch_bend(&mut self, channel_id: u8, value: u16) {
        if !is_valid_channel(channel_id) {
            return;
        }
        if let Err(e) = self.midi_out.send_pitch_bend(channel_id, value) {
            error!("MIDI: {e}");
        }
    }

    /// This function directly sends a MIDI message.
    pub(crate) fn send_clock(&mut self) {
        if let Err(e) = self.midi_out.send_clock() {
            error!("MIDI: {e}");
        }
    }

    /// This function directly sends a MIDI message.
    fn start(&mut self) {
        if let Err(e) = self.midi_out.send_start() {
            error!("MIDI: {e}");
        }
    }

    /// This function directly sends a MIDI message.
    fn send_continue(&mut self) {
        if let Err(e) = self.midi_out.send_continue() {
            error!("MIDI: {e}");
        }
    }

    /// Plays a clock: sends the note-offs due at this clock, then the notes requested since the
    /// last one.
    ///
    /// This is an internal entry point driven by [`Context`](crate::Context);
    /// it is only made `pub` for integration tests via the internal
    /// `test-internals` feature and is not part of the public API.
    #[cfg(feature = "test-internals")]
    pub fn update(&mut self) {
        self.update_internal()
    }

    #[cfg(not(feature = "test-internals"))]
    pub(crate) fn update(&mut self) {
        self.update_internal()
    }

    fn update_internal(&mut self) {
        // First send the off signal to every note that ends this tick.
        if let Some(notes_off) = self.play_note_set.remove(&self.tick) {
            for n in notes_off {
                self.send_note_off(n);
            }
        };

        // Then play all the notes that were triggered this tick, and schedule their end.
        for pending in self.notes_to_play.drain(..) {
            let n = pending.note_play;
            if let Err(e) =
                self.midi_out
                    .send_note_on(n.channel_id, n.midi_note.midi_value(), n.midi_note.vel)
            {
                error!("MIDI: {e}");
            }
            match pending.len {
                Some(len) => self
                    .play_note_set
                    .entry(self.tick.wrapping_add(len))
                    .or_default()
                    .push(n),
                None => {
                    self.start_note_set.insert(n);
                }
            }
        }

        // Finally move on to the next tick.
        self.tick = self.tick.wrapping_add(1);
    }

    fn send_note_off(&mut self, n: NotePlay) {
        if let Err(e) = self
            .midi_out
            .send_note_off(n.channel_id, n.midi_note.midi_value())
        {
            error!("MIDI: {e}");
        }
    }

    /// Stops every note playing, and drops the notes requested since the last clock, which have
    /// not been sent.
    ///
    /// This function directly sends MIDI messages.
    pub(crate) fn stop_all_notes(&mut self) {
        self.notes_to_play.clear();
        for n in core::mem::take(&mut self.start_note_set) {
            self.send_note_off(n);
        }
        for n in core::mem::take(&mut self.play_note_set)
            .into_values()
            .flatten()
        {
            self.send_note_off(n);
        }
    }

    /// This function directly send a MIDI message.
    pub(crate) fn stop(&mut self) {
        if let Err(e) = self.midi_out.send_stop() {
            error!("MIDI: {e}");
        }
    }

    /// Forwards a [`MidiMessage`] straight to the MIDI output, bypassing the
    /// controller's note buffering and step scheduling.
    fn send_message(&mut self, message: MidiMessage) {
        if message
            .channel()
            .is_some_and(|channel| !is_valid_channel(channel))
        {
            return;
        }
        if let Err(e) = self.midi_out.send_message(message) {
            error!("MIDI: {e}");
        }
    }

    /// Cleans up the sequencer before it is terminated.
    /// Ensures all notes are turned off and sends a MIDI stop message.
    ///
    /// Intended for internal use only; not meant to be called directly by the user.
    ///
    /// Used internally to enable platform-independent cleanup.
    pub fn finish(&mut self) {
        self.stop_all_notes();
        self.stop();
    }
}
