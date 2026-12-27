pub fn own_ms(elapsed: f64, union: f64) -> Result<f64, String> {
    if union <= elapsed {
        Ok(elapsed - union)
    } else {
        Err(format!("cannot measure: the engines' union {union} ms exceeds wall time {elapsed} ms"))
    }
}
