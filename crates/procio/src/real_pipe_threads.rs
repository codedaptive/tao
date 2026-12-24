use crate::pipe_threads::PipeThreads;
use crate::real::Real;
use crate::spawn_reader::spawn_reader;
use crate::spawn_writer::spawn_writer;
use std::io::{self, Read, Write};
use std::thread::JoinHandle;

impl PipeThreads for Real {
    fn reader<R: Read + Send + 'static>(&self, r: R) -> JoinHandle<io::Result<Vec<u8>>> {
        spawn_reader(r)
    }

    fn writer<W: Write + Send + 'static>(&self, w: W, bytes: Vec<u8>) -> JoinHandle<io::Result<()>> {
        spawn_writer(w, bytes)
    }
}
