use std::io::{self, Read};
fn main() {
    let mut bytes = Vec::new();
    if io::stdin().take(2097153).read_to_end(&mut bytes).is_err() {
        std::process::exit(3);
    }
    let out = match std::str::from_utf8(&bytes) {
        Ok(raw) => quest_session_desk::evaluate(raw),
        Err(_) => {
            "{\"kind\":\"refusal\",\"message\":\"Input must be UTF-8\",\"partial_report\":false}"
                .into()
        }
    };
    println!("{out}");
    let refused = serde_json::from_str::<serde_json::Value>(&out)
        .ok()
        .is_some_and(|v| v["kind"] == "refusal");
    std::process::exit(if refused { 2 } else { 0 });
}
