use ports::Output;

pub(crate) fn printed_start(out: &Output) -> String {
    let printed = if out.stderr.is_empty() { &out.stdout } else { &out.stderr };
    String::from_utf8_lossy(&printed[..printed.len().min(200)]).into_owned()
}
