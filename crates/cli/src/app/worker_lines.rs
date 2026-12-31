use engines::WorkerBound::{self, Limit, Unbounded};
use rules::Engine;
use std::collections::BTreeMap;
use std::io::Write;

pub(super) fn worker_lines(runs: &[(Engine, WorkerBound)], err: &mut dyn Write) {
    let mut bounds = BTreeMap::new();
    for (engine, bound) in runs {
        let current = bounds.entry(engine.name()).or_insert(bound);
        match (*current, bound) {
            (Limit(a), Limit(b)) if b > a => *current = bound,
            (Limit(_), Unbounded(_)) => *current = bound,
            _ => {}
        }
    }
    for (name, bound) in bounds {
        let _ = match bound {
            Limit(count) => writeln!(err, "cctao: workers: {name} limit={count}"),
            Unbounded(reason) => writeln!(err, "cctao: workers: {name} unbounded ({reason})"),
        };
    }
}
