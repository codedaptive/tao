// codechi:test zut
use super::check_exit;
use procio::Output;

#[test]
fn check_exit_cases() {
    for (code, expected) in [
        (Some(0), Ok(())),
        (Some(2), Ok(())),
        (Some(3), Ok(())),
        (Some(1), Err("dart analyze exited 1, not 0, 2 or 3: failure")),
        (None, Err("dart analyze was stopped by a signal, not 0, 2 or 3: failure")),
    ] {
        let out = Output { code, stdout: Vec::new(), stderr: b"failure".to_vec() };
        assert_eq!(check_exit(&out).map_err(|e| e.why), expected.map_err(String::from), "{code:?}");
    }
}
