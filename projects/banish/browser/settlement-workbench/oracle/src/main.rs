// Independent original-source typed oracle. No adapter, JSON or WASM dependency.
#[path = "../../../../src/types.rs"]
mod types;
pub(crate) use types::*;
#[path = "../../../../src/constants.rs"]
mod constants;
pub(crate) use constants::*;
#[path = "../../../../src/support/sim.rs"]
mod sim;
pub(crate) use sim::*;
#[path = "../../../../src/support/report.rs"]
mod report;
pub(crate) use report::*;
#[path = "../../../../src/support/misc.rs"]
mod misc;
pub(crate) use misc::*;
#[path = "../../../../src/support/io.rs"]
mod io;
pub(crate) use io::*;
#[path = "../../../../src/lib.rs"]
mod original_host;

use muddle_core::{MuddleCommand, MuddleSession};
macro_rules! emit {
    ($label:expr,$value:expr) => {{
        let t = format!("{:#?}", $value);
        println!("{} {}", $label, t.len());
        println!("{}", t);
    }};
}
fn main() {
    emit!(
        "catalog",
        (
            VARIANTS,
            PROFILES,
            original_host::pilgrim_loss_muddle_surface(),
            LAUNCHER_READINESS_SCOPE
        )
    );
    for (s, seed) in ["first-winter-smoke", "design-desk", "", "é/冬"]
        .iter()
        .enumerate()
    {
        for (v, variant) in VARIANTS.iter().enumerate() {
            for (p, profile) in PROFILES.iter().enumerate() {
                for years in [0, 1, 5, 20] {
                    emit!(
                        format!("single|{s}|{v}|{p}|{years}"),
                        (
                            *variant,
                            *profile,
                            simulate_settlement(seed, years, *variant, *profile)
                        )
                    );
                }
            }
        }
    }
    for runs in [0, 1, 24, 64] {
        let results = simulate_batch("first-winter-smoke", runs, 5, BASELINE, EXILE_VILLAGE);
        let summary = summarize_batch(&results);
        emit!(
            format!("batch|{runs}"),
            (BASELINE, EXILE_VILLAGE, results, summary)
        );
    }
    for profile in PROFILES {
        let base = summarize_batch(&simulate_batch(
            "first-winter-smoke",
            24,
            5,
            BASELINE,
            *profile,
        ));
        for variant in VARIANTS {
            let results = simulate_batch("first-winter-smoke", 24, 5, *variant, *profile);
            let summary = summarize_batch(&results);
            let cmp = compare_to_baseline(&base, variant.name, &summary);
            emit!(
                format!("variant|{}|{}", profile.name, variant.name),
                (
                    *variant,
                    *profile,
                    results,
                    summary,
                    cmp.clone(),
                    cmp.status(),
                    cmp.improved_count()
                )
            );
        }
    }
    let base = summarize_batch(&simulate_batch(
        "first-winter-smoke",
        24,
        5,
        BASELINE,
        EXILE_VILLAGE,
    ));
    for profile in PROFILES {
        let results = simulate_batch("first-winter-smoke", 24, 5, BASELINE, *profile);
        let summary = summarize_batch(&results);
        let cmp = compare_profile_to_baseline(&base, profile.name, &summary);
        emit!(
            format!("profile|{}", profile.name),
            (
                BASELINE,
                *profile,
                results,
                summary,
                cmp.clone(),
                cmp.status(),
                cmp.improved_count()
            )
        );
    }
    let arc = [
        "choose resume",
        "inspect manifest",
        "pack memory",
        "go trail",
        "scout route",
        "ration supplies",
        "go crossing",
        "resolve loss",
        "go camp",
        "light hearth",
        "closeout",
    ];
    let mut host = original_host::pilgrim_loss_muddle_host();
    let mut session = MuddleSession::for_host(&host).unwrap();
    emit!(
        "play|0",
        (
            Option::<Result<muddle_core::MuddleTurn, muddle_core::MuddleError>>::None,
            &session,
            host.state(),
            session.save_for_host(&host),
            session.save_for_host(&host).encode(),
            session.client_snapshot(
                &host,
                muddle_core::MuddleClientInfo {
                    host: "banish-pilgrim-loss".into(),
                    description: "BANISH Pilgrim Loss: product-owned MUDDLE host.".into(),
                    suggested_commands: String::new()
                },
                ""
            )
        )
    );
    for (i, command) in arc.iter().enumerate() {
        let outcome = session
            .play_turn(&mut host, MuddleCommand::parse(command))
            .cloned();
        let last = session
            .transcript
            .last()
            .map(|t| t.response.as_str())
            .unwrap_or("");
        emit!(
            format!("play|{}", i + 1),
            (
                Some(&outcome),
                &session,
                host.state(),
                session.save_for_host(&host),
                session.save_for_host(&host).encode(),
                session.client_snapshot(
                    &host,
                    muddle_core::MuddleClientInfo {
                        host: "banish-pilgrim-loss".into(),
                        description: "BANISH Pilgrim Loss: product-owned MUDDLE host.".into(),
                        suggested_commands: String::new()
                    },
                    last
                )
            )
        );
    }
    let save = session.save_for_host(&host);
    let mut restored = original_host::pilgrim_loss_muddle_host();
    let resumed = MuddleSession::resume_for_host(&mut restored, &save);
    emit!("resume", (&resumed, restored.state()));
}
