use super::own_ms::own_ms;

#[test]
fn own_ms_subtracts_union_and_per_call_start_up_within_wall_time() {
    for (elapsed, union, calls, start_up, expected) in [
        (100.0, 40.0, 0, 5.0, Ok(60.0)),
        (50.0, 50.0, 0, 5.0, Ok(0.0)),
        (40.0, 40.5, 0, 5.0, Err(["40.5 ms", "0 calls", "5 ms start-up", "40 ms"])),
        (100.0, 40.0, 4, 5.0, Ok(40.0)),
        (50.0, 40.0, 3, 5.0, Err(["40 ms", "3 calls", "5 ms start-up", "50 ms"])),
    ] {
        let actual = own_ms(elapsed, union, calls, start_up);
        match expected {
            Ok(ms) => assert_eq!(actual, Ok(ms), "elapsed={elapsed}, union={union}, calls={calls}, start_up={start_up}"),
            Err(details) => {
                let error = actual.unwrap_err();
                assert!(error.starts_with("cannot measure:"), "{error}");
                for detail in details {
                    assert!(error.contains(detail), "{error}");
                }
            }
        }
    }
}
