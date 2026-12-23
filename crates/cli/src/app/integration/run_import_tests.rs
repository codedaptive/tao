// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::super::{import_world::ImportWorld, run_import::run_import, BaselineWorld};
use super::home::Home;
use super::import_restore_tests::{Fixture, SETTINGS};
use crate::args::{ImportArgs, ImportMode};
use engines::ruff::SettingsVerdict;
use ports_fakes::FakeClock;
use std::fs;
use std::path::Path;

#[test]
fn restore_reports_output_failure() {
    let repo = Home((BaselineWorld::real(real_ports(), real_report_ports()).make_folder)().unwrap());
    let home = Home::new();
    let clock = FakeClock::new(0);
    let world = ImportWorld::real(real_ports(), Some(home.0.clone()), &clock);
    let mut out = super::super::failing_out::FailingOut::after(5);
    let mut err = Vec::new();
    let code = run_import(&ImportArgs { mode: ImportMode::Restore, rules: None }, &repo.0, &world, &mut out, &mut err);
    assert_eq!(code, 2);
    assert_eq!(err, b"cctao: cannot write the report: disk full\n");
    assert_eq!(out.written.len(), 5);
}

#[test]
fn import_preconditions_and_empty_restore() {
    for (case, mode, code, token) in [
        ("outside", ImportMode::Restore, 2, "--rules"),
        ("no rules", ImportMode::Import, 2, "tao.toml"),
        ("no home", ImportMode::Restore, 2, "next:"),
        ("empty", ImportMode::Restore, 0, "imports.jsonl"),
        ("blocked", ImportMode::Restore, 1, "imports.jsonl"),
    ] {
        let repo = if case == "outside" { Home::new() } else { Home((BaselineWorld::real(real_ports(), real_report_ports()).make_folder)().unwrap()) };
        let home = Home::new();
        if case == "blocked" { fs::create_dir_all(home.0.join(".local/state/cctao/imports.jsonl")).unwrap(); }
        let clock = FakeClock::new(0);
        let mut world = ImportWorld::real(real_ports(), Some(home.0.clone()), &clock);
        world.home = (case != "no home").then(|| home.0.clone());
        let args = ImportArgs { mode, rules: None };
        let (mut out, mut err) = (Vec::new(), Vec::new());
        assert_eq!(run_import(&args, &repo.0, &world, &mut out, &mut err), code, "{case}");
        let text = String::from_utf8(if code == 0 { out } else { err }).unwrap();
        assert!(text.contains(token), "{case}: {text}");
    }
}

#[test]
fn import_world_real_records_the_clock_time() {
    let f = Fixture::new();
    f.write("ruff.toml", SETTINGS);
    let clock = FakeClock::new(1_800_000_123);
    let toplevel = |_: &Path| Ok(f.project.clone());
    let mut world = ImportWorld::real(real_ports(), Some(f.home.clone()), &clock);
    world.toplevel = &toplevel;
    world.settings_verdict = &|_| SettingsVerdict::Accepted;
    let args = ImportArgs { mode: ImportMode::Import, rules: None };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run_import(&args, &f.project, &world, &mut out, &mut err);
    assert_eq!(code, 0, "{}", String::from_utf8_lossy(&err));
    let record = fs::read_to_string(f.record()).unwrap();
    assert_eq!(record.lines().count(), 1);
    let value: serde_json::Value = serde_json::from_str(&record).unwrap();
    assert_eq!(value["time"], "2027-01-15T08:02:03Z");
}
