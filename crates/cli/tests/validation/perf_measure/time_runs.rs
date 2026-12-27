use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::time::Instant;

use super::absent_engines::absent_engines;
use super::control_start_up::control_start_up;
use super::engine_union::engine_union;
use super::measured_binary::MeasuredBinary;
use super::median::median;
use super::own_ms::own_ms;
use super::perf_fixture::PerfFixture;
use super::perf_line::PerfLine;
use super::unlogged_engines::unlogged_engines;
use crate::cctao_env::cctao_env;
use crate::run_clean::run_clean;

pub fn time_runs(
    binary: &MeasuredBinary,
    fixture: &PerfFixture,
    wrapped: &[String],
    path: &str,
    log: &Path,
    home: &Path,
) -> PerfLine {
    const RUNS: usize = 5;
    fs::create_dir(home).expect("cannot measure: create fixture home");
    let expected: Vec<&str> = fixture.engines.iter().map(String::as_str).collect();
    let absent = absent_engines(&expected, wrapped);
    assert!(absent.is_empty(), "cannot measure {}: not on PATH: {}", fixture.name, absent.join(", "));
    let env = cctao_env(Some(path), home);
    let (start_up, (start_up_lowest, start_up_highest)) =
        control_start_up(&home.with_file_name(format!("control-{}", fixture.name)), &env);
    let args: Vec<_> = fixture.args.iter().map(String::as_str).collect();
    let mut wall = Vec::new();
    let mut own = Vec::new();
    let mut engines = Vec::new();
    let mut calls = BTreeSet::new();
    let mut names = BTreeSet::new();
    let mut exits = BTreeSet::new();
    for run in 0..=RUNS {
        if let Err(e) = fs::remove_file(log) {
            assert_eq!(e.kind(), ErrorKind::NotFound, "cannot measure: clear engine log: {e}");
        }
        let start = Instant::now();
        let out = run_clean(&binary.path, &args, &fixture.top, env.clone());
        let elapsed = start.elapsed().as_secs_f64() * 1000.0;
        assert!(
            !matches!(out.code, Some(2) | Some(5)),
            "cannot measure {}: cctao check exited {:?}: 2, the check did not run; 5, an engine failed, such as \
             clippy offline with a dependency not in CARGO_HOME\n{}\n{}",
            fixture.name, out.code, String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)
        );
        let intervals = match fs::read_to_string(log) {
            Ok(text) => text,
            Err(e) if e.kind() == ErrorKind::NotFound => String::new(),
            Err(e) => panic!("cannot measure: read engine log: {e}"),
        };
        let (union, programs, count) = engine_union(&intervals);
        let missing = unlogged_engines(&expected, &programs);
        assert!(
            missing.is_empty(),
            "cannot measure {}: its wrapper logged nothing in run {run}: {}",
            fixture.name,
            missing.join(", ")
        );
        if run == 0 {
            continue;
        }
        wall.push(elapsed);
        own.push(own_ms(elapsed, union, count, start_up)
            .unwrap_or_else(|e| panic!("{e} ({} run {run})", fixture.name)));
        calls.insert(count);
        engines.push(union);
        names.extend(programs);
        exits.insert(out.code.expect("cannot measure: missing exit code"));
    }
    PerfLine {
        fixture: fixture.name.to_owned(),
        cctao_version: binary.version.clone(),
        commit: binary.commit.clone(),
        runs: RUNS,
        wall_ms: median(&wall),
        own_ms: median(&own),
        engines_ms: median(&engines),
        start_up_ms: start_up,
        start_up_lowest_ms: start_up_lowest,
        start_up_highest_ms: start_up_highest,
        calls: calls.into_iter().collect(),
        engines: names.into_iter().collect(),
        exits: exits.into_iter().collect(),
    }
}
