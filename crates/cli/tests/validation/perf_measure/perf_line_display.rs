use std::fmt;

use super::perf_line::PerfLine;

impl fmt::Display for PerfLine {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let engines = if self.engines.is_empty() { "none".to_owned() } else { self.engines.join(",") };
        let exits = self.exits.iter().map(i32::to_string).collect::<Vec<_>>().join(",");
        write!(
            f,
            "cctao-perf fixture={} cctao_version={} commit={} runs={} wall_ms={:.0} own_ms={:.0} \
             engines_ms={:.0} engines={engines} exit={exits}",
            self.fixture, self.cctao_version, self.commit, self.runs, self.wall_ms, self.own_ms, self.engines_ms
        )
    }
}
