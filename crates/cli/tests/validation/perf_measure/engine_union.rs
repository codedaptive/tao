use std::collections::BTreeSet;

pub fn engine_union(log: &str) -> (f64, Vec<String>, usize) {
    let mut programs = BTreeSet::new();
    let mut intervals = Vec::new();
    for line in log.lines().filter(|line| !line.is_empty()) {
        let (program, start, end) = interval(line)
            .unwrap_or_else(|| panic!("cannot measure: engine log line {line:?}"));
        programs.insert(program.to_owned());
        intervals.push((start, end));
    }
    intervals.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut covered_until = f64::NEG_INFINITY;
    let mut seconds = 0.0;
    for &(start, end) in &intervals {
        if end > covered_until {
            seconds += end - start.max(covered_until);
            covered_until = end;
        }
    }
    (seconds * 1000.0, programs.into_iter().collect(), intervals.len())
}

fn interval(line: &str) -> Option<(&str, f64, f64)> {
    let mut fields = line.split('\t');
    let program = fields.next()?.trim();
    let start = fields.next()?.parse::<f64>().ok()?;
    let end = fields.next()?.parse::<f64>().ok()?;
    (!program.is_empty() && fields.next().is_none() && start.is_finite() && end.is_finite() && start <= end)
        .then_some((program, start, end))
}
