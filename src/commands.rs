//! Split from main.rs (ROUTE-style layout).
#![allow(unused_imports, dead_code, unused_variables)]
use crate::*;
use rally_core::{
    percent_of, ActorTrace, ComparisonDelta, ComparisonReport, RunSeed, SimulationMetric,
    SimulationRun, ValidationFinding, ValidationReport,
};
use std::env;
use std::path::{Path, PathBuf};
use std::fs;

pub(crate) fn run_household_cli(seed: &str, runs: usize) {
    let seasons = option_value("--seasons")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(8);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_household_batch(&simulate_household_batch(
            seed,
            runs,
            seasons,
            HOUSEHOLD_BASELINE,
        ));
        println!("BANISH simulator: Household Stability policy comparison");
        println!("seed: {seed}");
        println!("seasons: {seasons}");
        println!("runs_per_policy: {runs}");
        for policy in HOUSEHOLD_POLICIES {
            let summary =
                summarize_household_batch(&simulate_household_batch(seed, runs, seasons, *policy));
            let comparison = compare_household_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_trust={:.1} avg_morale={:.1} unrest_rate={:.1}% fracture_rate={:.1}% avg_productivity={:.1}",
                policy.name,
                status,
                improved,
                summary.average_trust,
                summary.average_morale,
                summary.unrest_rate,
                summary.fracture_rate,
                summary.average_productivity
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_household_policy)
        .unwrap_or(HOUSEHOLD_BASELINE);
    if runs > 1 {
        let summary =
            summarize_household_batch(&simulate_household_batch(seed, runs, seasons, policy));
        println!("BANISH simulator: Household Stability batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("seasons: {seasons}");
        println!("runs: {}", summary.runs);
        println!("average_trust: {:.1}", summary.average_trust);
        println!("average_morale: {:.1}", summary.average_morale);
        println!("unrest_rate: {:.1}%", summary.unrest_rate);
        println!("fracture_rate: {:.1}%", summary.fracture_rate);
        println!("average_productivity: {:.1}", summary.average_productivity);
        return;
    }

    let result = simulate_household(seed, seasons, policy);
    println!("BANISH simulator: Household Stability");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("seasons: {}", result.seasons);
    println!("unrest_events: {}", result.unrest_events);
    println!("productivity: {}", result.productivity);
    println!("planner_actions: {}", result.trace.actions);
    for household in &result.households {
        println!(
            "{} class={} trust={} morale={} food_security={} labor={}",
            household.id,
            household.class,
            household.trust,
            household.morale,
            household.food_security,
            household.labor
        );
    }
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_logistics_cli(seed: &str, runs: usize) {
    let days = option_value("--days")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(30);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_logistics_batch(&simulate_logistics_batch(
            seed,
            runs,
            days,
            LOGISTICS_BASELINE,
        ));
        println!("BANISH simulator: Logistics Flow policy comparison");
        println!("seed: {seed}");
        println!("days: {days}");
        println!("runs_per_policy: {runs}");
        for policy in LOGISTICS_POLICIES {
            let summary =
                summarize_logistics_batch(&simulate_logistics_batch(seed, runs, days, *policy));
            let comparison = compare_logistics_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} delivery_rate={:.1}% bottleneck_rate={:.1}% avg_spoilage={:.1} service_failure_rate={:.1}% avg_maintenance_debt={:.1}",
                policy.name,
                status,
                improved,
                summary.delivery_rate,
                summary.bottleneck_rate,
                summary.average_spoilage,
                summary.service_failure_rate,
                summary.average_maintenance_debt
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_logistics_policy)
        .unwrap_or(LOGISTICS_BASELINE);
    if runs > 1 {
        let summary =
            summarize_logistics_batch(&simulate_logistics_batch(seed, runs, days, policy));
        println!("BANISH simulator: Logistics Flow batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("days: {days}");
        println!("runs: {}", summary.runs);
        println!("delivery_rate: {:.1}%", summary.delivery_rate);
        println!("bottleneck_rate: {:.1}%", summary.bottleneck_rate);
        println!("average_spoilage: {:.1}", summary.average_spoilage);
        println!("service_failure_rate: {:.1}%", summary.service_failure_rate);
        println!(
            "average_maintenance_debt: {:.1}",
            summary.average_maintenance_debt
        );
        return;
    }

    let result = simulate_logistics(seed, days, policy);
    println!("BANISH simulator: Logistics Flow");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("days: {}", result.days);
    println!("delivered: {}", result.delivered);
    println!("demand: {}", result.demand);
    println!("spoilage: {}", result.spoilage);
    println!("bottlenecks: {}", result.bottlenecks);
    println!("service_failures: {}", result.service_failures);
    println!("maintenance_debt: {}", result.maintenance_debt);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_storm_cli(seed: &str, runs: usize) {
    let cycles = option_value("--cycles")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(5);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline =
            summarize_storm_batch(&simulate_storm_batch(seed, runs, cycles, STORM_BASELINE));
        println!("BANISH simulator: Storm Cycle policy comparison");
        println!("seed: {seed}");
        println!("cycles: {cycles}");
        println!("runs_per_policy: {runs}");
        for policy in STORM_POLICIES {
            let summary = summarize_storm_batch(&simulate_storm_batch(seed, runs, cycles, *policy));
            let comparison = compare_storm_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} completion_rate={:.1}% abandonment_rate={:.1}% avg_carryover={:.1} avg_reputation={:.1} avg_impatience={:.1}",
                policy.name,
                status,
                improved,
                summary.completion_rate,
                summary.abandonment_rate,
                summary.average_carryover,
                summary.average_reputation,
                summary.average_impatience
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_storm_policy)
        .unwrap_or(STORM_BASELINE);
    if runs > 1 {
        let summary = summarize_storm_batch(&simulate_storm_batch(seed, runs, cycles, policy));
        println!("BANISH simulator: Storm Cycle batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("cycles: {cycles}");
        println!("runs: {}", summary.runs);
        println!("completion_rate: {:.1}%", summary.completion_rate);
        println!("abandonment_rate: {:.1}%", summary.abandonment_rate);
        println!("average_carryover: {:.1}", summary.average_carryover);
        println!("average_reputation: {:.1}", summary.average_reputation);
        println!("average_impatience: {:.1}", summary.average_impatience);
        return;
    }

    let result = simulate_storm(seed, cycles, policy);
    println!("BANISH simulator: Storm Cycle");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("cycles: {}", result.cycles);
    println!("settlements_completed: {}", result.settlements_completed);
    println!("settlements_abandoned: {}", result.settlements_abandoned);
    println!("carryover: {}", result.carryover);
    println!("reputation: {}", result.reputation);
    println!("impatience: {}", result.impatience);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_story_cli(seed: &str, runs: usize) {
    let chapters = option_value("--chapters")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(8);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline =
            summarize_story_batch(&simulate_story_batch(seed, runs, chapters, STORY_BASELINE));
        println!("BANISH simulator: Story Colony policy comparison");
        println!("seed: {seed}");
        println!("chapters: {chapters}");
        println!("runs_per_policy: {runs}");
        for policy in STORY_POLICIES {
            let summary =
                summarize_story_batch(&simulate_story_batch(seed, runs, chapters, *policy));
            let comparison = compare_story_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_memorable_events={:.1} harm_rate={:.1}% avg_bond={:.1} avg_stress={:.1} avg_continuity={:.1}",
                policy.name,
                status,
                improved,
                summary.average_memorable_events,
                summary.harm_rate,
                summary.average_bond,
                summary.average_stress,
                summary.average_continuity
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_story_policy)
        .unwrap_or(STORY_BASELINE);
    if runs > 1 {
        let summary = summarize_story_batch(&simulate_story_batch(seed, runs, chapters, policy));
        println!("BANISH simulator: Story Colony batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("chapters: {chapters}");
        println!("runs: {}", summary.runs);
        println!(
            "average_memorable_events: {:.1}",
            summary.average_memorable_events
        );
        println!("harm_rate: {:.1}%", summary.harm_rate);
        println!("average_bond: {:.1}", summary.average_bond);
        println!("average_stress: {:.1}", summary.average_stress);
        println!("average_continuity: {:.1}", summary.average_continuity);
        return;
    }

    let result = simulate_story(seed, chapters, policy);
    println!("BANISH simulator: Story Colony");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("chapters: {}", result.chapters);
    println!("memorable_events: {}", result.memorable_events);
    println!("harm_events: {}", result.harm_events);
    println!("continuity: {}", result.continuity);
    println!("planner_actions: {}", result.trace.actions);
    for colonist in &result.colonists {
        println!(
            "{} role={} bond={} stress={} scars={} memories={}",
            colonist.id,
            colonist.role,
            colonist.bond,
            colonist.stress,
            colonist.scars,
            colonist.memories
        );
    }
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_prototype_cli(seed: &str, runs: usize) {
    let runs = runs.max(24);
    let scores = score_prototypes(seed, runs);
    println!("BANISH simulator: Prototype selector");
    println!("seed: {seed}");
    println!("runs_per_signal: {runs}");
    for (rank, score) in scores.iter().enumerate() {
        println!(
            "rank:{} design=\"{}\" score={:.1} strongest_stream={} signal_policy={}",
            rank + 1,
            score.name,
            score.score,
            score.strongest_stream,
            score.signal_policy
        );
    }
}

pub(crate) fn run_pilgrim_cli(seed: &str, runs: usize) {
    let migrations = option_value("--migrations")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(6);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_pilgrim_batch(&simulate_pilgrim_batch(
            seed,
            runs,
            migrations,
            PILGRIM_BASELINE,
        ));
        println!("BANISH prototype: Pilgrim Engine policy comparison");
        println!("seed: {seed}");
        println!("migrations: {migrations}");
        println!("runs_per_policy: {runs}");
        for policy in PILGRIM_POLICIES {
            let summary =
                summarize_pilgrim_batch(&simulate_pilgrim_batch(seed, runs, migrations, *policy));
            let comparison = compare_pilgrim_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_identity={:.1} avg_cargo={:.1} avg_strain={:.1} abandonment_rate={:.1}% permanence_rate={:.1}%",
                policy.name,
                status,
                improved,
                summary.average_identity,
                summary.average_cargo,
                summary.average_strain,
                summary.abandonment_rate,
                summary.permanence_rate
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_pilgrim_policy)
        .unwrap_or(PILGRIM_BASELINE);
    if runs > 1 {
        let summary =
            summarize_pilgrim_batch(&simulate_pilgrim_batch(seed, runs, migrations, policy));
        println!("BANISH prototype: Pilgrim Engine batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("migrations: {migrations}");
        println!("runs: {}", summary.runs);
        println!("average_identity: {:.1}", summary.average_identity);
        println!("average_cargo: {:.1}", summary.average_cargo);
        println!("average_strain: {:.1}", summary.average_strain);
        println!("abandonment_rate: {:.1}%", summary.abandonment_rate);
        println!("permanence_rate: {:.1}%", summary.permanence_rate);
        return;
    }

    let result = simulate_pilgrim(seed, migrations, policy);
    println!("BANISH prototype: Pilgrim Engine");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("migrations: {}", result.migrations);
    println!("packed: {}", result.packed);
    println!("permanent: {}", result.permanent);
    println!("abandoned: {}", result.abandoned);
    println!("identity: {}", result.identity);
    println!("cargo: {}", result.cargo);
    println!("strain: {}", result.strain);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_market_cli(seed: &str, runs: usize) {
    let seasons = option_value("--seasons")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(8);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline =
            summarize_market_batch(&simulate_market_batch(seed, runs, seasons, MARKET_BASELINE));
        println!("BANISH prototype: The Last Market Day policy comparison");
        println!("seed: {seed}");
        println!("seasons: {seasons}");
        println!("runs_per_policy: {runs}");
        for policy in MARKET_POLICIES {
            let summary =
                summarize_market_batch(&simulate_market_batch(seed, runs, seasons, *policy));
            let comparison = compare_market_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} service_rate={:.1}% hidden_shortage_rate={:.1}% avg_rumors={:.1} avg_hoarding={:.1} avg_trust={:.1}",
                policy.name,
                status,
                improved,
                summary.service_rate,
                summary.hidden_shortage_rate,
                summary.average_rumors,
                summary.average_hoarding,
                summary.average_trust
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_market_policy)
        .unwrap_or(MARKET_BASELINE);
    if runs > 1 {
        let summary = summarize_market_batch(&simulate_market_batch(seed, runs, seasons, policy));
        println!("BANISH prototype: The Last Market Day batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("seasons: {seasons}");
        println!("runs: {}", summary.runs);
        println!("service_rate: {:.1}%", summary.service_rate);
        println!("hidden_shortage_rate: {:.1}%", summary.hidden_shortage_rate);
        println!("average_rumors: {:.1}", summary.average_rumors);
        println!("average_hoarding: {:.1}", summary.average_hoarding);
        println!("average_trust: {:.1}", summary.average_trust);
        return;
    }

    let result = simulate_market(seed, seasons, policy);
    println!("BANISH prototype: The Last Market Day");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("seasons: {}", result.seasons);
    println!("served_households: {}", result.served_households);
    println!("demanded_households: {}", result.demanded_households);
    println!("hidden_shortages: {}", result.hidden_shortages);
    println!("rumors: {}", result.rumors);
    println!("hoarding: {}", result.hoarding);
    println!("trust: {}", result.trust);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_granary_cli(seed: &str, runs: usize) {
    let seasons = option_value("--seasons")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(8);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_granary_batch(&simulate_granary_batch(
            seed,
            runs,
            seasons,
            GRANARY_BASELINE,
        ));
        println!("BANISH prototype: The Common Granary policy comparison");
        println!("seed: {seed}");
        println!("seasons: {seasons}");
        println!("runs_per_policy: {runs}");
        for policy in GRANARY_POLICIES {
            let summary =
                summarize_granary_batch(&simulate_granary_batch(seed, runs, seasons, *policy));
            let comparison = compare_granary_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_store={:.1} avg_trust={:.1} contribution_rate={:.1}% avg_withdrawal={:.1} avg_free_riding={:.1} avg_spoilage={:.1}",
                policy.name,
                status,
                improved,
                summary.average_shared_store,
                summary.average_trust,
                summary.contribution_rate,
                summary.average_withdrawal_pressure,
                summary.average_free_riding,
                summary.average_spoilage
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_granary_policy)
        .unwrap_or(GRANARY_BASELINE);
    if runs > 1 {
        let summary = summarize_granary_batch(&simulate_granary_batch(seed, runs, seasons, policy));
        println!("BANISH prototype: The Common Granary batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("seasons: {seasons}");
        println!("runs: {}", summary.runs);
        println!("average_shared_store: {:.1}", summary.average_shared_store);
        println!("average_trust: {:.1}", summary.average_trust);
        println!("contribution_rate: {:.1}%", summary.contribution_rate);
        println!(
            "average_withdrawal_pressure: {:.1}",
            summary.average_withdrawal_pressure
        );
        println!("average_free_riding: {:.1}", summary.average_free_riding);
        println!("average_spoilage: {:.1}", summary.average_spoilage);
        return;
    }

    let result = simulate_granary(seed, seasons, policy);
    println!("BANISH prototype: The Common Granary");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("seasons: {}", result.seasons);
    println!("shared_store: {}", result.shared_store);
    println!("hamlet_trust: {}", result.hamlet_trust);
    println!("contribution_rate: {:.1}%", result.contribution_rate);
    println!("withdrawal_pressure: {}", result.withdrawal_pressure);
    println!("free_riding: {}", result.free_riding);
    println!("spoilage: {}", result.spoilage);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_legible_loss_cli(seed: &str, runs: usize) {
    let runs = runs.max(24);
    let summary = summarize_legible_loss_batch(&simulate_legible_loss_batch(seed, runs));
    println!("BANISH prototype thesis: Legible Loss");
    println!("seed: {seed}");
    println!("runs: {}", summary.runs);
    println!("packed: {:.1}", summary.packed);
    println!("shared: {:.1}", summary.shared);
    println!("revealed: {:.1}", summary.revealed);
    println!("wasted: {:.1}", summary.wasted);
    println!("remembered: {:.1}", summary.remembered);
    println!("legibility_score: {:.1}", summary.legibility_score);

    if runs == 1 {
        let result = simulate_legible_loss(seed);
        println!("status: {}", result.report.status());
        println!("run_id: {}", result.run.run_id);
        println!("planner_actions: {}", result.trace.actions);
        for metric in &result.metrics {
            println!("metric:{}={:.2}", metric.name, metric.value);
        }
        for finding in &result.report.findings {
            println!("{}:{}: {}", finding.severity, finding.code, finding.message);
        }
    }
}

pub(crate) fn run_pilgrim_loss_cli(seed: &str, runs: usize) {
    let runs = runs.max(12);
    if has_flag("--compare-policies") {
        let baseline = summarize_pilgrim_loss_batch(&simulate_pilgrim_loss_batch(
            seed,
            runs,
            PILGRIM_LOSS_BASELINE,
        ));
        println!("BANISH playable spine: Pilgrim Loss policy comparison");
        println!("seed: {seed}");
        println!("runs_per_policy: {runs}");
        for policy in PILGRIM_LOSS_POLICIES {
            let summary =
                summarize_pilgrim_loss_batch(&simulate_pilgrim_loss_batch(seed, runs, *policy));
            let comparison = compare_pilgrim_loss_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} movement={:.1} continuity={:.1} legibility={:.1} abandonment_pressure={:.1} spine_score={:.1}",
                policy.name,
                status,
                improved,
                summary.movement_identity,
                summary.campaign_continuity,
                summary.loss_legibility,
                summary.abandonment_pressure,
                summary.spine_score
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_pilgrim_loss_policy)
        .unwrap_or_else(|| find_pilgrim_loss_policy("pilgrim-loss").unwrap());
    let summary = summarize_pilgrim_loss_batch(&simulate_pilgrim_loss_batch(seed, runs, policy));
    println!("BANISH playable spine: Pilgrim Loss");
    println!("seed: {seed}");
    println!("policy: {}", policy.name);
    println!("runs: {}", summary.runs);
    println!("movement_identity: {:.1}", summary.movement_identity);
    println!("campaign_continuity: {:.1}", summary.campaign_continuity);
    println!("loss_legibility: {:.1}", summary.loss_legibility);
    println!("abandonment_pressure: {:.1}", summary.abandonment_pressure);
    println!("spine_score: {:.1}", summary.spine_score);

    if runs == 1 {
        let result = simulate_pilgrim_loss(seed, policy);
        println!("status: {}", result.report.status());
        println!("run_id: {}", result.run.run_id);
        println!("planner_actions: {}", result.trace.actions);
        for metric in &result.metrics {
            println!("metric:{}={:.2}", metric.name, metric.value);
        }
        for finding in &result.report.findings {
            println!("{}:{}: {}", finding.severity, finding.code, finding.message);
        }
    }
}

pub(crate) fn run_playable_slice_cli(seed: &str) {
    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_pilgrim_loss_policy)
        .unwrap_or_else(|| find_pilgrim_loss_policy("pilgrim-loss").unwrap());
    if has_flag("--launcher-command-receipt") || has_flag("--launcher-launch-receipt") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let choice = option_value("--choice").unwrap_or_else(|| "start".to_string());
        let receipt = receipt_campaign_launcher_command(seed, policy, &priority, &choice);
        println!("BANISH playable vertical slice: campaign launcher command receipt");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_command_receipt(&receipt);
        return;
    }

    if has_flag("--launcher-player-choice") || has_flag("--launcher-choice-packet") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let choice = option_value("--choice").unwrap_or_else(|| "start".to_string());
        let packet = build_campaign_launcher_player_choice_packet(seed, policy, &priority, &choice);
        println!("BANISH playable vertical slice: campaign launcher player choice packet");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_player_choice_packet(&packet);
        return;
    }

    if has_flag("--launcher-ui-screen") || has_flag("--launcher-screen-summary") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let screen = build_campaign_launcher_ui_screen_summary(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher UI screen summary");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_ui_screen_summary(&screen);
        return;
    }

    if has_flag("--launcher-ui-render-packet") || has_flag("--launcher-render-packet") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let packet = build_campaign_launcher_ui_render_packet(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher UI render packet");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_ui_render_packet(&packet);
        return;
    }

    if has_flag("--launcher-adoption-packet") || has_flag("--launcher-card-adoption") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let packet = build_campaign_launcher_adoption_packet(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher adoption packet");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_adoption_packet(&packet);
        return;
    }

    if has_flag("--launcher-card-export-receipt") || has_flag("--launcher-card-receipt") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let receipt = receipt_campaign_launcher_card_export(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher card export receipt");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_card_export_receipt(&receipt);
        return;
    }

    if has_flag("--launcher-card-export") || has_flag("--launcher-ui-card-export") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let export = export_campaign_launcher_cards(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher card export");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_card_export(&export);
        return;
    }

    if has_flag("--launcher-card-compare") || has_flag("--launcher-card-comparison") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let comparison = compare_campaign_launcher_cards(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher card comparison");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_card_comparison(&comparison);
        return;
    }

    if has_flag("--launcher-start") || has_flag("--launcher-start-card") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let card = build_campaign_launcher_start_card(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher start card");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_start_card(&card);
        return;
    }

    if has_flag("--launcher-ui") || has_flag("--launcher-ui-summary") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let summary = build_campaign_launcher_ui_summary(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher UI summary");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_ui_summary(&summary);
        return;
    }

    if has_flag("--launcher-handoff") || has_flag("--launcher-handoff-packet") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let packet = build_campaign_launcher_handoff_packet(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher handoff packet");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_handoff_packet(&packet);
        return;
    }

    if has_flag("--launcher-closeout") || has_flag("--launcher-closeout-summary") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let closeout = build_campaign_launcher_closeout(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher closeout");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_closeout(&closeout);
        return;
    }

    if has_flag("--launcher-receipt") || has_flag("--launcher-restore-receipt") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let receipt = build_campaign_launcher_restore_receipt(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher restore receipt");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_restore_receipt(&receipt);
        return;
    }

    if has_flag("--launcher-restore") || has_flag("--launcher-restore-checklist") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let checklist = build_campaign_launcher_restore_checklist(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher restore checklist");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_restore_checklist(&checklist);
        return;
    }

    if has_flag("--launcher-manifest") || has_flag("--launcher-save-manifest") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let manifest = build_campaign_launcher_manifest(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher manifest");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_manifest(&manifest);
        return;
    }

    if has_flag("--launcher-telemetry") || has_flag("--launcher-session-telemetry") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let telemetry = export_campaign_launcher_telemetry(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher telemetry");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_telemetry(&telemetry);
        return;
    }

    if has_flag("--launcher-report") || has_flag("--launcher-session-report") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let report = report_campaign_launcher_session(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher report");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_report(&report);
        return;
    }

    if has_flag("--launcher-resume") || has_flag("--launcher-session-resume") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let resume = resume_campaign_launcher_session(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher resume");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_resume(&resume);
        return;
    }

    if has_flag("--launcher-session") || has_flag("--launcher-session-summary") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let session = summarize_campaign_launcher_session(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher session");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_session(&session);
        return;
    }

    if has_flag("--launcher-confirm") || has_flag("--confirm-launcher-action") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let confirmation = confirm_campaign_launcher_action(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher confirmation");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_confirmation(&confirmation);
        return;
    }

    if has_flag("--launcher-action") || has_flag("--first-action") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let action = build_campaign_launcher_action(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign launcher action");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_launcher_action(&action);
        return;
    }

    if has_flag("--preview-checklist-export") || has_flag("--checklist-export") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let export = export_campaign_preview_checklist(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign checklist export");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_checklist_export(&export);
        return;
    }

    if has_flag("--preview-checklist") || has_flag("--campaign-checklist") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let checklist = build_campaign_preview_checklist(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign preview checklist");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_preview_checklist(&checklist);
        return;
    }

    if has_flag("--preview-campaign-replay") || has_flag("--replay-preview") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let preview = preview_campaign_replay(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign replay preview");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_replay_preview(&preview);
        return;
    }

    if has_flag("--recommend-campaign-preset") || has_flag("--recommend-preset") {
        let priority = option_value("--priority").unwrap_or_else(|| "continuity".to_string());
        let recommendation = recommend_campaign_preset(seed, policy, &priority);
        println!("BANISH playable vertical slice: campaign preset recommendation");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_preset_recommendation(&recommendation);
        return;
    }

    if has_flag("--compare-campaign-presets") || has_flag("--compare-presets") {
        let comparison = compare_campaign_presets(seed, policy);
        println!("BANISH playable vertical slice: campaign preset comparison");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_preset_comparison(&comparison);
        return;
    }

    if has_flag("--campaign-replay") {
        let goals = option_value("--goals");
        let preset = option_value("--campaign-preset").or_else(|| option_value("--preset"));
        let contract =
            simulate_campaign_replay_contract(seed, policy, goals.as_deref(), preset.as_deref());
        println!("BANISH playable vertical slice: campaign replay contract");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_replay_contract(&contract);
        return;
    }

    if has_flag("--campaign-log") {
        let goals = option_value("--goals");
        let preset = option_value("--campaign-preset").or_else(|| option_value("--preset"));
        let log = simulate_campaign_log(seed, policy, goals.as_deref(), preset.as_deref());
        println!("BANISH playable vertical slice: campaign log");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_log(seed, &log);
        return;
    }

    if has_flag("--campaign-summary") {
        let goal = option_value("--goal").unwrap_or_else(|| "readiness".to_string());
        let summary = simulate_campaign_summary(seed, policy, &goal);
        println!("BANISH playable vertical slice: campaign summary");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_summary(seed, &summary);
        return;
    }

    if has_flag("--campaign-handoff") {
        let goal = option_value("--goal").unwrap_or_else(|| "readiness".to_string());
        let handoff = simulate_campaign_handoff(seed, policy, &goal);
        println!("BANISH playable vertical slice: campaign handoff");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_campaign_handoff(seed, &handoff);
        return;
    }

    if has_flag("--recommend-plan") {
        let goal = option_value("--goal").unwrap_or_else(|| "readiness".to_string());
        let recommendation = recommend_playable_plan(seed, policy, &goal);
        println!("BANISH playable vertical slice: plan recommendation");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_playable_recommendation(seed, &recommendation);
        return;
    }

    if has_flag("--compare-plans") {
        let baseline_plan = option_value("--baseline-plan")
            .as_deref()
            .and_then(find_playable_plan)
            .unwrap_or(BALANCED_PLAYABLE_PLAN);
        let candidate_plan = option_value("--candidate-plan")
            .as_deref()
            .and_then(find_playable_plan)
            .unwrap_or_else(|| find_playable_plan("memory-pilgrimage").unwrap());
        let comparison = compare_playable_plans(seed, policy, baseline_plan, candidate_plan);

        println!("BANISH playable vertical slice: plan comparison");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        print_playable_plan_summary("baseline", baseline_plan, &comparison.baseline);
        print_playable_plan_summary("candidate", candidate_plan, &comparison.candidate);
        println!("status: {}", comparison.report.status());
        println!(
            "improved: {}/{}",
            comparison.report.improved_count(),
            comparison.report.deltas.len()
        );
        print_plan_delta(
            "playable_readiness",
            comparison.baseline.playable_readiness,
            comparison.candidate.playable_readiness,
        );
        print_plan_delta(
            "memory",
            comparison.baseline.memory as f64,
            comparison.candidate.memory as f64,
        );
        print_plan_delta(
            "carryover",
            comparison.baseline.carryover as f64,
            comparison.candidate.carryover as f64,
        );
        print_plan_delta(
            "visible_loss_severity",
            comparison.baseline.visible_loss_severity,
            comparison.candidate.visible_loss_severity,
        );
        print_plan_delta(
            "abandoned_structures",
            comparison.baseline.abandoned_structures as f64,
            comparison.candidate.abandoned_structures as f64,
        );
        let goal = option_value("--goal").unwrap_or_else(|| "readiness".to_string());
        let recommendation = recommend_playable_plan(seed, policy, &goal);
        print_playable_recommendation(seed, &recommendation);
        return;
    }

    let pack_choice = option_value("--pack")
        .as_deref()
        .and_then(find_playable_pack_choice)
        .unwrap_or(BALANCED_PACK_CHOICE);
    let route_choice = option_value("--route")
        .as_deref()
        .and_then(find_playable_route_choice)
        .unwrap_or(OLD_ROAD_ROUTE);
    let anchor_choice = option_value("--anchor")
        .as_deref()
        .and_then(find_playable_anchor_choice)
        .unwrap_or(HEARTH_CIRCLE_ANCHOR);
    let result = simulate_playable_slice(seed, policy, pack_choice, route_choice, anchor_choice);

    println!("BANISH playable vertical slice: Pilgrim Loss");
    println!("seed: {seed}");
    println!("policy: {}", policy.name);
    println!("pack_choice: {}", result.pack_choice);
    println!("route_choice: {}", result.route_choice);
    println!("anchor_choice: {}", result.anchor_choice);
    println!("status: {}", result.report.status());
    println!("run_id: {}", result.run.run_id);
    println!("planner_actions: {}", result.trace.actions);
    for decision in &result.decisions {
        println!(
            "phase:{} verb={} decision={} consequence={}",
            decision.phase, decision.verb, decision.decision, decision.consequence
        );
    }
    for entry in &result.loss_ledger {
        println!(
            "ledger:{} label={} value={:.1} explanation={}",
            entry.category, entry.label, entry.value, entry.explanation
        );
    }
    println!("packed_structures: {}", result.packed_structures);
    println!("anchored_structures: {}", result.anchored_structures);
    println!("salvaged_structures: {}", result.salvaged_structures);
    println!("abandoned_structures: {}", result.abandoned_structures);
    println!("carryover: {}", result.carryover);
    println!("reputation: {}", result.reputation);
    println!("memory: {}", result.memory);
    println!("visible_loss_severity: {:.1}", result.visible_loss_severity);
    println!("playable_readiness: {:.1}", result.playable_readiness);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_lantern_cli(seed: &str, runs: usize) {
    let nights = option_value("--nights")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(12);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_lantern_batch(&simulate_lantern_batch(
            seed,
            runs,
            nights,
            LANTERN_BASELINE,
        ));
        println!("BANISH prototype: Lantern Census policy comparison");
        println!("seed: {seed}");
        println!("nights: {nights}");
        println!("runs_per_policy: {runs}");
        for policy in LANTERN_POLICIES {
            let summary =
                summarize_lantern_batch(&simulate_lantern_batch(seed, runs, nights, *policy));
            let comparison = compare_lantern_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} visibility_rate={:.1}% missed_service_rate={:.1}% lantern_uptime={:.1}% census_accuracy={:.1}% avg_trust={:.1}",
                policy.name,
                status,
                improved,
                summary.visibility_rate,
                summary.missed_service_rate,
                summary.lantern_uptime,
                summary.census_accuracy,
                summary.average_trust
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_lantern_policy)
        .unwrap_or(LANTERN_BASELINE);
    if runs > 1 {
        let summary = summarize_lantern_batch(&simulate_lantern_batch(seed, runs, nights, policy));
        println!("BANISH prototype: Lantern Census batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("nights: {nights}");
        println!("runs: {}", summary.runs);
        println!("visibility_rate: {:.1}%", summary.visibility_rate);
        println!("missed_service_rate: {:.1}%", summary.missed_service_rate);
        println!("lantern_uptime: {:.1}%", summary.lantern_uptime);
        println!("census_accuracy: {:.1}%", summary.census_accuracy);
        println!("average_trust: {:.1}", summary.average_trust);
        return;
    }

    let result = simulate_lantern(seed, nights, policy);
    println!("BANISH prototype: Lantern Census");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("nights: {}", result.nights);
    println!("visible_households: {}", result.visible_households);
    println!("total_households: {}", result.total_households);
    println!("missed_services: {}", result.missed_services);
    println!("lantern_uptime: {:.1}%", result.lantern_uptime);
    println!("census_accuracy: {:.1}%", result.census_accuracy);
    println!("trust: {}", result.trust);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_orchard_cli(seed: &str, runs: usize) {
    let years = option_value("--years")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(10);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline =
            summarize_orchard_batch(&simulate_orchard_batch(seed, runs, years, ORCHARD_BASELINE));
        println!("BANISH prototype: Orchard Law policy comparison");
        println!("seed: {seed}");
        println!("years: {years}");
        println!("runs_per_policy: {runs}");
        for policy in ORCHARD_POLICIES {
            let summary =
                summarize_orchard_batch(&simulate_orchard_batch(seed, runs, years, *policy));
            let comparison = compare_orchard_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_maturity={:.1} avg_legitimacy={:.1} avg_food={:.1} avg_repeal_cost={:.1} avg_memory={:.1} blight_rate={:.1}%",
                policy.name,
                status,
                improved,
                summary.average_maturity,
                summary.average_legitimacy,
                summary.average_food_yield,
                summary.average_repeal_cost,
                summary.average_memory,
                summary.blight_rate
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_orchard_policy)
        .unwrap_or(ORCHARD_BASELINE);
    if runs > 1 {
        let summary = summarize_orchard_batch(&simulate_orchard_batch(seed, runs, years, policy));
        println!("BANISH prototype: Orchard Law batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("years: {years}");
        println!("runs: {}", summary.runs);
        println!("average_maturity: {:.1}", summary.average_maturity);
        println!("average_legitimacy: {:.1}", summary.average_legitimacy);
        println!("average_food_yield: {:.1}", summary.average_food_yield);
        println!("average_repeal_cost: {:.1}", summary.average_repeal_cost);
        println!("average_memory: {:.1}", summary.average_memory);
        println!("blight_rate: {:.1}%", summary.blight_rate);
        return;
    }

    let result = simulate_orchard(seed, years, policy);
    println!("BANISH prototype: Orchard Law");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("years: {}", result.years);
    println!("orchard_maturity: {}", result.orchard_maturity);
    println!("law_legitimacy: {}", result.law_legitimacy);
    println!("food_yield: {}", result.food_yield);
    println!("repeal_cost: {}", result.repeal_cost);
    println!("civic_memory: {}", result.civic_memory);
    println!("blight_events: {}", result.blight_events);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_blacksoil_cli(seed: &str, runs: usize) {
    let years = option_value("--years")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(12);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_blacksoil_batch(&simulate_blacksoil_batch(
            seed,
            runs,
            years,
            BLACKSOIL_BASELINE,
        ));
        println!("BANISH prototype: Blacksoil Compact policy comparison");
        println!("seed: {seed}");
        println!("years: {years}");
        println!("runs_per_policy: {runs}");
        for policy in BLACKSOIL_POLICIES {
            let summary =
                summarize_blacksoil_batch(&simulate_blacksoil_batch(seed, runs, years, *policy));
            let comparison = compare_blacksoil_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_ore={:.1} avg_toxicity={:.1} avg_farm_yield={:.1} avg_remediation={:.1} avg_trust={:.1} avg_food_debt={:.1} crisis_rate={:.1}%",
                policy.name,
                status,
                improved,
                summary.average_ore_surplus,
                summary.average_soil_toxicity,
                summary.average_farm_yield,
                summary.average_remediation_labor,
                summary.average_compact_trust,
                summary.average_food_debt,
                summary.crisis_rate
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_blacksoil_policy)
        .unwrap_or(BLACKSOIL_BASELINE);
    if runs > 1 {
        let summary =
            summarize_blacksoil_batch(&simulate_blacksoil_batch(seed, runs, years, policy));
        println!("BANISH prototype: Blacksoil Compact batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("years: {years}");
        println!("runs: {}", summary.runs);
        println!("average_ore_surplus: {:.1}", summary.average_ore_surplus);
        println!(
            "average_soil_toxicity: {:.1}",
            summary.average_soil_toxicity
        );
        println!("average_farm_yield: {:.1}", summary.average_farm_yield);
        println!(
            "average_remediation_labor: {:.1}",
            summary.average_remediation_labor
        );
        println!(
            "average_compact_trust: {:.1}",
            summary.average_compact_trust
        );
        println!("average_food_debt: {:.1}", summary.average_food_debt);
        println!("crisis_rate: {:.1}%", summary.crisis_rate);
        return;
    }

    let result = simulate_blacksoil(seed, years, policy);
    println!("BANISH prototype: Blacksoil Compact");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("years: {}", result.years);
    println!("ore_surplus: {}", result.ore_surplus);
    println!("soil_toxicity: {}", result.soil_toxicity);
    println!("farm_yield: {}", result.farm_yield);
    println!("remediation_labor: {}", result.remediation_labor);
    println!("compact_trust: {}", result.compact_trust);
    println!("food_debt: {}", result.food_debt);
    println!("crisis_years: {}", result.crisis_years);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_salt_cli(seed: &str, runs: usize) {
    let years = option_value("--years")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(9);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_salt_batch(&simulate_salt_batch(seed, runs, years, SALT_BASELINE));
        println!("BANISH prototype: Salt Year policy comparison");
        println!("seed: {seed}");
        println!("years: {years}");
        println!("runs_per_policy: {runs}");
        for policy in SALT_POLICIES {
            let summary = summarize_salt_batch(&simulate_salt_batch(seed, runs, years, *policy));
            let comparison = compare_salt_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_storm_yield={:.1} avg_salt_exposure={:.1} avg_fertility={:.1} avg_drainage={:.1} avg_seed={:.1} avg_recovery={:.1} ruined_field_rate={:.1}%",
                policy.name,
                status,
                improved,
                summary.average_storm_yield,
                summary.average_salt_exposure,
                summary.average_field_fertility,
                summary.average_drainage_labor,
                summary.average_seed_reserve,
                summary.average_recovery_memory,
                summary.ruined_field_rate
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_salt_policy)
        .unwrap_or(SALT_BASELINE);
    if runs > 1 {
        let summary = summarize_salt_batch(&simulate_salt_batch(seed, runs, years, policy));
        println!("BANISH prototype: Salt Year batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("years: {years}");
        println!("runs: {}", summary.runs);
        println!("average_storm_yield: {:.1}", summary.average_storm_yield);
        println!(
            "average_salt_exposure: {:.1}",
            summary.average_salt_exposure
        );
        println!(
            "average_field_fertility: {:.1}",
            summary.average_field_fertility
        );
        println!(
            "average_drainage_labor: {:.1}",
            summary.average_drainage_labor
        );
        println!("average_seed_reserve: {:.1}", summary.average_seed_reserve);
        println!(
            "average_recovery_memory: {:.1}",
            summary.average_recovery_memory
        );
        println!("ruined_field_rate: {:.1}%", summary.ruined_field_rate);
        return;
    }

    let result = simulate_salt(seed, years, policy);
    println!("BANISH prototype: Salt Year");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("years: {}", result.years);
    println!("storm_yield: {}", result.storm_yield);
    println!("salt_exposure: {}", result.salt_exposure);
    println!("field_fertility: {}", result.field_fertility);
    println!("drainage_labor: {}", result.drainage_labor);
    println!("seed_reserve: {}", result.seed_reserve);
    println!("recovery_memory: {}", result.recovery_memory);
    println!("ruined_fields: {}", result.ruined_fields);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_lowland_cli(seed: &str, runs: usize) {
    let years = option_value("--years")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(8);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline =
            summarize_lowland_batch(&simulate_lowland_batch(seed, runs, years, LOWLAND_BASELINE));
        println!("BANISH prototype: Lowland Bell policy comparison");
        println!("seed: {seed}");
        println!("years: {years}");
        println!("runs_per_policy: {runs}");
        for policy in LOWLAND_POLICIES {
            let summary =
                summarize_lowland_batch(&simulate_lowland_batch(seed, runs, years, *policy));
            let comparison = compare_lowland_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_warning={:.1} avg_evacuation={:.1} avg_stockpiles={:.1} avg_goods_saved={:.1} avg_flood_loss={:.1} avg_recovery={:.1} stranded_rate={:.1}%",
                policy.name,
                status,
                improved,
                summary.average_warning_lead,
                summary.average_evacuation_capacity,
                summary.average_mobile_stockpiles,
                summary.average_goods_saved,
                summary.average_flood_loss,
                summary.average_recovery_memory,
                summary.stranded_rate
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_lowland_policy)
        .unwrap_or(LOWLAND_BASELINE);
    if runs > 1 {
        let summary = summarize_lowland_batch(&simulate_lowland_batch(seed, runs, years, policy));
        println!("BANISH prototype: Lowland Bell batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("years: {years}");
        println!("runs: {}", summary.runs);
        println!("average_warning_lead: {:.1}", summary.average_warning_lead);
        println!(
            "average_evacuation_capacity: {:.1}",
            summary.average_evacuation_capacity
        );
        println!(
            "average_mobile_stockpiles: {:.1}",
            summary.average_mobile_stockpiles
        );
        println!("average_goods_saved: {:.1}", summary.average_goods_saved);
        println!("average_flood_loss: {:.1}", summary.average_flood_loss);
        println!(
            "average_recovery_memory: {:.1}",
            summary.average_recovery_memory
        );
        println!("stranded_rate: {:.1}%", summary.stranded_rate);
        return;
    }

    let result = simulate_lowland(seed, years, policy);
    println!("BANISH prototype: Lowland Bell");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("years: {}", result.years);
    println!("warning_lead: {}", result.warning_lead);
    println!("evacuation_capacity: {}", result.evacuation_capacity);
    println!("mobile_stockpiles: {}", result.mobile_stockpiles);
    println!("goods_saved: {}", result.goods_saved);
    println!("flood_loss: {}", result.flood_loss);
    println!("recovery_memory: {}", result.recovery_memory);
    println!("stranded_events: {}", result.stranded_events);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_hearthline_cli(seed: &str, runs: usize) {
    let winters = option_value("--winters")
        .or_else(|| option_value("--years"))
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(7);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_hearthline_batch(&simulate_hearthline_batch(
            seed,
            runs,
            winters,
            HEARTHLINE_BASELINE,
        ));
        println!("BANISH prototype: Hearthline policy comparison");
        println!("seed: {seed}");
        println!("winters: {winters}");
        println!("runs_per_policy: {runs}");
        for policy in HEARTHLINE_POLICIES {
            let summary = summarize_hearthline_batch(&simulate_hearthline_batch(
                seed, runs, winters, *policy,
            ));
            let comparison = compare_hearthline_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} connection_rate={:.1}% avg_rooms={:.1} avg_fuel={:.1} avg_exposure={:.1} avg_warmth={:.1} cold_break_rate={:.1}%",
                policy.name,
                status,
                improved,
                summary.connection_rate,
                summary.average_heated_rooms,
                summary.average_fuel_buffer,
                summary.average_travel_exposure,
                summary.average_civic_warmth,
                summary.cold_break_rate
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_hearthline_policy)
        .unwrap_or(HEARTHLINE_BASELINE);
    if runs > 1 {
        let summary =
            summarize_hearthline_batch(&simulate_hearthline_batch(seed, runs, winters, policy));
        println!("BANISH prototype: Hearthline batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("winters: {winters}");
        println!("runs: {}", summary.runs);
        println!("connection_rate: {:.1}%", summary.connection_rate);
        println!("average_heated_rooms: {:.1}", summary.average_heated_rooms);
        println!("average_fuel_buffer: {:.1}", summary.average_fuel_buffer);
        println!(
            "average_travel_exposure: {:.1}",
            summary.average_travel_exposure
        );
        println!("average_civic_warmth: {:.1}", summary.average_civic_warmth);
        println!("cold_break_rate: {:.1}%", summary.cold_break_rate);
        return;
    }

    let result = simulate_hearthline(seed, winters, policy);
    println!("BANISH prototype: Hearthline");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("winters: {}", result.winters);
    println!("connected_homes: {}", result.connected_homes);
    println!("heated_rooms: {}", result.heated_rooms);
    println!("fuel_buffer: {}", result.fuel_buffer);
    println!("travel_exposure: {}", result.travel_exposure);
    println!("civic_warmth: {}", result.civic_warmth);
    println!("cold_breaks: {}", result.cold_breaks);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

pub(crate) fn run_rootwater_cli(seed: &str, runs: usize) {
    let seasons = option_value("--seasons")
        .or_else(|| option_value("--years"))
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(10);
    if has_flag("--compare-policies") {
        let runs = runs.max(24);
        let baseline = summarize_rootwater_batch(&simulate_rootwater_batch(
            seed,
            runs,
            seasons,
            ROOTWATER_BASELINE,
        ));
        println!("BANISH prototype: Rootwater policy comparison");
        println!("seed: {seed}");
        println!("seasons: {seasons}");
        println!("runs_per_policy: {runs}");
        for policy in ROOTWATER_POLICIES {
            let summary =
                summarize_rootwater_batch(&simulate_rootwater_batch(seed, runs, seasons, *policy));
            let comparison = compare_rootwater_to_baseline(&baseline, policy.name, &summary);
            let status = if policy.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if policy.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "policy:{} status={} improved={} avg_water={:.1} avg_farm={:.1} avg_routes={:.1} avg_housing={:.1} avg_health={:.1} avg_overgrowth={:.1} drought_break_rate={:.1}%",
                policy.name,
                status,
                improved,
                summary.average_water_flow,
                summary.average_farm_yield,
                summary.average_route_capacity,
                summary.average_housing_canopy,
                summary.average_terrain_health,
                summary.average_overgrowth,
                summary.drought_break_rate
            );
        }
        return;
    }

    let policy = option_value("--policy")
        .as_deref()
        .and_then(find_rootwater_policy)
        .unwrap_or(ROOTWATER_BASELINE);
    if runs > 1 {
        let summary =
            summarize_rootwater_batch(&simulate_rootwater_batch(seed, runs, seasons, policy));
        println!("BANISH prototype: Rootwater batch");
        println!("seed: {seed}");
        println!("policy: {}", policy.name);
        println!("seasons: {seasons}");
        println!("runs: {}", summary.runs);
        println!("average_water_flow: {:.1}", summary.average_water_flow);
        println!("average_farm_yield: {:.1}", summary.average_farm_yield);
        println!(
            "average_route_capacity: {:.1}",
            summary.average_route_capacity
        );
        println!(
            "average_housing_canopy: {:.1}",
            summary.average_housing_canopy
        );
        println!(
            "average_terrain_health: {:.1}",
            summary.average_terrain_health
        );
        println!("average_overgrowth: {:.1}", summary.average_overgrowth);
        println!("drought_break_rate: {:.1}%", summary.drought_break_rate);
        return;
    }

    let result = simulate_rootwater(seed, seasons, policy);
    println!("BANISH prototype: Rootwater");
    println!("run_id: {}", result.run.run_id);
    println!("policy: {}", policy.name);
    println!("status: {}", result.report.status());
    println!("seasons: {}", result.seasons);
    println!("water_flow: {}", result.water_flow);
    println!("farm_yield: {}", result.farm_yield);
    println!("route_capacity: {}", result.route_capacity);
    println!("housing_canopy: {}", result.housing_canopy);
    println!("terrain_health: {}", result.terrain_health);
    println!("overgrowth: {}", result.overgrowth);
    println!("drought_breaks: {}", result.drought_breaks);
    println!("planner_actions: {}", result.trace.actions);
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}

