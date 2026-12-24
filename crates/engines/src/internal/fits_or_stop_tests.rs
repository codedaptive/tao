// codechi:test zut
use super::fits_or_stop::fits_or_stop;
use crate::types::Stop;
use ports::Cmd;

#[test]
fn fits_or_stop_refuses_only_commands_over_the_limit() {
    let mut cmd = Cmd::new("mypy");
    cmd.args.push("a".repeat(32_759).into());
    assert_eq!(fits_or_stop(&cmd), Ok(()));
    cmd.args.push("b".into());
    assert_eq!(
        fits_or_stop(&cmd),
        Err(Stop::Failed {
            code: None,
            stderr: "mypy: could not run: the command line exceeds the 32,767-character limit".into(),
        })
    );
}
