#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pick {
    Arg(&'static str),
    ArgBut { flag: &'static str, but: &'static str, but_flag: &'static str },
    File(&'static str),
    None,
}
