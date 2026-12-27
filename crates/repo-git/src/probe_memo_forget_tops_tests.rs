// codechi:test zut
use crate::probe_memo::ProbeMemo;
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[test]
fn forget_tops_makes_the_next_call_find_the_top_again() {
    for (label, next_top, expected_probes) in [
        ("nested top", "/outer/sub", 2),
        ("same top", "/outer", 1),
    ] {
        let memo = ProbeMemo::default();
        let tops = Cell::new(0);
        let probes = Cell::new(0);
        for (index, top) in ["/outer", next_top].into_iter().enumerate() {
            if index == 1 {
                memo.forget_tops();
            }
            let result = memo.probe_once(
                Path::new("/outer/sub"),
                "0123456789abcdef0123456789abcdef01234567",
                || {
                    tops.set(tops.get() + 1);
                    Ok::<_, &'static str>(PathBuf::from(top))
                },
                || {
                    probes.set(probes.get() + 1);
                    Ok(())
                },
            );
            assert_eq!(result, Ok(()), "{label}: call {index}");
        }
        assert_eq!(tops.get(), 2, "{label}: top calls");
        assert_eq!(probes.get(), expected_probes, "{label}: probe calls");
    }
}
