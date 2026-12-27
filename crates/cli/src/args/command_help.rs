use super::USAGE;

pub(super) const STATE_FOLDER: &str = "The state folder serves one user, running one install or uninstall at a time.";
const NOTES: &[(&str, &str)] = &[("install", STATE_FOLDER), ("uninstall", STATE_FOLDER)];

pub fn command_help(word: &str) -> String {
    let prefix = format!("cctao {word}");
    let mut help = String::new();
    for line in USAGE.lines().skip(1).take_while(|line| !line.is_empty()) {
        if line.strip_prefix(&prefix).is_some_and(|tail| tail.is_empty() || tail.starts_with(' ')) {
            help.push_str(line);
            help.push('\n');
        }
    }
    if help.is_empty() {
        return help;
    }
    if let Some((_, note)) = NOTES.iter().find(|row| row.0 == word) {
        help.push('\n');
        help.push_str(note);
        help.push('\n');
    }
    help
}
