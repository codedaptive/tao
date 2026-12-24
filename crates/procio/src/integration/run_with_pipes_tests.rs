// codechi:test zit
use crate::pipe_threads::PipeThreads;
use crate::run_with::run_with;
use crate::{Cmd, ProcError};
use std::io::{self, Read, Write};
use std::thread::{self, JoinHandle};

struct PanicPipes {
    reader: bool,
}

impl PipeThreads for PanicPipes {
    fn reader<R: Read + Send + 'static>(&self, r: R) -> JoinHandle<io::Result<Vec<u8>>> {
        if self.reader {
            return thread::spawn(move || {
                drop(r);
                panic!("reader panic");
            });
        }
        crate::spawn_reader::spawn_reader(r)
    }

    fn writer<W: Write + Send + 'static>(&self, w: W, bytes: Vec<u8>) -> JoinHandle<io::Result<()>> {
        if !self.reader {
            return thread::spawn(move || {
                drop(w);
                panic!("writer panic");
            });
        }
        crate::spawn_writer::spawn_writer(w, bytes)
    }
}

#[test]
fn run_with_pipe_panic_cases() {
    #[cfg(unix)]
    let cmd = Cmd::new("true");
    #[cfg(windows)]
    let cmd = Cmd { args: vec!["/c".into(), "exit 0".into()], ..Cmd::new("cmd") };
    #[cfg(unix)]
    let program = "true";
    #[cfg(windows)]
    let program = "cmd";

    let mut failed = Vec::new();
    for (name, reader) in [("reader panics", true), ("writer panics", false)] {
        let result = run_with(
            &cmd,
            &crate::process_path_env::process_path_env(),
            &host::SystemClock::default(),
            &crate::real::Real,
            &PanicPipes { reader },
        );
        if !matches!(result, Err(ProcError::Spawn { program: p, io })
            if p == program && io.to_string() == "a pipe thread panicked")
        {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
