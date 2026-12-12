use super::read_shellcheck;
use crate::types::{Hit, ParseError};
use procio::Output;
use std::path::Path;

pub fn parse_shellcheck(out: &Output, check: &str, cwd: &Path, folder: &Path) -> Result<Vec<Hit>, ParseError> {
    read_shellcheck(out, check, cwd, folder).map(|(hits, _)| hits)
}
