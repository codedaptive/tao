// codechi:test zut
use super::{ripgrep_cmd, RIPGREP};
use std::path::Path;

#[test]
fn passes_pattern_and_paths_as_separate_arguments() {
    let folder = Path::new("repo");
    for (ignore_case, args) in [
        (false, vec!["--json", "--no-config", "-e", "-a b", "--", "-x", "a b.md"]),
        (true, vec!["--json", "--no-config", "-i", "-e", "-a b", "--", "-x", "a b.md"]),
    ] {
        let cmd = ripgrep_cmd(&RIPGREP, "-a b", ignore_case, &["-x".into(), "a b.md".into()], folder, crate::fake_ports::fake_ports());
        assert_eq!(cmd.program, "rg");
        assert_eq!(cmd.cwd.as_deref(), Some(folder));
        assert_eq!(cmd.args, args, "ignore_case={ignore_case}");
    }
}
