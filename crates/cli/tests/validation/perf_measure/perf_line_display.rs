use std::fmt;

use super::perf_line::PerfLine;

impl fmt::Display for PerfLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let engines = if self.engines.is_empty() { "none".to_owned() } else { self.engines.join(",") };
        let calls = self.calls.iter().map(usize::to_string).collect::<Vec<_>>().join(",");
        let exits = self.exits.iter().map(i32::to_string).collect::<Vec<_>>().join(",");
        write!(
            f,
            "cctao-perf fixture={} cctao_version={} commit={} runs={} wall_ms={:.0} own_ms={:.0} \
             engines_ms={:.0} start_up_ms={:.1} start_up_lowest_ms={:.1} start_up_highest_ms={:.1} \
             calls={calls} engines={engines} exit={exits}",
            self.fixture, self.cctao_version, self.commit, self.runs, self.wall_ms, self.own_ms,
            self.engines_ms, self.start_up_ms, self.start_up_lowest_ms, self.start_up_highest_ms
        )
    }
}
