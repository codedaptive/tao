pub fn real_clock() -> &'static host::SystemClock {
    Box::leak(Box::new(host::SystemClock::new()))
}
