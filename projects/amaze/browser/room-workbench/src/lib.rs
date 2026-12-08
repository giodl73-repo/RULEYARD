//! Original AMAZE CLI policies, with only IO and output adapters replaced.
macro_rules! println {()=>{$crate::capture::emit(false,format_args!(""))};($($arg:tt)*)=>{$crate::capture::emit(false,format_args!($($arg)*))};}
macro_rules! eprintln {()=>{$crate::capture::emit(true,format_args!(""))};($($arg:tt)*)=>{$crate::capture::emit(true,format_args!($($arg)*))};}
mod capture;
#[path = "../../../tools/amaze-harness/src/cli.rs"]
mod cli;
#[path = "../../../tools/amaze-harness/src/commands/mod.rs"]
mod commands;
#[path = "../../../tools/amaze-harness/src/domain/mod.rs"]
mod domain;
#[path = "../../../tools/amaze-harness/src/evidence.rs"]
mod evidence;
#[path = "../../../tools/amaze-harness/src/markdown.rs"]
mod markdown;
mod platform;
#[path = "../../../tools/amaze-harness/src/room.rs"]
mod room;
#[path = "../../../tools/amaze-harness/src/rules/mod.rs"]
mod rules;
#[path = "../../../tools/amaze-harness/src/scenes.rs"]
mod scenes;
#[path = "../../../tools/amaze-harness/src/sim.rs"]
mod sim;
use serde::de::{MapAccess, Visitor};
use serde::{Deserialize, Deserializer};
use serde_json::json;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    args: Vec<String>,
    #[serde(deserialize_with = "files")]
    files: BTreeMap<String, String>,
}
fn files<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, String>, D::Error> {
    struct Files;
    impl<'de> Visitor<'de> for Files {
        type Value = BTreeMap<String, String>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("unique UTF-8 packet paths and text")
        }
        fn visit_map<M: MapAccess<'de>>(self, mut m: M) -> Result<Self::Value, M::Error> {
            let mut out = BTreeMap::new();
            while let Some((k, v)) = m.next_entry::<String, String>()? {
                if out.len() >= 128 {
                    return Err(serde::de::Error::custom("packet exceeds 128 entries"));
                }
                if out.insert(k, v).is_some() {
                    return Err(serde::de::Error::custom("duplicate packet path"));
                }
            }
            Ok(out)
        }
    }
    d.deserialize_map(Files)
}
fn refuse(message: impl AsRef<str>) -> String {
    json!({"kind":"refusal","message":message.as_ref(),"partial_report":false}).to_string()
}
fn path_ok(path: &str) -> bool {
    path.len() <= 160
        && !path.is_empty()
        && path.split('/').count() <= 8
        && path.split('/').all(|s| {
            !s.is_empty()
                && s != "."
                && s != ".."
                && s.len() <= 64
                && s.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        })
}
fn within(value: u32) -> bool {
    value <= 1000
}
fn optional(value: Option<u32>) -> bool {
    value.is_none_or(within)
}
fn packet_bounds(files: &BTreeMap<String, String>) -> Result<(), String> {
    if files.len() > 128 || files.values().map(String::len).sum::<usize>() > 1048576 {
        return Err("Packet limit: 128 files and 1 MiB total UTF-8 text".into());
    }
    for (path, text) in files {
        if files
            .keys()
            .any(|other| other != path && other.starts_with(&(path.clone() + "/")))
        {
            return Err(format!("Packet file/directory collision: {path}"));
        }
        if !path_ok(path)
            || text.len() > 131072
            || text.lines().count() > 2048
            || text.lines().any(|l| l.len() > 4096)
            || text
                .lines()
                .filter(|l| l.trim_start().starts_with('|'))
                .count()
                > 128
        {
            return Err(format!("Packet path/text/row limit: {path}"));
        }
        // Native beat-range expansion must stay bounded before invoking any policy.
        let bytes = text.as_bytes();
        for (i, c) in bytes.iter().enumerate() {
            if *c == b'P' {
                let digits: Vec<_> = bytes[i + 1..]
                    .iter()
                    .take_while(|c| c.is_ascii_digit())
                    .copied()
                    .collect();
                if !digits.is_empty()
                    && std::str::from_utf8(&digits)
                        .ok()
                        .and_then(|s| s.parse::<u32>().ok())
                        .is_none_or(|n| n > 1000)
                {
                    return Err(format!("Beat references exceed P1000: {path}"));
                }
            }
        }
        if path.ends_with("/SCENES.md") || path == "SCENES.md" {
            let doc = domain::ScenesDoc::from_markdown(text);
            if doc.beat_cards.as_ref().is_some_and(|beats| {
                beats.len() > 64
                    || beats.iter().any(|b| {
                        ![b.target_minutes, b.hint_at_minutes, b.slow_minutes]
                            .into_iter()
                            .all(optional)
                    })
            }) {
                return Err(format!(
                    "Timing limit: 64 beats and numeric fields up to 1000: {path}"
                ));
            }
        }
        if path.ends_with("/BUILD.md") || path == "BUILD.md" {
            let doc = domain::BuildDoc::from_markdown(text);
            if doc.components.as_ref().is_some_and(|rows| {
                rows.iter().any(|r| {
                    ![r.build_minutes, r.replacement_minutes, r.spare_qty]
                        .into_iter()
                        .all(optional)
                })
            }) {
                return Err(format!("Build numeric fields exceed 1000: {path}"));
            }
        }
        if path.ends_with("/BRIEF.md") || path == "BRIEF.md" {
            for line in text
                .lines()
                .filter(|l| l.to_lowercase().contains("target session"))
            {
                let digits: String = line
                    .chars()
                    .skip_while(|c| !c.is_ascii_digit())
                    .take_while(|c| c.is_ascii_digit())
                    .collect();
                if digits.parse::<u32>().is_ok_and(|n| n > 1000) {
                    return Err(format!("Brief session exceeds 1000: {path}"));
                }
            }
        }
    }
    Ok(())
}
fn command_bounds(c: &cli::Command) -> bool {
    use cli::Command::*;
    match c {
        Simulate(a) => a.runs <= 128 && within(a.target_minutes),
        Optimize(a) => within(a.target_minutes),
        Analyze(a) => within(a.target_minutes) && a.actual_times.values().copied().all(within),
        Run(a) => optional(a.clock_minutes),
        Matrix(a) => within(a.target_minutes),
        Score(a) => optional(a.target_minutes),
        Ops(a) => within(a.stagger_minutes) && within(a.finale_minutes),
        Record(a) => {
            [
                a.players,
                a.finish,
                a.hints,
                a.reset,
                Some(a.target_minutes),
            ]
            .into_iter()
            .all(optional)
                && a.actual_times.values().copied().all(within)
        }
        _ => true,
    }
}

#[wasm_bindgen]
pub fn evaluate(raw: &str) -> String {
    if raw.len() > 2097152 {
        return refuse("Request exceeds 2 MiB UTF-8");
    }
    let request: Request = match serde_json::from_str(raw) {
        Ok(r) => r,
        Err(e) => return refuse(format!("Invalid request: {e}")),
    };
    if request.args.len() > 96 || request.args.iter().any(|s| s.len() > 512) {
        return refuse("Argument limit: 96 arguments of 512 UTF-8 bytes");
    }
    if let Err(e) = packet_bounds(&request.files) {
        return refuse(e);
    }
    let paths: Vec<_> = request.files.keys().cloned().collect();
    capture::STATE.with(|s| {
        *s.borrow_mut() = capture::State {
            files: request.files,
            ..Default::default()
        }
    });
    let (exit, error) = match cli::parse_cli(request.args.clone()) {
        Ok(c) => {
            if !command_bounds(&c.command) {
                capture::STATE.with(|s| *s.borrow_mut() = Default::default());
                return refuse("Browser command limit: 128 simulation runs; numeric timing/count arguments up to 1000");
            }
            match commands::run(c.command) {
                Ok(()) => (0, None),
                Err(e) => {
                    eprintln!("error: {e}");
                    (1, Some(e))
                }
            }
        }
        Err(e) => {
            eprintln!("error: {e}\n");
            cli::print_help();
            (2, Some(e))
        }
    };
    let state = capture::STATE.with(|s| std::mem::take(&mut *s.borrow_mut()));
    if state.overflow {
        return refuse("Native report exceeds the 4 MiB channel limit");
    }
    json!({"kind":"report","exit_code":exit,"error":error,"stdout":state.stdout,"stderr":state.stderr,"proposed_files":state.changes,"args":request.args,"supplied_paths":paths,"authority":"Simulation and supplied-packet evidence only; no physical safety, playtest, build or field-readiness approval. Proposed record files do not update the source repository."}).to_string()
}
