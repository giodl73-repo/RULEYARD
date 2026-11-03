use std::io::{self, Read, Write};
fn main() {
    let mut raw = String::new();
    let output = match io::stdin()
        .take(banish_workbench::MAX_REQUEST_BYTES as u64 + 1)
        .read_to_string(&mut raw)
    {
        Ok(_) => banish_workbench::evaluate(&raw),
        Err(_) => banish_workbench::refusal("Stdin", "Expected bounded UTF-8 JSON on stdin"),
    };
    let code = match serde_json::from_str::<serde_json::Value>(&output) {
        Ok(v) if v["kind"] == "report" => 0,
        Ok(v) if v["kind"] == "refusal" => 2,
        _ => 3,
    };
    if writeln!(io::stdout().lock(), "{output}").is_err() {
        std::process::exit(2);
    }
    std::process::exit(code);
}
