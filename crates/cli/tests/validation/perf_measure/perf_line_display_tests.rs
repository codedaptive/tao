use super::perf_line::PerfLine;

#[test]
fn writes_rounded_milliseconds_and_comma_separated_engines_and_exits() {
    for (engines, exits, calls, expected) in [
        (
            vec!["ast-grep".to_owned(), "ruff".to_owned()], vec![1], vec![12],
            "cctao-perf fixture=sample cctao_version=1.2.0 commit=5d9351701d3c runs=5 wall_ms=108 own_ms=23 engines_ms=85 start_up_ms=4.3 start_up_lowest_ms=3.9 start_up_highest_ms=6.3 calls=12 engines=ast-grep,ruff exit=1",
        ),
        (
            vec![], vec![0, 3], vec![12, 13],
            "cctao-perf fixture=sample cctao_version=1.2.0 commit=5d9351701d3c runs=5 wall_ms=108 own_ms=23 engines_ms=85 start_up_ms=4.3 start_up_lowest_ms=3.9 start_up_highest_ms=6.3 calls=12,13 engines=none exit=0,3",
        ),
    ] {
        let line = PerfLine {
            fixture: "sample".to_owned(),
            cctao_version: "1.2.0".to_owned(),
            commit: "5d9351701d3c".to_owned(),
            runs: 5,
            wall_ms: 108.2,
            own_ms: 22.8,
            engines_ms: 85.4,
            start_up_ms: 4.26,
            start_up_lowest_ms: 3.94,
            start_up_highest_ms: 6.27,
            calls,
            engines,
            exits,
        };
        assert_eq!(line.to_string(), expected);
    }
}
