//! `answered`: a tool step's output (SwiftPM, cargo metadata), or why it stopped the rule. It runs a program, so its
//! tests are the zone integration tests tests/periphery.rs and tests/layers.rs and it has no unit-test sibling.

use crate::host::Host;
use crate::ran::ran;
use crate::types::Stop;
use procio::{Cmd, Output};

/// The output of a tool step (SwiftPM, cargo metadata) that exited 0; any other exit is `Failed` with its code and
/// its stderr, or its stdout when stderr is empty (SwiftPM prints some build errors there).
pub(crate) fn answered(cmd: &Cmd, host: &Host) -> Result<Output, Stop> {
    let out = ran(cmd, host)?;
    if out.code == Some(0) {
        return Ok(out);
    }
    let printed = if out.stderr.is_empty() { &out.stdout } else { &out.stderr };
    Err(Stop::Failed { code: out.code, stderr: String::from_utf8_lossy(printed).into_owned() })
}
