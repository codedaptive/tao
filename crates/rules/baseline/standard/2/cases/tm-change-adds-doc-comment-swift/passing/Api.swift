public struct Rate {}

/// Returns the rate.
///
/// ```swift
/// let one = rate()
/// ```
public func rate() -> Int {
    double() / 2
}

/// Doubles one.
func double() -> Int {
    2
}
