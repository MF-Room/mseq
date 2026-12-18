//! Plays a drum grid loaded from a CSV file, on the General MIDI drum channel of a MIDI port
//! chosen at start.

use mseq::{Conductor, DeteTrack, Instruction, Rate, TICKS_PER_BEAT, Track};

struct MyConductor {
    drums: Vec<DeteTrack>,
}

impl Conductor for MyConductor {
    fn init(&mut self, context: &mut mseq::Context) -> Vec<Instruction> {
        context.set_bpm(120);
        // The sequencer is on pause by default
        context.start();
        vec![]
    }

    fn update(&mut self, context: &mut mseq::Context) -> Vec<Instruction> {
        let step = context.get_step();
        // Quit after 8 bars
        if step == 8 * 4 * TICKS_PER_BEAT {
            context.quit();
            return vec![];
        }

        // Each drum loops at its own length
        self.drums
            .iter_mut()
            .flat_map(|drum| drum.play_step(step))
            .collect()
    }
}

fn main() {
    env_logger::init();

    // The column names of the file, and their notes in a General MIDI kit
    let kit = [("kick", 36), ("snare", 38), ("closed", 42), ("open", 46)];
    let drums =
        mseq_tracks::drum::load_from_file("examples/res/drum_0.csv", &kit, Rate::Sixteenth, 10)
            .unwrap();

    if let Err(e) = mseq::run(
        MyConductor { drums },
        // The midi port will be selected at runtime by the user
        None,
        Vec::new(),
    ) {
        println!("An error occured: {:?}", e);
    }
}
