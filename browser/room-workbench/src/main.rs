use std::io::{self, Read};
fn main() {
    let mut bytes = Vec::new();
    if io::stdin().take(2097153).read_to_end(&mut bytes).is_err() {
        std::process::exit(3);
    }
    let out = match std::str::from_utf8(&bytes) {
        Ok(raw) => amaze_workbench::evaluate(raw),
        Err(_) => {
            "{\"kind\":\"refusal\",\"message\":\"Input must be UTF-8\",\"partial_report\":false}"
                .to_string()
        }
    };
    println!("{out}");
    let code = if serde_json::from_str::<serde_json::Value>(&out)
        .ok()
        .and_then(|v| v["kind"].as_str().map(str::to_owned))
        .as_deref()
        == Some("refusal")
    {
        2
    } else {
        0
    };
    std::process::exit(code);
}
