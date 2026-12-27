// codechi:test zut
use crate::probe_memo::ProbeMemo;
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[test]
fn probe_once_runs_the_probe_once_per_top_and_full_id() {
    let id = "0123456789abcdef0123456789abcdef01234567";
    let other = "1123456789abcdef0123456789abcdef01234567";
    let id64 = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
    let rows = [
        ("full id", [("/a", id, Ok("/top"), Ok(())); 3], [Ok(()); 3], 1, 1),
        ("64 digit id", [("/a", id64, Ok("/top"), Ok(())); 3], [Ok(()); 3], 1, 1),
        ("probe error is not kept", [
            ("/a", id, Ok("/top"), Err("probe error")),
            ("/a", id, Ok("/top"), Ok(())),
            ("/a", id, Ok("/top"), Err("unexpected probe")),
        ], [Err("probe error"), Ok(()), Ok(())], 1, 2),
        ("short id", [
            ("/a", "0123456789ab", Ok("/top"), Ok(())),
            ("/a", "0123456789ab", Ok("/top"), Err("probe error")),
            ("/a", "0123456789ab", Ok("/top"), Ok(())),
        ], [Ok(()), Err("probe error"), Ok(())], 0, 3),
        ("top error", [
            ("/a", id, Err("top error"), Ok(())),
            ("/a", id, Err("top error"), Err("probe error")),
            ("/a", id, Err("top error"), Ok(())),
        ], [Ok(()), Err("probe error"), Ok(())], 3, 3),
        ("shared top", [
            ("/a", id, Ok("/top"), Ok(())),
            ("/b", id, Ok("/top"), Err("unexpected probe")),
            ("/a", id, Ok("/top"), Err("unexpected probe")),
        ], [Ok(()); 3], 2, 1),
        ("different ids", [
            ("/a", id, Ok("/top"), Ok(())),
            ("/a", other, Ok("/top"), Ok(())),
            ("/a", id, Ok("/top"), Err("unexpected probe")),
        ], [Ok(()); 3], 1, 2),
    ];
    for (label, calls, expected, expected_tops, expected_probes) in rows {
        let memo = ProbeMemo::default();
        let tops = Cell::new(0);
        let probes = Cell::new(0);
        for (index, (dir, id, top, probe)) in calls.into_iter().enumerate() {
            let result = memo.probe_once(Path::new(dir), id, || {
                tops.set(tops.get() + 1);
                top.map(PathBuf::from)
            }, || {
                probes.set(probes.get() + 1);
                probe
            });
            assert_eq!(result, expected[index], "{label}: call {index}");
        }
        assert_eq!(tops.get(), expected_tops, "{label}: top calls");
        assert_eq!(probes.get(), expected_probes, "{label}: probe calls");
    }
}
