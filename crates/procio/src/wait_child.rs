use crate::child_process::ChildProcess;
use crate::stopped::stopped;
use crate::tree::Tree;
use crate::{Cmd, ProcError};
use std::process::ExitStatus;

pub(crate) fn wait_child(
    child: &mut impl ChildProcess,
    cmd: &Cmd,
    tree: Option<&Tree>,
) -> Result<ExitStatus, ProcError> {
    child.wait().map_err(|io| stopped(child, tree, cmd, io))
}
