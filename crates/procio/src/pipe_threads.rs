use std::io::{self, Read, Write};
use std::thread::JoinHandle;

pub(crate) trait PipeThreads {
    fn reader<R: Read + Send + 'static>(&self, r: R) -> JoinHandle<io::Result<Vec<u8>>>;
    fn writer<W: Write + Send + 'static>(&self, w: W, bytes: Vec<u8>) -> JoinHandle<io::Result<()>>;
}
