use std::ffi::OsString;

pub(crate) fn worker_argv(args: &[OsString], flag: &str) -> (Option<OsString>, usize) {
    let mut value = None;
    let mut rest = args.iter().enumerate();
    while let Some((at, arg)) = rest.next() {
        if arg == "--" {
            return (value, at);
        }
        if arg == "-e" {
            rest.next();
        } else if arg == flag {
            value = Some(match args.get(at + 1) {
                Some(next) if next != "--" => {
                    rest.next();
                    next.clone()
                }
                _ => OsString::new(),
            });
        } else if let Some(inline) = arg.to_str().and_then(|text| text.strip_prefix(flag)?.strip_prefix('=')) {
            value = Some(OsString::from(inline));
        }
    }
    (value, args.len())
}
