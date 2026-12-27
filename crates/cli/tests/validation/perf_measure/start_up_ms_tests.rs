use super::start_up_ms::start_up_ms;

#[test]
fn start_up_is_wall_time_outside_the_control_interval() {
    for (wall, interval, expected) in [
        (12.5, 2.5, Ok(10.0)),
        (3.0, 3.0, Ok(0.0)),
        (2.5, 4.0, Err("cannot measure: the control wrapper's interval 4 ms exceeds its wall time 2.5 ms")),
    ] {
        assert_eq!(start_up_ms(wall, interval), expected.map_err(str::to_owned), "wall={wall}, interval={interval}");
    }
}
