// codechi:test zut
use super::worker_lines::worker_lines;
use engines::WorkerBound::{Limit, Unbounded};
use rules::Engine::{AstGrep, Clippy, Mypy};

#[test]
fn worker_lines_reports_the_largest_limit_unless_any_run_is_unbounded() {
    for (label, runs, expected) in [
        ("no launches", vec![], vec![]),
        (
            "interleaved launches",
            vec![
                (Mypy, Limit(1)),
                (Clippy, Limit(2)),
                (Mypy, Unbounded("MYPY_NUM_WORKERS=12".into())),
                (Clippy, Limit(5)),
                (AstGrep, Unbounded("approximate --threads 5".into())),
                (Mypy, Limit(4)),
                (Clippy, Limit(3)),
            ],
            vec![
                "cctao: workers: ast-grep unbounded (approximate --threads 5)\n",
                "cctao: workers: clippy limit=5\n",
                "cctao: workers: mypy unbounded (MYPY_NUM_WORKERS=12)\n",
            ],
        ),
    ] {
        let mut err = Vec::new();
        worker_lines(&runs, &mut err);
        let text = String::from_utf8(err).unwrap();
        let mut lines: Vec<_> = text.split_inclusive('\n').collect();
        lines.sort_unstable();
        assert_eq!(lines, expected, "{label}");
    }
}
