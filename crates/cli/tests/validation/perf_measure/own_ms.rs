pub fn own_ms(elapsed: f64, union: f64, calls: usize, start_up: f64) -> Result<f64, String> {
    let own = elapsed - union - calls as f64 * start_up;
    if own < 0.0 {
        return Err(format!(
            "cannot measure: the engines' union {union} ms plus {calls} calls at {start_up} ms start-up each \
             exceeds wall time {elapsed} ms"
        ));
    }
    Ok(own)
}
