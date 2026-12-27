// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::home::Home;
use crate::{app::{append_telemetry::append_telemetry, CheckWorld}, home_files::TelemetryRun};
use report::Report;
use std::path::Path;
use std::cell::Cell;

#[test]
fn conditions_failed_ancestor() {
    let home = Home::new();
    let run = TelemetryRun { folder: &home.0, base: None, paths: &[], kind: None, exit: 0 };
    let asked = Cell::new(false);
    let world = CheckWorld {
        toplevel: &|folder| Ok(folder.into()),
        rev_parse: &|_, rev| match rev {
            "HEAD" => Ok(Some(super::read_history_tests::id("a"))),
            "HEAD~1" => {
                asked.set(true);
                Err(ports::RepoError::Failed { message: "broken parent".into(), exit_status: None })
            }
            _ => panic!("{rev}"),
        },
        now: &|| 0,
        ..CheckWorld::real(real_ports(), None, real_report_ports())
    };
    append_telemetry(&run, &Report::default(), Some(&home.0), &world, &Default::default());
    assert!(asked.get() && !home.0.join(".local").exists());
}

#[test]
fn unavailable_destination_or_repository() {
    let home = Home::new();
    let folder = home.0.join("missing");
    let run = TelemetryRun { folder: &folder, base: None, paths: &[], kind: None, exit: 0 };
    for (label, destination) in [("unset", None), ("empty", Some(Path::new("")))] {
        append_telemetry(
            &run,
            &Report::default(),
            destination,
            &CheckWorld::real(real_ports(), None, real_report_ports()),
            &Default::default(),
        );
        assert!(!home.0.join(".local").exists(), "{label}");
    }
}

#[test]
fn missing_repository_top_suppresses_logging() {
    let home = Home::new();
    let run = TelemetryRun { folder: &home.0, base: None, paths: &[], kind: None, exit: 0 };
    let asked = Cell::new(false);
    let world = CheckWorld {
        toplevel: &|_| Err(ports::RepoError::Failed { message: "no top".into(), exit_status: None }),
        rev_parse: &|_, rev| {
            asked.set(true);
            match rev {
                "HEAD" => Ok(Some(super::read_history_tests::id("a"))),
                "HEAD~1" => Ok(None),
                _ => panic!("{rev}"),
            }
        },
        now: &|| 0,
        ..CheckWorld::real(real_ports(), None, real_report_ports())
    };
    append_telemetry(&run, &Report::default(), Some(&home.0), &world, &Default::default());
    assert!(!asked.get());
    assert!(!home.0.join(".local").exists());
}
