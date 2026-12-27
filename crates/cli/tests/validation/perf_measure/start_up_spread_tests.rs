use super::start_up_spread::start_up_spread;

#[test]
fn start_up_spread_gives_the_lowest_and_highest_sample() {
    for (samples, expected) in [
        (&[4.2, 3.9, 5.1, 4.0, 4.4, 3.9, 6.3, 4.1, 4.0, 4.8, 4.5][..], (3.9, 6.3)),
        (&[2.5, 7.0, 7.0, 1.5][..], (1.5, 7.0)),
        (&[3.0; 11][..], (3.0, 3.0)),
    ] {
        assert_eq!(start_up_spread(samples), expected, "{samples:?}");
    }
}
