#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SilencerWhen {
    Bool(bool),
    Extra(&'static [&'static str]),
    Missing(&'static [&'static str]),
    Exact(&'static [&'static str]),
    Checks(&'static [&'static str]),
    Values(&'static [&'static str]),
    Above(f64),
    Below(f64),
    Limit(f64),
    Only(&'static [&'static str]),
}
