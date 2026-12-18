//! Drum tracks: their hits, built from velocities or loaded from a grid.

use mseq_core::{DeteTrack, Track};
use mseq_tracks::{Rate, drum};

/// The `(velocity, length)` of the hit of `track` at each of `steps` steps of `rate`, `None`
/// for a rest.
fn hits(track: &DeteTrack, rate: Rate, steps: u32) -> Vec<Option<(u8, u32)>> {
    (0..steps)
        .map(|s| {
            let notes = track.get_notes_start_at_step(rate.ticks() * s);
            match notes.as_slice() {
                [] => None,
                [(note, len)] => Some((note.vel, *len)),
                other => panic!("Unexpected notes at step {s}: {other:?}"),
            }
        })
        .collect()
}

#[test]
fn drum_track_hits_and_rests() {
    let track = drum::new(&[100, 0, 60, 200], 42, Rate::Sixteenth, 10, "closed");
    assert_eq!(track.get_name(), "closed");

    // Each hit lasts half a step (3 ticks); 200 plays at 127; the track loops after 4 steps.
    let expected = [Some((100, 3)), None, Some((60, 3)), Some((127, 3))];
    assert_eq!(
        hits(&track, Rate::Sixteenth, 8),
        [expected, expected].concat()
    );

    let notes = track.get_notes_start_at_step(0);
    assert_eq!(notes[0].0.midi_value(), 42);
    // Nothing starts between the steps
    assert!((1..6).all(|t| track.get_notes_start_at_step(t).is_empty()));
}

#[test]
fn drum_track_triplets() {
    let track = drum::new(&[90, 0, 70], 36, Rate::EighthTriplet, 10, "kick");

    // 8 ticks per step: hits at 0 and 16, each 4 ticks long, and the loop at 24.
    assert_eq!(
        hits(&track, Rate::EighthTriplet, 4),
        [Some((90, 4)), None, Some((70, 4)), Some((90, 4))]
    );
}

#[test]
fn drum_note_above_127_plays_127() {
    let track = drum::new(&[100], 200, Rate::Sixteenth, 10, "high");
    assert_eq!(track.get_notes_start_at_step(0)[0].0.midi_value(), 127);
}

#[test]
fn drum_track_empty() {
    let track = drum::new(&[], 36, Rate::Sixteenth, 10, "nothing");
    assert!(track.get_notes_start_at_step(0).is_empty());
}

#[cfg(feature = "std")]
#[test]
fn drum_grid_loops() {
    let kit = [("kick", 36), ("closed", 42), ("open", 46)];
    let tracks = drum::load_from_file("tests/res/drum.csv", &kit, Rate::Sixteenth, 10).unwrap();
    let names: Vec<String> = tracks.iter().map(|t| t.get_name()).collect();
    assert_eq!(names, ["kick", "closed", "open"]);

    // Each drum loops at its own length: 4, 3 and 8 steps.
    let velocities = |track: &DeteTrack| -> Vec<u8> {
        hits(track, Rate::Sixteenth, 16)
            .into_iter()
            .map(|hit| hit.map_or(0, |(vel, _)| vel))
            .collect()
    };
    assert_eq!(velocities(&tracks[0]), [100, 0, 0, 0].repeat(4));
    assert_eq!(
        velocities(&tracks[1]),
        [[80, 0, 45].repeat(5), vec![80]].concat()
    );
    assert_eq!(
        velocities(&tracks[2]),
        [0, 0, 110, 0, 0, 0, 90, 0].repeat(2)
    );
}
