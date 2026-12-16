//! Rates: their length in ticks, and their names in a file.

use mseq_tracks::Rate;

#[test]
fn rate_ticks() {
    assert_eq!(Rate::Quarter.ticks(), 24);
    assert_eq!(Rate::Eighth.ticks(), 12);
    assert_eq!(Rate::EighthTriplet.ticks(), 8);
    assert_eq!(Rate::Sixteenth.ticks(), 6);
    assert_eq!(Rate::SixteenthTriplet.ticks(), 4);
    assert_eq!(Rate::default(), Rate::Sixteenth);
}

#[cfg(feature = "std")]
#[test]
fn rate_names() {
    #[derive(serde::Deserialize)]
    struct Row {
        rate: Rate,
    }

    let file = "rate\n1/4\n1/8\n1/8T\n1/16\n1/16T\n";
    let rates: Vec<Rate> = csv::Reader::from_reader(file.as_bytes())
        .deserialize::<Row>()
        .map(|row| row.unwrap().rate)
        .collect();
    assert_eq!(
        rates,
        [
            Rate::Quarter,
            Rate::Eighth,
            Rate::EighthTriplet,
            Rate::Sixteenth,
            Rate::SixteenthTriplet,
        ]
    );
}
