pub fn start_up_spread(samples: &[f64]) -> (f64, f64) {
    samples.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(low, high), &sample| {
        (low.min(sample), high.max(sample))
    })
}
