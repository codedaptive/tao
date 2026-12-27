pub fn start_up_ms(wall_ms: f64, interval_ms: f64) -> Result<f64, String> {
    if interval_ms > wall_ms {
        return Err(format!(
            "cannot measure: the control wrapper's interval {interval_ms} ms exceeds its wall time {wall_ms} ms"
        ));
    }
    Ok(wall_ms - interval_ms)
}
