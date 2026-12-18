//! Arpeggio tracks: their notes, at each rate.

use mseq_core::{MidiNote, Note, Track};
use mseq_tracks::{Rate, arp};

#[test]
fn arp_track_basic_pattern() {
    // Create a simple arpeggio pattern: C3, E3, G3, C4
    let pattern = vec![
        MidiNote::new(Note::C, 3, 100),
        MidiNote::new(Note::E, 3, 100),
        MidiNote::new(Note::G, 3, 100),
        MidiNote::new(Note::C, 4, 100),
    ];

    let track = arp::new(pattern, Rate::Eighth, Note::C, 1, "test_arp");

    // Verify the track has the correct properties
    assert_eq!(track.get_name(), "test_arp");

    // Check that notes are scheduled at the correct steps at the eighth rate (12 ticks per step)
    let notes_at_step_0 = track.get_notes_start_at_step(0);
    assert_eq!(notes_at_step_0.len(), 1);
    assert_eq!(notes_at_step_0[0].0.note, Note::C);
    assert_eq!(notes_at_step_0[0].0.octave, 3);
    assert_eq!(notes_at_step_0[0].1, 6); // Eighth rate: 12 ticks per step, held for 6

    let notes_at_step_12 = track.get_notes_start_at_step(12);
    assert_eq!(notes_at_step_12.len(), 1);
    assert_eq!(notes_at_step_12[0].0.note, Note::E);
    assert_eq!(notes_at_step_12[0].0.octave, 3);
    assert_eq!(notes_at_step_12[0].1, 6);

    let notes_at_step_24 = track.get_notes_start_at_step(24);
    assert_eq!(notes_at_step_24.len(), 1);
    assert_eq!(notes_at_step_24[0].0.note, Note::G);
    assert_eq!(notes_at_step_24[0].0.octave, 3);
    assert_eq!(notes_at_step_24[0].1, 6);

    let notes_at_step_36 = track.get_notes_start_at_step(36);
    assert_eq!(notes_at_step_36.len(), 1);
    assert_eq!(notes_at_step_36[0].0.note, Note::C);
    assert_eq!(notes_at_step_36[0].0.octave, 4);
    assert_eq!(notes_at_step_36[0].1, 6);
}

#[test]
fn arp_track_different_rates() {
    // Test different rates with the same pattern
    let pattern = vec![
        MidiNote::new(Note::A, 3, 100),
        MidiNote::new(Note::A, 4, 100),
    ];

    // Quarter notes - 24 ticks per step
    let track_quarter = arp::new(
        pattern.clone(),
        Rate::Quarter,
        Note::A,
        1,
        "test_arp_quarter",
    );
    assert_eq!(track_quarter.get_name(), "test_arp_quarter");

    let notes_quarter = track_quarter.get_notes_start_at_step(0);
    assert_eq!(notes_quarter.len(), 1);
    assert_eq!(notes_quarter[0].1, 12); // Quarter rate: 24 ticks per step, held for 12

    // Eighth notes - 12 ticks per step
    let track_eighth = arp::new(pattern.clone(), Rate::Eighth, Note::A, 1, "test_arp_eighth");
    assert_eq!(track_eighth.get_name(), "test_arp_eighth");

    let notes_eighth = track_eighth.get_notes_start_at_step(0);
    assert_eq!(notes_eighth.len(), 1);
    assert_eq!(notes_eighth[0].1, 6); // Eighth rate: 12 ticks per step, held for 6

    // Sixteenth notes - 6 ticks per step
    let track_sixteenth = arp::new(pattern, Rate::Sixteenth, Note::A, 1, "test_arp_sixteenth");
    assert_eq!(track_sixteenth.get_name(), "test_arp_sixteenth");

    let notes_sixteenth = track_sixteenth.get_notes_start_at_step(0);
    assert_eq!(notes_sixteenth.len(), 1);
    assert_eq!(notes_sixteenth[0].1, 3); // Sixteenth rate: 6 ticks per step, held for 3
}

#[test]
fn arp_track_single_note() {
    // Test with single note pattern
    let pattern = vec![MidiNote::new(Note::F, 4, 80)];

    let track = arp::new(pattern, Rate::Sixteenth, Note::C, 1, "test_arp_single");

    // Verify the track has the correct properties
    assert_eq!(track.get_name(), "test_arp_single");

    // Check that the single note is scheduled correctly at the sixteenth rate
    let notes_at_step_0 = track.get_notes_start_at_step(0);
    assert_eq!(notes_at_step_0.len(), 1);
    assert_eq!(notes_at_step_0[0].0.note, Note::F);
    assert_eq!(notes_at_step_0[0].0.octave, 4);
    assert_eq!(notes_at_step_0[0].1, 3); // Sixteenth rate: 6 ticks per step, held for 3

    // For a single note at the sixteenth rate:
    // - 6 ticks per step, so track length = 1 * 6 = 6 ticks
    // - The note starts at step 0 with duration 3, so it plays from 0-3
    // - Due to wrapping, the same note appears again at step 6 (which is equivalent to step 0 in the next cycle)
    let notes_at_step_6 = track.get_notes_start_at_step(6);
    assert_eq!(notes_at_step_6.len(), 1);
    assert_eq!(notes_at_step_6[0].0.note, Note::F);
    assert_eq!(notes_at_step_6[0].0.octave, 4);
    assert_eq!(notes_at_step_6[0].1, 3);
}

#[test]
fn arp_track_triplets() {
    // Three eighth-note triplets fill a quarter note: 8 ticks per step
    let pattern = vec![
        MidiNote::new(Note::C, 3, 100),
        MidiNote::new(Note::E, 3, 100),
        MidiNote::new(Note::G, 3, 100),
    ];
    let track = arp::new(pattern, Rate::EighthTriplet, Note::C, 1, "triplets");

    for (step, note) in [(0, Note::C), (8, Note::E), (16, Note::G), (24, Note::C)] {
        let notes = track.get_notes_start_at_step(step);
        assert_eq!(notes.len(), 1, "step {step}");
        assert_eq!(notes[0].0.note, note);
        assert_eq!(notes[0].1, 4); // Held for half of the 8 ticks
    }
    assert!(track.get_notes_start_at_step(4).is_empty());
}
