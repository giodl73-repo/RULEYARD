mod original;
use muddle_core::*;
pub(crate) use original::*;
use rally_core::*;
use serde::Deserialize;
use serde_json::{json, Value};
use wasm_bindgen::prelude::*;

pub const MAX_REQUEST_BYTES: usize = 262144;
pub const MAX_SAVE_BYTES: usize = 65536;
const MAX_COMMANDS: usize = 128;
#[derive(Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
enum Request {
    Catalog {},
    Single {
        seed: String,
        years: u32,
        variant: String,
        profile: String,
    },
    Batch {
        seed: String,
        years: u32,
        runs: u32,
        variant: String,
        profile: String,
    },
    Variant {
        seed: String,
        years: u32,
        runs: u32,
        variant: String,
        profile: String,
    },
    Profile {
        seed: String,
        years: u32,
        runs: u32,
        profile: String,
    },
    Play {
        save: Option<String>,
        commands: Vec<String>,
    },
    Resume {
        save: String,
    },
}
pub fn refusal(code: &str, message: &str) -> String {
    json!({"kind":"refusal","code":code,"message":message}).to_string()
}
fn report(native: Value, debug: String) -> String {
    json!({"kind":"report","readiness_scope":LAUNCHER_READINESS_SCOPE,"claim_class":"exploratory-model-or-prototype-evidence","native":native,"native_debug":debug}).to_string()
}
fn variant(v: &SettlementVariant) -> Value {
    json!({"name":v.name,"food_bonus":v.food_bonus,"wood_bonus":v.wood_bonus,"housing_bonus":v.housing_bonus,"winter_penalty":v.winter_penalty})
}
fn profile(v: &DesignProfile) -> Value {
    json!({"name":v.name,"label":v.label,"food_volatility":v.food_volatility,"fuel_volatility":v.fuel_volatility,"logistics_drag":v.logistics_drag,"event_pressure":v.event_pressure,"social_pressure":v.social_pressure,"growth_pressure":v.growth_pressure})
}
fn result(v: &SettlementResult) -> Value {
    json!({"run":{"run_id":v.run.run_id,"adapter":v.run.adapter,"subject":v.run.subject,"seed_label":v.run.seed_label},"years":v.years.iter().map(|y|json!({"year":y.year,"population":y.population,"food":y.food,"wood":y.wood,"housing":y.housing,"deaths":y.deaths,"births":y.births,"shortage":y.shortage,"event":y.event,"stability":y.stability})).collect::<Vec<_>>(),"trace":{"actor_id":v.trace.actor_id,"role":v.trace.role,"actions":v.trace.actions,"blocked_turns":v.trace.blocked_turns},"metrics":v.metrics.iter().map(|m|json!({"name":m.name,"value":m.value})).collect::<Vec<_>>(),"report":{"subject":v.report.subject,"findings":v.report.findings.iter().map(|f|json!({"severity":f.severity,"code":f.code,"location":f.location,"message":f.message})).collect::<Vec<_>>()}})
}
fn summary(v: &BatchSummary) -> Value {
    json!({"runs":v.runs,"survival_rate":v.survival_rate,"average_final_population":v.average_final_population,"average_food":v.average_food,"collapse_rate":v.collapse_rate,"average_shortage_years":v.average_shortage_years,"average_stability":v.average_stability,"event_year_rate":v.event_year_rate})
}
fn comparison(v: &ComparisonReport) -> Value {
    json!({"subject":v.subject,"baseline_id":v.baseline_id,"candidate_id":v.candidate_id,"deltas":v.deltas.iter().map(|d|json!({"metric":d.metric,"baseline":d.baseline,"candidate":d.candidate,"direction":d.direction})).collect::<Vec<_>>()})
}
fn command(v: &MuddleCommand) -> Value {
    json!({"verb":v.verb,"target":v.target})
}
fn turn(v: &MuddleTurn) -> Value {
    json!({"room_id":v.room_id,"command":command(&v.command),"response":v.response})
}
fn session(v: &MuddleSession) -> Value {
    json!({"current_room":v.current_room,"transcript":v.transcript.iter().map(turn).collect::<Vec<_>>()})
}
fn save(v: &MuddleSessionSave) -> Value {
    json!({"current_room":v.current_room,"commands":v.commands,"host_checkpoint":v.host_checkpoint})
}
fn state(v: &original_host::BanishPilgrimLossMuddleState) -> Value {
    json!({"selected_choice":v.selected_choice,"manifest_ready":v.manifest_ready,"session_started":v.session_started,"route_scouted":v.route_scouted,"supplies_secured":v.supplies_secured,"loss_resolved":v.loss_resolved,"hearth_lit":v.hearth_lit,"closeout_ready":v.closeout_ready,"supplies":v.supplies,"continuity":v.continuity})
}
fn error(v: &MuddleError) -> Value {
    match v {
        MuddleError::InvalidStartRoom { room_id } => {
            json!({"variant":"InvalidStartRoom","room_id":room_id})
        }
        MuddleError::RoomNotFound { room_id } => {
            json!({"variant":"RoomNotFound","room_id":room_id})
        }
        MuddleError::MissingCommandTarget { room_id, verb } => {
            json!({"variant":"MissingCommandTarget","room_id":room_id,"verb":verb})
        }
        MuddleError::UnknownCommand {
            room_id,
            command: c,
        } => json!({"variant":"UnknownCommand","room_id":room_id,"command":command(c)}),
        MuddleError::InvalidSessionSave { message } => {
            json!({"variant":"InvalidSessionSave","message":message})
        }
        MuddleError::InvalidHostCheckpoint { message } => {
            json!({"variant":"InvalidHostCheckpoint","message":message})
        }
        MuddleError::ResumeRoomMismatch {
            expected_room,
            actual_room,
        } => {
            json!({"variant":"ResumeRoomMismatch","expected_room":expected_room,"actual_room":actual_room})
        }
    }
}
fn visual(v: &MuddleVisualNode) -> Value {
    json!({"id":v.id,"kind":format!("{:?}",v.kind),"label":v.label,"sprite":v.sprite.as_ref().map(|s|json!({"source":s.source,"alt":s.alt,"frame":s.frame,"animation":s.animation})),"text":v.text,"layer":v.layer,"x":v.x,"y":v.y,"width":v.width,"height":v.height,"children":v.children.iter().map(visual).collect::<Vec<_>>()})
}
fn control(v: &MuddleClientControl) -> Value {
    json!({"id":v.id,"kind":format!("{:?}",v.kind),"label":v.label,"text":v.text,"image":v.image.as_ref().map(|i|json!({"source":i.source,"alt":i.alt})),"command":v.command,"children":v.children.iter().map(control).collect::<Vec<_>>()})
}
fn snapshot(v: &MuddleClientSnapshot) -> Value {
    json!({"host":v.host,"description":v.description,"suggested_commands":v.suggested_commands,"room":v.room,"turns":v.turns,"room_card":v.room_card,"last_response":v.last_response,"panels":{"resources":v.panels.resources.iter().map(|r|json!({"label":r.label,"value":r.value})).collect::<Vec<_>>(),"inventory":v.panels.inventory.iter().map(|i|json!({"label":i.label,"detail":i.detail})).collect::<Vec<_>>(),"map":v.panels.map,"objectives":v.panels.objectives,"recent_log":v.panels.recent_log},"commands":v.commands.iter().map(|c|json!({"command":c.command,"description":c.description})).collect::<Vec<_>>(),"history":v.history.iter().map(|h|json!({"turn":h.turn,"room":h.room,"command":h.command,"response":h.response})).collect::<Vec<_>>(),"visual_nodes":v.visual_nodes.iter().map(visual).collect::<Vec<_>>(),"controls":v.controls.iter().map(control).collect::<Vec<_>>()})
}
fn surface(v: &original_host::BanishMuddleSurface) -> Value {
    json!({"host_name":v.host_name,"title":v.title,"start_room":v.start_room,"rooms":v.rooms.iter().map(|r|json!({"id":r.id,"title":r.title,"description":r.description,"exits":r.exits.iter().map(|e|json!({"command":e.command,"target_room":e.target_room,"label":e.label})).collect::<Vec<_>>()})).collect::<Vec<_>>(),"resources":v.resources.iter().map(|r|json!({"label":r.label,"value":r.value})).collect::<Vec<_>>(),"objectives":v.objectives.iter().map(|o|json!({"room_id":o.room_id,"text":o.text})).collect::<Vec<_>>(),"commands":v.commands.iter().map(|c|json!({"room_id":c.room_id,"command":c.command,"description":c.description})).collect::<Vec<_>>()})
}
fn info() -> MuddleClientInfo {
    MuddleClientInfo {
        host: "banish-pilgrim-loss".into(),
        description: "BANISH Pilgrim Loss: product-owned MUDDLE host.".into(),
        suggested_commands: String::new(),
    }
}
fn save_bounds(v: &MuddleSessionSave) -> bool {
    v.commands.len() <= MAX_COMMANDS && v.commands.iter().all(|c| c.len() <= 256)
}
fn state_bounds(v: &original_host::BanishPilgrimLossMuddleState) -> bool {
    i64::from(v.continuity).abs() <= 1_000_000
        && i64::from(v.supplies).abs() <= 1_000_000
        && v.selected_choice.as_ref().is_none_or(|c| c.len() <= 128)
}
fn native_resume_error(e: MuddleError, h: &original_host::BanishPilgrimLossMuddleHost) -> String {
    let value: Result<MuddleSession, MuddleError> = Err(e);
    let debug = format!("{:#?}", (&value, h.state()));
    report(
        json!({"result":{"Err":error(value.as_ref().unwrap_err())},"state":state(h.state())}),
        debug,
    )
}

#[wasm_bindgen]
pub fn evaluate(raw: &str) -> String {
    if raw.len() > MAX_REQUEST_BYTES {
        return refusal("RequestSize", "Request exceeds 262144 UTF-8 bytes");
    }
    let r: Request = match serde_json::from_str(raw) {
        Ok(r) => r,
        Err(e) => return refusal("Request", &e.to_string()),
    };
    let spec = match &r {
        Request::Single { seed, years, .. } => Some((seed, *years, 1, false)),
        Request::Batch {
            seed, years, runs, ..
        } => Some((seed, *years, *runs, false)),
        Request::Variant {
            seed, years, runs, ..
        }
        | Request::Profile {
            seed, years, runs, ..
        } => Some((seed, *years, *runs, true)),
        _ => None,
    };
    if let Some((seed, years, runs, compare)) = spec {
        if seed.len() > 128 {
            return refusal("SeedSize", "Seed exceeds 128 UTF-8 bytes");
        }
        if years > 20 || runs > 64 {
            return refusal(
                "WorkLimit",
                "Portable profile permits at most 20 years and 64 runs",
            );
        }
        if compare && runs < 24 {
            return refusal(
                "ComparisonRuns",
                "Native CLI comparisons use at least 24 runs; supply 24..64 explicitly",
            );
        }
    }
    match r {
        Request::Catalog {} => {
            let s = original_host::pilgrim_loss_muddle_surface();
            report(
                json!({"variants":VARIANTS.iter().map(variant).collect::<Vec<_>>(),"profiles":PROFILES.iter().map(profile).collect::<Vec<_>>(),"surface":surface(&s),"readiness_scope":LAUNCHER_READINESS_SCOPE}),
                format!("{:#?}", (VARIANTS, PROFILES, s, LAUNCHER_READINESS_SCOPE)),
            )
        }
        Request::Single {
            seed,
            years,
            variant: v,
            profile: p,
        } => {
            let (Some(v), Some(p)) = (find_variant(&v), find_profile(&p)) else {
                return refusal("Identity", "Unknown native variant or profile");
            };
            let value = simulate_settlement(&seed, years, v, p);
            let status = value.report.status();
            report(
                json!({"variant":variant(&v),"profile":profile(&p),"result":result(&value),"validation_status":status}),
                format!("{:#?}", (v, p, value)),
            )
        }
        Request::Batch {
            seed,
            years,
            runs,
            variant: v,
            profile: p,
        } => {
            let (Some(v), Some(p)) = (find_variant(&v), find_profile(&p)) else {
                return refusal("Identity", "Unknown native variant or profile");
            };
            let values = simulate_batch(&seed, runs as usize, years, v, p);
            let s = summarize_batch(&values);
            report(
                json!({"variant":variant(&v),"profile":profile(&p),"results":values.iter().map(result).collect::<Vec<_>>(),"summary":summary(&s),"validation_statuses":values.iter().map(|r|r.report.status()).collect::<Vec<_>>()}),
                format!("{:#?}", (v, p, values, s)),
            )
        }
        Request::Variant {
            seed,
            years,
            runs,
            variant: v,
            profile: p,
        } => {
            let (Some(v), Some(p)) = (find_variant(&v), find_profile(&p)) else {
                return refusal("Identity", "Unknown native variant or profile");
            };
            let base = summarize_batch(&simulate_batch(&seed, runs as usize, years, BASELINE, p));
            let values = simulate_batch(&seed, runs as usize, years, v, p);
            let s = summarize_batch(&values);
            let cmp = compare_to_baseline(&base, v.name, &s);
            report(
                json!({"variant":variant(&v),"profile":profile(&p),"results":values.iter().map(result).collect::<Vec<_>>(),"summary":summary(&s),"baseline_summary":summary(&base),"comparison":comparison(&cmp),"comparison_status":cmp.status(),"improved_count":cmp.improved_count(),"validation_statuses":values.iter().map(|r|r.report.status()).collect::<Vec<_>>()}),
                format!(
                    "{:#?}",
                    (
                        v,
                        p,
                        values,
                        s,
                        cmp.clone(),
                        cmp.status(),
                        cmp.improved_count()
                    )
                ),
            )
        }
        Request::Profile {
            seed,
            years,
            runs,
            profile: p,
        } => {
            let Some(p) = find_profile(&p) else {
                return refusal("Identity", "Unknown native profile");
            };
            let base = summarize_batch(&simulate_batch(
                &seed,
                runs as usize,
                years,
                BASELINE,
                EXILE_VILLAGE,
            ));
            let values = simulate_batch(&seed, runs as usize, years, BASELINE, p);
            let s = summarize_batch(&values);
            let cmp = compare_profile_to_baseline(&base, p.name, &s);
            report(
                json!({"variant":variant(&BASELINE),"profile":profile(&p),"results":values.iter().map(result).collect::<Vec<_>>(),"summary":summary(&s),"baseline_summary":summary(&base),"comparison":comparison(&cmp),"comparison_status":cmp.status(),"improved_count":cmp.improved_count(),"validation_statuses":values.iter().map(|r|r.report.status()).collect::<Vec<_>>()}),
                format!(
                    "{:#?}",
                    (
                        BASELINE,
                        p,
                        values,
                        s,
                        cmp.clone(),
                        cmp.status(),
                        cmp.improved_count()
                    )
                ),
            )
        }
        Request::Play { save: s, commands } => {
            if commands.len() > MAX_COMMANDS || commands.iter().any(|c| c.len() > 256) {
                return refusal(
                    "Commands",
                    "At most 128 commands, each at most 256 UTF-8 bytes",
                );
            }
            let mut h = original_host::pilgrim_loss_muddle_host();
            let mut sess = if let Some(raw) = s {
                if raw.len() > MAX_SAVE_BYTES {
                    return refusal("SaveSize", "Save exceeds 65536 UTF-8 bytes");
                }
                let s = match MuddleSessionSave::decode(&raw) {
                    Ok(v) => v,
                    Err(e) => return native_resume_error(e, &h),
                };
                if !save_bounds(&s) || s.commands.len() + commands.len() > MAX_COMMANDS {
                    return refusal(
                        "Commands",
                        "Combined saved and new commands exceed the portable profile",
                    );
                }
                match MuddleSession::resume_for_host(&mut h, &s) {
                    Ok(v) => v,
                    Err(e) => return native_resume_error(e, &h),
                }
            } else {
                match MuddleSession::for_host(&h) {
                    Ok(v) => v,
                    Err(e) => return native_resume_error(e, &h),
                }
            };
            if !state_bounds(h.state()) {
                return refusal("CheckpointBounds","Checkpoint counters must be within +/-1000000 and selected choice at most 128 UTF-8 bytes; native syntax acceptance does not establish history authenticity");
            }
            let mut outcome = None;
            for raw in commands {
                let value = sess.play_turn(&mut h, MuddleCommand::parse(&raw)).cloned();
                let failed = value.is_err();
                outcome = Some(value);
                if failed {
                    break;
                }
            }
            let saved = sess.save_for_host(&h);
            let encoded = saved.encode();
            let last = sess
                .transcript
                .last()
                .map(|t| t.response.as_str())
                .unwrap_or("");
            let view = sess.client_snapshot(&h, info(), last);
            let debug = format!(
                "{:#?}",
                (&outcome, &sess, h.state(), &saved, &encoded, &view)
            );
            let out = outcome.as_ref().map(|v| match v {
                Ok(t) => json!({"Ok":turn(t)}),
                Err(e) => json!({"Err":error(e)}),
            });
            report(
                json!({"outcome":out,"session":session(&sess),"state":state(h.state()),"save":save(&saved),"save_text":encoded,"snapshot":snapshot(&view)}),
                debug,
            )
        }
        Request::Resume { save: raw } => {
            if raw.len() > MAX_SAVE_BYTES {
                return refusal("SaveSize", "Save exceeds 65536 UTF-8 bytes");
            }
            let mut h = original_host::pilgrim_loss_muddle_host();
            let saved = match MuddleSessionSave::decode(&raw) {
                Ok(v) => v,
                Err(e) => return native_resume_error(e, &h),
            };
            if !save_bounds(&saved) {
                return refusal("Commands", "Saved commands exceed the portable profile");
            }
            let value = MuddleSession::resume_for_host(&mut h, &saved);
            if !state_bounds(h.state()) {
                return refusal(
                    "CheckpointBounds",
                    "Checkpoint exceeds portable counter/choice bounds",
                );
            }
            report(
                json!({"result":match &value{Ok(v)=>json!({"Ok":session(v)}),Err(e)=>json!({"Err":error(e)})},"state":state(h.state())}),
                format!("{:#?}", (&value, h.state())),
            )
        }
    }
}
