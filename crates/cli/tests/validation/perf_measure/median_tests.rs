use super::median::median;

#[test]
fn middle_of_sorted_runs() {
    for (values, expected) in [
        (&[8.0, 1.0, 20.0, 3.0, 5.0][..], 5.0),
        (&[12.0, 6.0, 3.0, 1.0][..], 4.5),
        (&[7.0][..], 7.0),
    ] {
        assert_eq!(median(values), expected, "{values:?}");
    }
}
