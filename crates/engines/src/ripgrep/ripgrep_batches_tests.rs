// codechi:test zut
use super::ripgrep_batches;
use std::path::PathBuf;

#[test]
fn groups_whole_paths_in_order_by_byte_length() {
    let files = ["é", "a", "long", "b", "c"].map(PathBuf::from);
    for (input, budget, expected) in [
        (&files[..0], 3, vec![]),
        (&files[..], 3, vec![vec!["é", "a"], vec!["long"], vec!["b", "c"]]),
        (&files[..], 2, vec![vec!["é"], vec!["a"], vec!["long"], vec!["b", "c"]]),
        (&files[..2], 0, vec![vec!["é"], vec!["a"]]),
    ] {
        let batches: Vec<Vec<_>> = ripgrep_batches(input, budget).into_iter()
            .map(|batch| batch.iter().map(|p| p.to_str().unwrap()).collect()).collect();
        assert_eq!(batches, expected, "{input:?}, budget={budget}");
    }
}
