use crate::child_process::ChildProcess;
use crate::tree::Tree;

pub(crate) fn stop(child: &mut impl ChildProcess, tree: Option<&Tree>) {
    if let Some(tree) = tree {
        tree.kill();
    }
    let _ = child.kill();
    let _ = child.wait();
}
