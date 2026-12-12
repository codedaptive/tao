use super::USAGE;

pub fn command_help(word: &str) -> String {
    let prefix = format!("cctao {word}");
    let mut help = String::new();
    for line in USAGE.lines().skip(1).take_while(|line| !line.is_empty()) {
        if line.strip_prefix(&prefix).is_some_and(|tail| tail.is_empty() || tail.starts_with(' ')) {
            help.push_str(line);
            help.push('\n');
        }
    }
    help
}
