// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use super::home::Home;
use crate::app::BaselineWorld;

#[test]
fn conditions_commit_lock() {
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    let repo = Home((world.make_folder)().unwrap());
    std::fs::write(repo.0.join(".git/HEAD.lock"), "held").unwrap();
    let error = (world.commit_all)(&repo.0).unwrap_err();
    assert!(error.to_string().contains("git commit"), "{error}");
}

#[test]
fn baseline_io_failures() {
    let home = Home::new();
    let world = BaselineWorld::real(real_ports(), real_report_ports());
    let file = home.0.join("file");
    std::fs::write(&file, "original").unwrap();
    assert!((world.write_file)(&file.join("child"), "").is_err(), "blocked parent");
    assert!((world.write_file)(&home.0, "").is_err(), "directory");
    assert!((world.remove_folder)(&home.0.join("missing")).is_err(), "missing");
    let error = (world.commit_all)(&home.0.join("missing")).unwrap_err();
    assert!(error.to_string().contains("git add"), "stage error");
}
