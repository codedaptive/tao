// codechi:test zut
use super::too_long::too_long;
use ports::{Cmd, ProcError};

#[test]
fn too_long_refuses_only_commands_over_the_limit() {
    let mut cmd = Cmd::new("vulture");
    cmd.args.push("a".repeat(32_756).into());
    assert!(too_long(&cmd).is_none(), "quoted program, space, argument and NUL fit in 32,767");
    cmd.args.push("b".into());
    let err = too_long(&cmd).expect("the extra space and argument exceed 32,767");
    assert!(matches!(err, ProcError::Spawn { .. }));
    assert_eq!(err.to_string(), "vulture: could not run: the command line exceeds the 32,767-character limit");
}
