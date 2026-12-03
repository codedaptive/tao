//! `rubocop_args`: the options every rubocop check run starts with, on its platform.

/// `--cache false --no-server --format json --ignore-disable-comments`, without `--no-server` on Windows
/// (`windows`). `--cache false` keeps the check run from writing rubocop's result cache, and `--no-server` from
/// starting or using its server. Where rubocop has no server (Windows, which has no fork:
/// `RuboCop::Server.support_server?` is false) it refuses every server option, `--no-server` included, with
/// `RuboCop server is not supported by this Ruby.` and exit 2 (Actions run 47023893284, windows-latest, rubocop
/// 1.92.3); there no server can start, so the run is serverless without it.
pub(crate) const fn rubocop_args(windows: bool) -> &'static [&'static str] {
    if windows {
        &["--cache", "false", "--format", "json", "--ignore-disable-comments"]
    } else {
        &["--cache", "false", "--no-server", "--format", "json", "--ignore-disable-comments"]
    }
}
