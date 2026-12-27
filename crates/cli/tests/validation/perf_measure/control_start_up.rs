use std::fs;
use std::io::ErrorKind;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::time::Instant;

use super::engine_union::engine_union;
use super::median::median;
use super::start_up_ms::start_up_ms;
use super::start_up_spread::start_up_spread;
use super::wrapper_script::wrapper_script;
use crate::cctao_path_folder::cctao_path_folder;

pub fn control_start_up(dir: &Path, env: &[(String, String)]) -> (f64, (f64, f64)) {
    fs::create_dir(dir).expect("cannot measure: create control wrapper folder");
    let perl = cctao_path_folder("perl").expect("cannot measure: no perl for the control wrapper");
    let log = dir.join("control.log").display().to_string();
    for path in [&perl, &log, &dir.display().to_string()] {
        assert!(!path.contains('\''), "cannot measure: quote in path {path}");
    }
    let wrapper = dir.join("true");
    fs::write(&wrapper, wrapper_script(&perl, "/usr/bin/true", &log, "true"))
        .expect("cannot measure: write control wrapper");
    fs::set_permissions(&wrapper, fs::Permissions::from_mode(0o755))
        .expect("cannot measure: chmod control wrapper");
    let mut samples = [0.0; 11];
    for sample in &mut samples {
        if let Err(e) = fs::remove_file(&log) {
            assert_eq!(e.kind(), ErrorKind::NotFound, "cannot measure: clear control log: {e}");
        }
        let start = Instant::now();
        let out = crate::run_clean::run_clean(&wrapper, &[], dir, env.to_vec());
        let wall = start.elapsed().as_secs_f64() * 1000.0;
        assert_eq!(
            out.code,
            Some(0),
            "cannot measure: control wrapper exited {:?}: {}",
            out.code,
            String::from_utf8_lossy(&out.stderr)
        );
        let intervals = fs::read_to_string(&log).expect("cannot measure: read control log");
        let (interval, _, count) = engine_union(&intervals);
        assert_eq!(count, 1, "cannot measure: expected one control wrapper call");
        *sample = start_up_ms(wall, interval).unwrap_or_else(|e| panic!("{e}"));
    }
    (median(&samples), start_up_spread(&samples))
}
