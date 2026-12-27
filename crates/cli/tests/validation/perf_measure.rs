#[cfg(target_os = "macos")]
mod absent_engines;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod absent_engines_tests;
#[cfg(target_os = "macos")]
mod control_start_up;
#[cfg(target_os = "macos")]
mod engine_programs;
#[cfg(target_os = "macos")]
mod engine_programs_of;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod engine_programs_tests;
#[cfg(target_os = "macos")]
mod engine_union;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod engine_union_tests;
#[cfg(target_os = "macos")]
mod engine_wrappers;
#[cfg(target_os = "macos")]
mod fixture_rules;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod fixture_rules_tests;
#[cfg(target_os = "macos")]
mod generated_files;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod generated_files_tests;
#[cfg(target_os = "macos")]
mod generated_fixture;
#[cfg(target_os = "macos")]
mod measured_binary;
#[cfg(target_os = "macos")]
mod measured_binary_from_env;
#[cfg(target_os = "macos")]
mod median;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod median_tests;
#[cfg(target_os = "macos")]
mod own_ms;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod own_ms_tests;
#[cfg(target_os = "macos")]
mod perf_fixture;
#[cfg(target_os = "macos")]
mod perf_line;
#[cfg(target_os = "macos")]
mod perf_line_display;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod perf_line_display_tests;
#[cfg(target_os = "macos")]
mod rule_file_programs;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod rule_file_programs_tests;
#[cfg(target_os = "macos")]
mod start_up_ms;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod start_up_ms_tests;
#[cfg(target_os = "macos")]
mod start_up_spread;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod start_up_spread_tests;
#[cfg(target_os = "macos")]
mod tao_clone;
#[cfg(target_os = "macos")]
mod throwaway;
#[cfg(target_os = "macos")]
mod throwaway_drop;
#[cfg(target_os = "macos")]
mod throwaway_new;
#[cfg(target_os = "macos")]
mod throwaway_path;
#[cfg(target_os = "macos")]
mod time_runs;
#[cfg(target_os = "macos")]
mod unlogged_engines;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod unlogged_engines_tests;
#[cfg(target_os = "macos")]
mod version_line;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod version_line_tests;
#[cfg(target_os = "macos")]
mod wrapper_script;
#[cfg(target_os = "macos")]
#[cfg(test)]
mod wrapper_script_tests;

#[test]
#[ignore]
fn perf_measure_records_cctao_check_times_and_fails_only_when_it_cannot_measure() {
    use std::io::Write;

    #[cfg(not(target_os = "macos"))]
    {
        writeln!(std::io::stdout(), "cctao-perf skipped: the performance measure runs on macOS only (SPEC-cli, Validation, performance; rule 18)")
            .expect("cannot measure: write skip reason");
    }
    #[cfg(target_os = "macos")]
    {
        use std::env::{join_paths, split_paths};
        use crate::cctao_path_for::cctao_path_for;
        use engine_wrappers::engine_wrappers;
        use generated_fixture::generated_fixture;
        use measured_binary::MeasuredBinary;
        use tao_clone::tao_clone;
        use throwaway::Throwaway;
        use time_runs::time_runs;

        let holder = Throwaway::new();
        let wrappers = holder.path().join("wrappers");
        let log = holder.path().join("engines.log");
        let wrapped = engine_wrappers(&wrappers, &log);
        let programs: Vec<_> = wrapped.iter().map(String::as_str).chain(["git"]).collect();
        let path = join_paths(std::iter::once(wrappers).chain(split_paths(&cctao_path_for(&programs))))
            .expect("cannot measure: join wrapper PATH")
            .into_string().expect("cannot measure: non-UTF-8 PATH");
        let binary = MeasuredBinary::from_env(&path,&holder.path().join("home-version"));
        let (_generated_repo, generated) = generated_fixture(holder.path());
        let tao = tao_clone(holder.path());
        for fixture in [tao, generated] {
            let home = holder.path().join(format!("home-{}", fixture.name));
            let line = time_runs(&binary, &fixture, &wrapped, &path, &log, &home);
            writeln!(std::io::stdout(), "{line}").expect("cannot measure: write performance result");
        }
    }
}
