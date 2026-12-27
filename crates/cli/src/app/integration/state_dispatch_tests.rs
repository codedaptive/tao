// codechi:test zit
use super::home::Home;
use crate::ProcessValues;
use ports_fakes::FakeClock;
use std::{fs, io};

#[test]
fn state_dispatch_writes_config_under_the_passed_home() {
    for (switch, config) in [("off", "state = false\n"), ("on", "state = true\n")] {
        let home = Home::new();
        let cwd = Home::new();
        let clock = FakeClock::new(1_795_680_000);
        let process = ProcessValues {
            home: crate::Home::Absolute(home.0.clone()),
            vars: engines::EnvVars::default(),
            exe: Err(io::Error::other("no exe")),
            interactive: false,
            clock: &clock,
        };
        let args = vec!["state".to_string(), switch.to_string()];
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = crate::run(&args, &cwd.0, process, &mut out, &mut err);
        assert_eq!((code, err.as_slice()), (0, b"".as_slice()), "{switch}");
        assert_eq!(fs::read(home.0.join(".config/cctao/config.toml")).unwrap(), config.as_bytes(), "{switch}");
        let expected = match switch {
            "off" => format!("recording off: cctao check writes nothing under {}\n", home.0.join(".local").join("state").join("cctao").display()),
            _ => "recording on\n".to_string(),
        };
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{switch}");
    }
}
