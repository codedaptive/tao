// codechi:test zit
use crate::child_process::ChildProcess;
use crate::stop::stop;
use ports_fakes::FakeClock;
use std::io::{self, ErrorKind};
use std::process::ExitStatus;

#[derive(Default)]
pub(crate) struct Script {
    pub calls: Vec<&'static str>,
    pub kill_error: bool,
    pub status: Option<ExitStatus>,
    pub error: Option<ErrorKind>,
}

impl ChildProcess for Script {
    type Stdin = io::Sink;
    type Stdout = io::Empty;
    type Stderr = io::Empty;

    fn id(&self) -> u32 {
        123
    }

    #[cfg(windows)]
    fn raw_handle(&self) -> usize {
        0
    }

    fn take_pipes(&mut self) -> Option<(Self::Stdin, Self::Stdout, Self::Stderr)> {
        None
    }

    fn kill(&mut self) -> io::Result<()> {
        self.calls.push("kill");
        if self.kill_error {
            return Err(ErrorKind::PermissionDenied.into());
        }
        Ok(())
    }

    fn wait(&mut self) -> io::Result<ExitStatus> {
        self.calls.push("wait");
        self.status.ok_or_else(|| self.error.take().unwrap_or(ErrorKind::Other).into())
    }

    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.calls.push("try_wait");
        match self.error.take() {
            Some(kind) => Err(kind.into()),
            None => Ok(self.status),
        }
    }
}

#[test]
fn stop_cases() {
    let mut failed = Vec::new();
    for (name, kill_error) in [("kill succeeds", false), ("kill fails", true)] {
        let mut child = Script { kill_error, ..Script::default() };
        stop(&mut child, None, &FakeClock::new(0));
        if child.calls != ["kill", "wait"] {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn stop_kills_the_tree_before_the_child() {
    use super::stand_in_os::StandInOs;
    use crate::tree::Tree;
    use std::cell::RefCell;

    struct Child<'a>(&'a RefCell<Vec<String>>);

    impl ChildProcess for Child<'_> {
        type Stdin = io::Sink;
        type Stdout = io::Empty;
        type Stderr = io::Empty;

        fn id(&self) -> u32 {
            123
        }

        #[cfg(windows)]
        fn raw_handle(&self) -> usize {
            0
        }

        fn take_pipes(&mut self) -> Option<(Self::Stdin, Self::Stdout, Self::Stderr)> {
            None
        }

        fn kill(&mut self) -> io::Result<()> {
            self.0.borrow_mut().push("kill".to_owned());
            Ok(())
        }

        fn wait(&mut self) -> io::Result<ExitStatus> {
            self.0.borrow_mut().push("wait".to_owned());
            Ok(ExitStatus::default())
        }

        fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
            panic!("unexpected try_wait")
        }
    }

    let os = StandInOs::default();
    let mut child = Child(&os.calls);
    #[cfg(unix)]
    let tree = Tree::start(&os, 123).unwrap();
    #[cfg(windows)]
    let tree = Tree::start(&os, 1, crate::os_process::OsProcess(0)).unwrap();
    stop(&mut child, Some(&tree), &FakeClock::new(0));
    #[cfg(unix)]
    assert_eq!(os.calls.borrow().as_slice(), ["kill_group 123 0ns", "kill", "wait"]);
    #[cfg(windows)]
    assert_eq!(
        os.calls.borrow().as_slice(),
        ["create_job", "assign", "resume_threads_of", "terminate", "kill", "wait"]
    );
}
