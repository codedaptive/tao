pub struct Rate;

/// Returns the rate.
///
/// ```
/// assert_eq!(api::rate(), 1);
/// ```
pub fn rate() -> u32 {
    double() / 2
}

/// Doubles one.
fn double() -> u32 {
    2
}
