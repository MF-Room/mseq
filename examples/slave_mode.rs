//! Follows an external MIDI clock, in slave mode, and prints its transport and BPM.

use mseq::{Conductor, Instruction, MidiInParam, MidiNote, TICKS_PER_BEAT};

struct MyConductor {}

impl Conductor for MyConductor {
    fn init(&mut self, context: &mut mseq::Context) -> Vec<Instruction> {
        // The sequencer is on pause by default
        context.start();
        vec![]
    }

    fn update(&mut self, context: &mut mseq::Context) -> Vec<Instruction> {
        let step = context.get_step();
        if context.get_step() == 959 {
            context.quit();
            return vec![];
        }

        let mut ins = vec![];
        if step.is_multiple_of(TICKS_PER_BEAT) {
            // The BPM is unknown until the first beat of external clock has been measured
            match context.get_bpm() {
                Some(bpm) => println!("BPM: {bpm}"),
                None => println!("BPM: unknown"),
            }

            // Simple 4 on the floor
            let note = MidiNote {
                note: mseq::Note::C,
                octave: 4,
                vel: 127,
            };

            ins.push(Instruction::PlayNote {
                midi_note: note,
                len: TICKS_PER_BEAT / 4,
                channel_id: 1,
            });
        }
        ins
    }

    fn context_changed(&mut self, context: &mseq::Context) {
        // Called between clock pulses, e.g. on Start/Stop or when the external clock stops
        let transport = if context.is_paused() {
            "paused"
        } else {
            "playing"
        };
        match context.get_bpm() {
            Some(bpm) => println!("Transport: {transport}, BPM: {bpm}"),
            None => println!("Transport: {transport}, BPM: unknown"),
        }
    }
}

fn main() {
    env_logger::init();

    let midi_in_param = MidiInParam {
        ignore: mseq::Ignore::None,
        port: None,
        slave: true,
    };
    if let Err(e) = mseq::run(
        MyConductor {},
        // The midi port will be selected at runtime by the user
        None,
        vec![midi_in_param],
    ) {
        println!("An error occured: {:?}", e);
    }
}
