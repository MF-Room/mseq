//! Plays an acid track, then an arpeggio, both loaded from CSV files, on a MIDI port chosen at
//! start.

use mseq::{Conductor, DeteTrack, Instruction, Track};

struct MyConductor {
    acid: DeteTrack,
    arp: DeteTrack,
}

impl Conductor for MyConductor {
    fn init(&mut self, context: &mut mseq::Context) -> Vec<Instruction> {
        context.set_bpm(130);
        // The sequencer is on pause by default
        context.start();
        vec![]
    }

    fn update(&mut self, context: &mut mseq::Context) -> Vec<Instruction> {
        let step = context.get_step();
        // Quit after 960 steps
        if step == 959 {
            context.quit();
            return vec![];
        }

        // First play acid on channel 0 and then arp on channel 1
        if step < 430 {
            self.acid.play_step(step)
        } else {
            self.arp.play_step(step)
        }
    }
}

fn main() {
    env_logger::init();

    let acid =
        mseq_tracks::acid::load_from_file("examples/res/acid_0.csv", mseq::Note::A, 1, "my_acid")
            .unwrap();
    let arp = mseq_tracks::arp::load_from_file(
        "examples/res/arp_0.csv",
        mseq_tracks::arp::ArpDiv::T8,
        mseq::Note::A,
        1,
        "my_arp",
    )
    .unwrap();

    if let Err(e) = mseq::run(
        MyConductor { acid, arp },
        // The midi port will be selected at runtime by the user
        None,
        Vec::new(),
    ) {
        println!("An error occured: {:?}", e);
    }
}
