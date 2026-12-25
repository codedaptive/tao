use rules::{RelPath, Rule};
use std::path::Path;

pub(crate) type ReadsFn<'a> = dyn Fn(&Rule, &Path, &[RelPath]) -> Result<Vec<RelPath>, String> + 'a;
