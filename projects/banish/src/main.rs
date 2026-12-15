mod commands;
mod constants;
mod support;
mod types;

pub(crate) use commands::*;
pub(crate) use constants::*;
pub(crate) use support::*;
pub(crate) use types::*;

fn main() {
    let seed = option_value("--seed").unwrap_or_else(|| "first-winter-smoke".to_string());
    let years = option_value("--years")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(5);
    let runs = if has_flag("--runs") {
        let Some(runs) = option_value("--runs").and_then(|value| value.parse::<usize>().ok())
        else {
            eprintln!("error: --runs requires a nonnegative integer");
            std::process::exit(2);
        };
        runs
    } else {
        1
    };
    let profile = option_value("--profile")
        .as_deref()
        .and_then(find_profile)
        .unwrap_or(EXILE_VILLAGE);
    let stream = option_value("--stream").unwrap_or_else(|| "first-winter".to_string());

    if stream == "household" {
        run_household_cli(&seed, runs);
        return;
    }
    if stream == "logistics" {
        run_logistics_cli(&seed, runs);
        return;
    }
    if stream == "storm" || stream == "storm-cycle" {
        run_storm_cli(&seed, runs);
        return;
    }
    if stream == "story" || stream == "story-colony" {
        run_story_cli(&seed, runs);
        return;
    }
    if stream == "prototype" || stream == "prototypes" {
        run_prototype_cli(&seed, runs);
        return;
    }
    if stream == "pilgrim" || stream == "pilgrim-engine" {
        run_pilgrim_cli(&seed, runs);
        return;
    }
    if stream == "market" || stream == "last-market-day" {
        run_market_cli(&seed, runs);
        return;
    }
    if stream == "granary" || stream == "common-granary" {
        run_granary_cli(&seed, runs);
        return;
    }
    if stream == "loss" || stream == "legible-loss" {
        run_legible_loss_cli(&seed, runs);
        return;
    }
    if stream == "pilgrim-loss" || stream == "spine" {
        run_pilgrim_loss_cli(&seed, runs);
        return;
    }
    if stream == "playable" || stream == "vertical-slice" || stream == "slice" {
        run_playable_slice_cli(&seed);
        return;
    }
    if stream == "lantern" || stream == "lantern-census" {
        run_lantern_cli(&seed, runs);
        return;
    }
    if stream == "orchard" || stream == "orchard-law" {
        run_orchard_cli(&seed, runs);
        return;
    }
    if stream == "blacksoil" || stream == "blacksoil-compact" {
        run_blacksoil_cli(&seed, runs);
        return;
    }
    if stream == "salt" || stream == "salt-year" {
        run_salt_cli(&seed, runs);
        return;
    }
    if stream == "lowland" || stream == "lowland-bell" {
        run_lowland_cli(&seed, runs);
        return;
    }
    if stream == "hearthline" || stream == "hearth" {
        run_hearthline_cli(&seed, runs);
        return;
    }
    if stream == "rootwater" || stream == "root" {
        run_rootwater_cli(&seed, runs);
        return;
    }

    if has_flag("--compare-profiles") {
        let runs = runs.max(24);
        let baseline =
            summarize_batch(&simulate_batch(&seed, runs, years, BASELINE, EXILE_VILLAGE));
        println!("BANISH simulator: First Winter profile comparison");
        println!("seed: {seed}");
        println!("years: {years}");
        println!("variant: {}", BASELINE.name);
        println!("runs_per_profile: {runs}");
        for candidate in PROFILES {
            let summary =
                summarize_batch(&simulate_batch(&seed, runs, years, BASELINE, *candidate));
            let comparison = compare_profile_to_baseline(&baseline, candidate.name, &summary);
            let status = if candidate.name == EXILE_VILLAGE.name {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if candidate.name == EXILE_VILLAGE.name {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "profile:{} status={} improved={} survival_rate={:.1}% avg_population={:.1} avg_stability={:.1} event_year_rate={:.1}% avg_shortage_years={:.1}",
                candidate.name,
                status,
                improved,
                summary.survival_rate,
                summary.average_final_population,
                summary.average_stability,
                summary.event_year_rate,
                summary.average_shortage_years
            );
        }
        return;
    }

    if has_flag("--compare-variants") {
        let runs = runs.max(24);
        let baseline = summarize_batch(&simulate_batch(&seed, runs, years, BASELINE, profile));
        println!("BANISH simulator: First Winter variant comparison");
        println!("seed: {seed}");
        println!("years: {years}");
        println!("profile: {}", profile.name);
        println!("runs_per_variant: {runs}");
        for variant in VARIANTS {
            let summary = summarize_batch(&simulate_batch(&seed, runs, years, *variant, profile));
            let comparison = compare_to_baseline(&baseline, variant.name, &summary);
            let status = if variant.name == "baseline" {
                "baseline".to_string()
            } else {
                comparison.status().to_string()
            };
            let improved = if variant.name == "baseline" {
                "-".to_string()
            } else {
                format!(
                    "{}/{}",
                    comparison.improved_count(),
                    comparison.deltas.len()
                )
            };
            println!(
                "variant:{} status={} improved={} survival_rate={:.1}% avg_population={:.1} avg_food={:.1} collapse_rate={:.1}% avg_shortage_years={:.1}",
                variant.name,
                status,
                improved,
                summary.survival_rate,
                summary.average_final_population,
                summary.average_food,
                summary.collapse_rate,
                summary.average_shortage_years
            );
        }
        return;
    }

    let variant = option_value("--variant")
        .as_deref()
        .and_then(find_variant)
        .unwrap_or(BASELINE);
    if runs > 1 {
        let summary = summarize_batch(&simulate_batch(&seed, runs, years, variant, profile));
        println!("BANISH simulator: First Winter batch");
        println!("seed: {seed}");
        println!("variant: {}", variant.name);
        println!("profile: {}", profile.name);
        println!("years: {years}");
        println!("runs: {}", summary.runs);
        println!("survival_rate: {:.1}%", summary.survival_rate);
        println!(
            "average_final_population: {:.1}",
            summary.average_final_population
        );
        println!("average_food: {:.1}", summary.average_food);
        println!("collapse_rate: {:.1}%", summary.collapse_rate);
        println!(
            "average_shortage_years: {:.1}",
            summary.average_shortage_years
        );
        println!("average_stability: {:.1}", summary.average_stability);
        println!("event_year_rate: {:.1}%", summary.event_year_rate);
        return;
    }

    let result = simulate_settlement(&seed, years, variant, profile);
    println!("BANISH simulator: First Winter");
    println!("run_id: {}", result.run.run_id);
    println!("variant: {}", variant.name);
    println!("profile: {} ({})", profile.name, profile.label);
    println!("status: {}", result.report.status());
    println!("planner_actions: {}", result.trace.actions);
    println!("planner_blocked_turns: {}", result.trace.blocked_turns);
    for year in &result.years {
        println!(
            "year:{} population={} food={} wood={} housing={} births={} deaths={} shortage={} event={} stability={}",
            year.year,
            year.population,
            year.food,
            year.wood,
            year.housing,
            year.births,
            year.deaths,
            year.shortage,
            year.event,
            year.stability
        );
    }
    for metric in &result.metrics {
        println!("metric:{}={:.2}", metric.name, metric.value);
    }
    for finding in &result.report.findings {
        println!("{}:{}: {}", finding.severity, finding.code, finding.message);
    }
}
