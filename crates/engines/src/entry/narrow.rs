//! `Narrow`: how an engine is narrowed to the paths a check is given.

/// How an engine's run is cut to `Host::only`, the paths a check is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Narrow {
    /// Never narrowed: the engine runs over the folder whatever `only` is, and its findings are cut to the paths
    /// afterwards.
    Cannot,
    /// `run_plain` narrows the command: the trailing arguments `whole`, taken from the end of the built command, are
    /// replaced by `flags` then the paths, each as an operand (`operand`). `whole` is the entry's `after` tail that
    /// names the whole folder (ruff's `["."]`), or `[]` when the engine runs on its cwd with no path.
    Paths { whole: &'static [&'static str], flags: &'static [&'static str] },
    /// The engine's own flow narrows: a file list cut to the paths, the packages they fall in, or one run per path.
    Flow,
}
