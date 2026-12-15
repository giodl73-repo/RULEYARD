use std::process::Command;

#[test]
fn invalid_run_count_reports_error_without_running_simulation() {
    for args in [&["--runs", "invalid"][..], &["--runs"][..]] {
        let output = Command::new(env!("CARGO_BIN_EXE_banish"))
            .args(args)
            .output()
            .expect("run BANISH");

        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("--runs requires"));
    }
}
