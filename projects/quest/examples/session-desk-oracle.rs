//! Independent typed oracle: original QUEST and original locked MUDDLE/RALLY.
//! No portable crate, virtual filesystem or WASM adapter is linked.
use muddle_core::{MuddleCommand, MuddleHost, MuddleSession, MuddleSessionSave};
use quest::{ai_dm_muddle_host, DiceEngine, RollOptions};
use serde_json::{json, Value};

fn host_state(h: &quest::QuestAiDmMuddleHost) -> Value {
    let s = h.state();
    json!({"scene":s.scene,"party_hp":s.party_hp,"party_focus":s.party_focus,"threat":s.threat,"treasure_sealed":s.treasure_sealed,"last_dm_move":s.last_dm_move})
}
fn play(save: Option<String>, commands: Vec<String>) -> Value {
    let mut h = ai_dm_muddle_host();
    let result = if let Some(raw) = save {
        let saved = match MuddleSessionSave::decode(&raw) {
            Ok(v) => v,
            Err(e) => return json!({"error_debug":format!("{e:#?}"),"state":host_state(&h)}),
        };
        MuddleSession::resume_for_host(&mut h, &saved)
    } else {
        MuddleSession::for_host(&h)
    };
    let mut session = match result {
        Ok(v) => v,
        Err(e) => return json!({"error_debug":format!("{e:#?}"),"state":host_state(&h)}),
    };
    let mut outcomes = Vec::new();
    for raw in commands {
        let turn = session.play_turn(&mut h, MuddleCommand::parse(&raw));
        let failed = turn.is_err();
        outcomes.push(format!("{turn:#?}"));
        if failed {
            break;
        }
    }
    let save = session.save_for_host(&h);
    json!({"outcomes_debug":outcomes,"session_debug":format!("{session:#?}"),"current_room":session.current_room,"state":host_state(&h),"checkpoint":h.export_checkpoint(),"save_debug":format!("{save:#?}"),"save_text":save.encode(),"resources_debug":format!("{:#?}",h.resource_panel()),"inventory_debug":format!("{:#?}",h.inventory_panel()),"objectives":h.objective_panel(&session.current_room),"commands_debug":format!("{:#?}",h.command_panel(&session.current_room)),"visuals_debug":format!("{:#?}",h.visual_nodes(&session.current_room)),"map":h.map_panel(&session.current_room)})
}
fn main() {
    let mut rows = vec![
        json!({"name":"original-surface","request":{"operation":"catalog"},"expected":{"surface_debug":format!("{:#?}",quest::ai_dm_muddle_surface())}}),
    ];
    for seed in ["", "own-seed", "雪-🌱", "seed with spaces"] {
        let mut engine = DiceEngine::new(seed, None);
        let mut requests = Vec::new();
        let mut outcomes = Vec::new();
        for expression in ["1d20+5", "2d6-1", "1d4", "1d20+", "128d6-100", "1d20"] {
            for (adv, disadv, bless) in [
                (false, false, false),
                (true, false, true),
                (false, true, false),
                (true, true, true),
            ] {
                requests.push(json!({"expression":expression,"advantage":adv,"disadvantage":disadv,"bless":bless,"scene_id":2,"beat_index":3,"log_stub":"Own supplied roll"}));
                let result = engine.roll_options(RollOptions {
                    expression: expression.into(),
                    advantage: adv,
                    disadvantage: disadv,
                    bless,
                    scene_id: Some(2),
                    beat_index: Some(3),
                    log_stub: Some("Own supplied roll".into()),
                });
                outcomes.push(json!({"result":result,"position_after":engine.position()}));
            }
        }
        rows.push(json!({"name":format!("original-dice-{seed}"),"request":{"operation":"dice","seed":seed,"rolls":requests},"expected":{"seed":seed,"outcomes":outcomes,"position":engine.position()}}));
    }
    let sequence = [
        "look",
        "go scene",
        "scout room",
        "advance scene",
        "enemy turn",
        "rally party",
        "go treasure",
        "unseal treasure",
        "look",
    ];
    for n in 0..=sequence.len() {
        let commands = sequence[..n]
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>();
        let expected = play(None, commands.clone());
        rows.push(json!({"name":format!("original-play-prefix-{n}"),"request":{"operation":"play","commands":commands},"expected":expected}));
        let save = expected["save_text"].as_str().unwrap().to_string();
        let follow = vec!["look".to_string()];
        rows.push(json!({"name":format!("original-resume-{n}"),"request":{"operation":"play","save":save,"commands":follow},"expected":play(Some(save),follow)}));
    }
    for commands in [
        vec!["unknown"],
        vec!["go missing"],
        vec!["scout room"],
        vec![
            "go scene",
            "scout room",
            "scout room",
            "scout room",
            "scout room",
            "advance scene",
            "enemy turn",
            "enemy turn",
            "enemy turn",
            "rally party",
        ],
    ] {
        let commands = commands.into_iter().map(str::to_string).collect::<Vec<_>>();
        rows.push(json!({"name":format!("original-errors-{}",rows.len()),"request":{"operation":"play","commands":commands},"expected":play(None,commands)}));
    }
    for raw in ["{bad".to_string(),"{}".to_string(),json!({"current_room":"missing","commands":[],"host_checkpoint":null}).to_string(),json!({"current_room":"table","commands":[],"host_checkpoint":"scene=1;party_hp=-1;party_focus=0;threat=1;treasure_sealed=true;last_dm_move=own"}).to_string(),json!({"current_room":"table","commands":[],"host_checkpoint":"scene=oops"}).to_string()] {
        rows.push(json!({"name":format!("original-save-case-{}",rows.len()),"request":{"operation":"play","save":raw,"commands":[]},"expected":play(Some(raw),vec![])}));
    }
    for (room,checkpoint) in [
        ("table","scene=1;party_hp=-1;party_focus=0;threat=1;treasure_sealed=true;last_dm_move=own"),
        ("missing","scene=1;party_hp=24;party_focus=3;threat=1;treasure_sealed=true;last_dm_move=own"),
        ("table","scene=oops"),
        ("table","scene=1;party_hp=24;party_focus=3;threat=1;treasure_sealed=maybe;last_dm_move=own"),
        ("table","scene=1;party_hp=24;party_focus=3;threat=1;treasure_sealed=true;last_dm_move=own;unknown=x"),
        ("table","scene=1;scene=7;party_hp=24;party_focus=3;threat=1;treasure_sealed=true;last_dm_move=own"),
        ("scene","scene=3;party_hp=15;party_focus=1;threat=2;treasure_sealed=false;last_dm_move=own"),
    ] {
        let raw=MuddleSessionSave{current_room:room.to_string(),commands:vec![],host_checkpoint:Some(checkpoint.to_string())}.encode();
        let commands=vec!["look".to_string()];
        rows.push(json!({"name":format!("original-encoded-checkpoint-{}",rows.len()),"request":{"operation":"play","save":raw,"commands":commands},"expected":play(Some(raw),commands)}));
    }
    println!("{}", serde_json::to_string_pretty(&rows).unwrap());
}
