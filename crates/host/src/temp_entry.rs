use std::io;
use std::path::Path;

pub(crate) trait TempEntry {
    fn create(&self, path: &Path) -> io::Result<()>;
}
