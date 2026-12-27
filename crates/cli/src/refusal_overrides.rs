#[path = "refusal_overrides_has.rs"]
mod refusal_overrides_has;
#[path = "refusal_overrides_set.rs"]
mod refusal_overrides_set;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct RefusalOverrides {
    bits: u8,
}
