use rules::{RelPath, Rule};
use std::path::Path;

pub(crate) type ReadsFn = dyn Fn(&Rule, &Path, &[RelPath], &[RelPath]) -> Vec<RelPath>;
