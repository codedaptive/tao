use std::collections::HashMap;
use std::path::Path;

type Options = HashMap<String, String>;

struct Ini<'a> {
    order: Vec<&'a str>,
    sections: HashMap<&'a str, Options>,
}

pub(crate) fn pylint_ini_jobs(path: &Path, text: &str) -> Option<String> {
    let shared = path.iter().any(|part| part == "setup.cfg" || part == "tox.ini");
    let text = text.strip_prefix('\u{feff}').unwrap_or(text).replace("\r\n", "\n").replace('\r', "\n");
    let Ini { order, mut sections } = parse(&text)?;
    let defaults = sections.remove("DEFAULT").unwrap_or_default();
    let mut jobs = None;
    for name in order {
        if name == "DEFAULT" || (shared && !name.starts_with("pylint")) {
            continue;
        }
        let options = sections.get(name)?;
        let inherited = defaults.iter().filter(|(key, _)| !options.contains_key(*key));
        for (key, value) in options.iter().chain(inherited) {
            if key == "jobs" || value.contains('%') {
                let mut expansion = Expansion { output: Some(String::new()), substitutions: 0 };
                expansion.interpolate(value, options, &defaults, 1)?;
                if key == "jobs" {
                    jobs = Some(expansion.output.unwrap_or_default());
                }
            }
        }
    }
    jobs
}

fn parse(text: &str) -> Option<Ini<'_>> {
    let mut sections = HashMap::new();
    let mut order = Vec::new();
    let mut lines = text.lines().filter_map(token).peekable();
    while let Some((indent, line)) = lines.next() {
        if line.is_empty() {
            continue;
        }
        if let Some(name) = header(line) {
            if name != "DEFAULT" && sections.contains_key(name) {
                return None;
            }
            order.push(name);
            sections.entry(name).or_insert_with(Options::new);
            continue;
        }
        let section = sections.get_mut(order.last()?)?;
        let (key, value) = line.split_once(['=', ':'])?;
        let key = key.trim_end().to_lowercase();
        if key.is_empty() || section.contains_key(&key) {
            return None;
        }
        let mut value = value.trim_start().to_owned();
        while let Some((_, next)) = lines.next_if(|(level, next)| next.is_empty() || *level > indent) {
            value.push('\n');
            value.push_str(next);
        }
        value.truncate(value.trim_end().len());
        section.insert(key, value);
    }
    Some(Ini { order, sections })
}

fn token(line: &str) -> Option<(usize, &str)> {
    let indent = line.chars().take_while(|c| c.is_whitespace()).count();
    let text = line.trim();
    if text.starts_with(['#', ';']) {
        return None;
    }
    for (at, _) in text.match_indices(['#', ';']) {
        if text[..at].ends_with(char::is_whitespace) {
            return Some((indent, text[..at].trim_end()));
        }
    }
    Some((indent, text))
}

fn header(line: &str) -> Option<&str> {
    let (name, _) = line.strip_prefix('[')?.rsplit_once(']')?;
    (!name.is_empty()).then_some(name)
}

struct Expansion {
    output: Option<String>,
    substitutions: usize,
}

impl Expansion {
    fn interpolate(&mut self, mut text: &str, options: &Options, defaults: &Options, depth: usize) -> Option<()> {
        const MAX_INTERPOLATION_DEPTH: usize = 10;
        const MAX_SUBSTITUTIONS: usize = 4096;
        const MAX_EXPANDED_BYTES: usize = 1024 * 1024;
        if depth > MAX_INTERPOLATION_DEPTH {
            return None;
        }
        while let Some((prefix, rest)) = text.split_once('%') {
            let output = self.output.as_mut()?;
            output.push_str(prefix);
            if let Some(tail) = rest.strip_prefix('%') {
                output.push('%');
                text = tail;
                continue;
            }
            let (key, tail) = rest.strip_prefix('(')?.split_once(')')?;
            text = tail.strip_prefix('s')?;
            let key = key.to_lowercase();
            let value = options.get(&key).or_else(|| defaults.get(&key))?;
            self.substitutions += 1;
            if self.substitutions > MAX_SUBSTITUTIONS || output.len() + value.len() > MAX_EXPANDED_BYTES {
                self.output = None;
                return Some(());
            }
            if value.contains('%') {
                self.interpolate(value, options, defaults, depth + 1)?;
                if self.output.is_none() {
                    return Some(());
                }
            } else {
                output.push_str(value);
            }
        }
        self.output.as_mut()?.push_str(text);
        Some(())
    }
}
