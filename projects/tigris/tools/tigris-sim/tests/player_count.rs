use std::process::Command;

#[test]
fn malformed_and_out_of_range_counts_never_start_a_simulation() {
    for (game, outside, range) in [("parliament", "5", "3 to 4"), ("upstage", "3", "4 to 8")] {
        for value in [None, Some("invalid"), Some(outside)] {
            let output = Command::new(env!("CARGO_BIN_EXE_tigris-sim"))
                .args(["--game", game, "--players"])
                .args(value)
                .output()
                .expect("run tigris-sim");
            assert_eq!(output.status.code(), Some(2), "{game} {value:?}");
            assert!(output.stdout.is_empty(), "{game} {value:?}");
            assert!(String::from_utf8_lossy(&output.stderr)
                .contains(&format!("--players requires an integer from {range}")));
        }
    }
}
