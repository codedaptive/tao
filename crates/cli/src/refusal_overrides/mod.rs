mod refusal_overrides_has;
mod refusal_overrides_in_force;
mod refusal_overrides_set;

#[cfg(test)]
mod refusal_overrides_tests;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct RefusalOverrides {
    bits: u8,
}
