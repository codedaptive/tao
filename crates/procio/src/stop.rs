use crate::child_process::ChildProcess;
use crate::tree::Tree;
use ports::Clock;

pub(crate) fn stop(child: &mut impl ChildProcess, tree: Option<&Tree>, clock: &impl Clock) {
    if let Some(tree) = tree {
        tree.kill(clock);
    }
    let _ = child.kill();
    let _ = child.wait();
}
