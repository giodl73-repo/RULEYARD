//! Same QUEST Rust policies, with bounded packet IO and captured original output.
macro_rules! println {()=>{$crate::capture::emit(false,format_args!(""))};($($arg:tt)*)=>{$crate::capture::emit(false,format_args!($($arg)*))};}
macro_rules! eprintln {()=>{$crate::capture::emit(true,format_args!(""))};($($arg:tt)*)=>{$crate::capture::emit(true,format_args!($($arg)*))};}
mod capture;
#[allow(dead_code, unused_imports)]
#[path = "../../../src/lib.rs"]
mod original_host;
mod platform;
use muddle_core::{MuddleCommand, MuddleHost, MuddleSession, MuddleSessionSave};
use original_host::cli;
use serde::{
    de::{MapAccess, Visitor},
    Deserialize, Deserializer,
};
use serde_json::json;
use std::collections::BTreeMap;
use wasm_bindgen::prelude::*;

#[derive(Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Cli {
        args: Vec<String>,
        #[serde(deserialize_with = "files")]
        files: BTreeMap<String, String>,
        #[serde(default)]
        stdin: String,
    },
    Dice {
        seed: String,
        rolls: Vec<Roll>,
    },
    Play {
        save: Option<String>,
        commands: Vec<String>,
    },
    Catalog {},
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Roll {
    expression: String,
    #[serde(default)]
    advantage: bool,
    #[serde(default)]
    disadvantage: bool,
    #[serde(default)]
    bless: bool,
    scene_id: Option<u32>,
    beat_index: Option<u32>,
    log_stub: Option<String>,
}
fn files<'de, D: Deserializer<'de>>(d: D) -> Result<BTreeMap<String, String>, D::Error> {
    struct Files;
    impl<'de> Visitor<'de> for Files {
        type Value = BTreeMap<String, String>;
        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("unique packet paths and UTF-8 contents")
        }
        fn visit_map<M: MapAccess<'de>>(self, mut m: M) -> Result<Self::Value, M::Error> {
            let mut out = BTreeMap::new();
            while let Some((k, v)) = m.next_entry::<String, String>()? {
                if out.len() >= 128 {
                    return Err(serde::de::Error::custom("packet exceeds 128 files"));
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
pub(crate) fn path_ok(p: &str) -> bool {
    !p.is_empty()
        && p.len() <= 160
        && p.split('/').count() <= 8
        && p.split('/').all(|s| {
            !s.is_empty()
                && s != "."
                && s != ".."
                && s.len() <= 64
                && s.bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
        })
}
fn bounded_roll(expression: &str) -> bool {
    cli::parse_roll_expression(expression).map_or(true, |(count, sides, modifier)| {
        count <= 128 && sides <= 1_000_000 && i64::from(modifier).abs() <= 1_000_000
    })
}
fn packet_bounds(files: &BTreeMap<String, String>) -> bool {
    files.values().map(String::len).sum::<usize>() <= 1048576
        && files.iter().all(|(p, t)| {
            path_ok(p)
                && t.len() <= 131072
                && t.lines().count() <= 2048
                && t.lines().all(|l| l.len() <= 4096)
                && !files.keys().any(|q| q.starts_with(&(p.clone() + "/")))
        })
}
fn checkpoint_bounds(checkpoint: &str) -> bool {
    checkpoint.len() <= 16384
        && checkpoint.split(';').all(|part| {
            let Some((key, value)) = part.split_once('=') else {
                return true;
            };
            !matches!(key, "scene" | "party_hp" | "party_focus" | "threat")
                || value
                    .parse::<i64>()
                    .map_or(true, |v| v.unsigned_abs() <= 1_000_000)
        })
}
fn state(h: &original_host::QuestAiDmMuddleHost) -> serde_json::Value {
    let s = h.state();
    json!({"scene":s.scene,"party_hp":s.party_hp,"party_focus":s.party_focus,"threat":s.threat,"treasure_sealed":s.treasure_sealed,"last_dm_move":s.last_dm_move})
}
fn json_numbers_bounded(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Number(n) => n
            .as_f64()
            .is_some_and(|v| v.is_finite() && v.abs() <= 1_000_000.0),
        serde_json::Value::Array(a) => a.iter().all(json_numbers_bounded),
        serde_json::Value::Object(m) => m.values().all(json_numbers_bounded),
        _ => true,
    }
}
const AUTHORITY:&str="Synthetic/supplied mechanical evidence only. No campaign canon, prep review, session closeout, rubric/style ratification, generated narration or shared SDK claim.";

#[wasm_bindgen]
pub fn evaluate(raw: &str) -> String {
    if raw.len() > 2097152 {
        return refuse("request exceeds 2 MiB UTF-8");
    }
    let request: Request = match serde_json::from_str(raw) {
        Ok(v) => v,
        Err(e) => return refuse(e.to_string()),
    };
    match request {
        Request::Cli {args,files,stdin}=>{
            if args.len()>96||args.iter().any(|a|a.len()>512||a.contains('\0'))||stdin.len()>131072||!packet_bounds(&files){return refuse("packet/argument/stdin bounds exceeded or invalid/colliding logical paths");}
            if args.first().is_some_and(|s|s=="roll")&&args.get(1).is_some_and(|s|!bounded_roll(s)){return refuse("dice admission permits at most 128 dice, 1000000 sides and modifier magnitude 1000000; native invalid expressions remain native errors");}
            if files.iter().filter(|(p,_)|p.ends_with(".json")||p.ends_with(".jsonl")).any(|(p,t)| {
                if p.ends_with(".jsonl") {t.lines().any(|l|serde_json::from_str(l).is_ok_and(|v|!json_numbers_bounded(&v)))}
                else {serde_json::from_str(t).is_ok_and(|v|!json_numbers_bounded(&v))}
            })||serde_json::from_str(&stdin).is_ok_and(|v|!json_numbers_bounded(&v)){return refuse("supplied JSON state/checkpoint/event/inbound numbers require magnitude <=1000000 for portable integer behavior");}
            capture::STATE.with(|s|*s.borrow_mut()=capture::State{files:files.clone(),stdin,..Default::default()});
            for path in files.keys(){if let Some((parent,_))=path.rsplit_once('/'){let _=platform::filesystem::create_dir_all(parent);}}
            let exit=cli::run_cli(args.clone());
            capture::STATE.with(|s| {
                let mut s=s.borrow_mut();
                let answer=if s.overflow {refuse("native output exceeds 4 MiB channel limit; no partial report")}else{
                    let proposals=s.files.iter().filter(|(p,t)|files.get(*p)!=Some(*t)).map(|(p,t)|(p.clone(),t.clone())).collect::<BTreeMap<_,_>>();
                    let deleted=files.keys().filter(|p|!s.files.contains_key(*p)).cloned().collect::<Vec<_>>();
                    json!({"kind":"report","operation":"cli","args":args,"exit_code":exit,"stdout":s.stdout,"stderr":s.stderr,"files":s.files,"proposals":proposals,"deleted":deleted,"authority_boundary":AUTHORITY,"io_boundary":"Case-sensitive packet paths and explicit virtual IO errors; no host fallback. Directory enumeration uses logical path order."}).to_string()
                };*s=capture::State::default();answer
            })
        }
        Request::Dice {seed,rolls}=>{
            if seed.len()>512||rolls.len()>128||rolls.iter().any(|r|r.expression.len()>512||!bounded_roll(&r.expression)||r.scene_id.is_some_and(|v|v>1_000_000)||r.beat_index.is_some_and(|v|v>1_000_000)||r.log_stub.as_ref().is_some_and(|s|s.len()>512)){return refuse("dice request exceeds portable count, seed, expression or metadata bounds");}
            let mut engine=cli::DiceEngine::new(&seed,None);let mut outcomes=Vec::new();
            for r in rolls {
                let result=engine.roll_options(cli::RollOptions{expression:r.expression,advantage:r.advantage,disadvantage:r.disadvantage,bless:r.bless,scene_id:r.scene_id.map(|v|v as usize),beat_index:r.beat_index.map(|v|v as usize),log_stub:r.log_stub});
                outcomes.push(json!({"result":result,"position_after":engine.position()}));
            }
            json!({"kind":"report","operation":"dice","seed":seed,"outcomes":outcomes,"position":engine.position(),"authority_boundary":AUTHORITY}).to_string()
        }
        Request::Catalog {}=>{
            json!({"kind":"report","operation":"catalog","surface_debug":format!("{:#?}",original_host::ai_dm_muddle_surface()),"authority_boundary":AUTHORITY}).to_string()
        }
        Request::Play {save,commands}=>{
            if commands.len()>128||commands.iter().any(|s|s.len()>256)||save.as_ref().is_some_and(|s|s.len()>65536){return refuse("play permits 128 commands of 256 bytes and a 64 KiB save");}
            let mut h=original_host::ai_dm_muddle_host();
            let start=if let Some(raw)=save {
                let saved=match MuddleSessionSave::decode(&raw){Ok(v)=>v,Err(e)=>return json!({"kind":"report","operation":"play","error_debug":format!("{e:#?}"),"state":state(&h),"authority_boundary":AUTHORITY}).to_string()};
                if saved.commands.len()+commands.len()>128||saved.commands.iter().any(|s|s.len()>256)||saved.host_checkpoint.as_ref().is_some_and(|s|!checkpoint_bounds(s)){return refuse("saved history/checkpoint exceeds command/counter bounds");}
                MuddleSession::resume_for_host(&mut h,&saved)
            } else {MuddleSession::for_host(&h)};
            let mut session=match start {Ok(v)=>v,Err(e)=>return json!({"kind":"report","operation":"play","error_debug":format!("{e:#?}"),"state":state(&h),"authority_boundary":AUTHORITY}).to_string()};
            let mut outcomes=Vec::new();
            for raw in commands {
                let turn=session.play_turn(&mut h,MuddleCommand::parse(&raw));let failed=turn.is_err();
                outcomes.push(format!("{turn:#?}"));if failed {break;}
            }
            let saved=session.save_for_host(&h);let save_text=saved.encode();
            json!({"kind":"report","operation":"play","outcomes_debug":outcomes,"session_debug":format!("{session:#?}"),"current_room":session.current_room,"transcript":session.transcript.iter().map(|t|json!({"room_id":t.room_id,"command":format!("{:?}",t.command),"response":t.response})).collect::<Vec<_>>(),"room":h.room(&session.current_room).map(|r|json!({"id":r.id,"title":r.title,"description":r.description,"exits":r.exits.iter().map(|e|json!({"command":e.command,"target_room":e.target_room,"label":e.label})).collect::<Vec<_>>()})),"command_hints":h.command_panel(&session.current_room).iter().map(|c|json!({"command":c.command,"description":c.description})).collect::<Vec<_>>(),"state":state(&h),"checkpoint":h.export_checkpoint(),"save_debug":format!("{saved:#?}"),"save_text":save_text,"resources_debug":format!("{:#?}",h.resource_panel()),"inventory_debug":format!("{:#?}",h.inventory_panel()),"objectives":h.objective_panel(&session.current_room),"commands_debug":format!("{:#?}",h.command_panel(&session.current_room)),"visuals_debug":format!("{:#?}",h.visual_nodes(&session.current_room)),"map":h.map_panel(&session.current_room),"authority_boundary":AUTHORITY}).to_string()
        }
    }
}
