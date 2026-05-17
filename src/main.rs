use rally_core::{
    percent_of, ActorTrace, ComparisonDelta, ComparisonReport, RunSeed, SimulationMetric,
    SimulationRun, ValidationFinding, ValidationReport,
};
use std::env;

#[derive(Debug, Clone, Copy)]
struct SettlementVariant {
    name: &'static str,
    food_bonus: i32,
    wood_bonus: i32,
    housing_bonus: u32,
    winter_penalty: i32,
}

#[derive(Debug, Clone, Copy)]
struct DesignProfile {
    name: &'static str,
    label: &'static str,
    food_volatility: i32,
    fuel_volatility: i32,
    logistics_drag: i32,
    event_pressure: u32,
    social_pressure: i32,
    growth_pressure: u32,
}

#[derive(Debug, Clone)]
struct SettlementYear {
    year: u32,
    population: u32,
    food: i32,
    wood: i32,
    housing: u32,
    deaths: u32,
    births: u32,
    shortage: bool,
    event: bool,
    stability: i32,
}

#[derive(Debug, Clone)]
struct SettlementResult {
    run: SimulationRun,
    years: Vec<SettlementYear>,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct BatchSummary {
    runs: usize,
    survival_rate: f64,
    average_final_population: f64,
    average_food: f64,
    collapse_rate: f64,
    average_shortage_years: f64,
    average_stability: f64,
    event_year_rate: f64,
}

const BASELINE: SettlementVariant = SettlementVariant {
    name: "baseline",
    food_bonus: 0,
    wood_bonus: 0,
    housing_bonus: 0,
    winter_penalty: 0,
};

const VARIANTS: &[SettlementVariant] = &[
    BASELINE,
    SettlementVariant {
        name: "storehouse-first",
        food_bonus: 18,
        wood_bonus: -4,
        housing_bonus: 0,
        winter_penalty: 0,
    },
    SettlementVariant {
        name: "shelter-first",
        food_bonus: -4,
        wood_bonus: -6,
        housing_bonus: 5,
        winter_penalty: 0,
    },
    SettlementVariant {
        name: "forester-camp",
        food_bonus: -2,
        wood_bonus: 22,
        housing_bonus: 0,
        winter_penalty: -4,
    },
    SettlementVariant {
        name: "hard-winter",
        food_bonus: -14,
        wood_bonus: -14,
        housing_bonus: 0,
        winter_penalty: 24,
    },
];

const EXILE_VILLAGE: DesignProfile = DesignProfile {
    name: "exile-village",
    label: "local survival town",
    food_volatility: 8,
    fuel_volatility: 6,
    logistics_drag: 2,
    event_pressure: 14,
    social_pressure: 4,
    growth_pressure: 2,
};

const PROFILES: &[DesignProfile] = &[
    EXILE_VILLAGE,
    DesignProfile {
        name: "society-survival",
        label: "central crisis society",
        food_volatility: 6,
        fuel_volatility: 16,
        logistics_drag: 5,
        event_pressure: 28,
        social_pressure: 14,
        growth_pressure: 1,
    },
    DesignProfile {
        name: "story-colony",
        label: "character-driven colony",
        food_volatility: 10,
        fuel_volatility: 8,
        logistics_drag: 6,
        event_pressure: 34,
        social_pressure: 12,
        growth_pressure: 2,
    },
    DesignProfile {
        name: "deep-fortress",
        label: "deep simulation fortress",
        food_volatility: 12,
        fuel_volatility: 10,
        logistics_drag: 12,
        event_pressure: 24,
        social_pressure: 10,
        growth_pressure: 3,
    },
    DesignProfile {
        name: "storm-cycle",
        label: "run-based storm settlement",
        food_volatility: 16,
        fuel_volatility: 14,
        logistics_drag: 7,
        event_pressure: 38,
        social_pressure: 10,
        growth_pressure: 4,
    },
];

fn main() {
    let seed = option_value("--seed").unwrap_or_else(|| "first-winter-smoke".to_string());
    let years = option_value("--years")
        .and_then(|value| value.parse::<u32>().ok())
        .unwrap_or(5);
    let runs = option_value("--runs")
        .and_then(|value| value.parse::<usize>().ok())
        .unwrap_or(1);
    let profile = option_value("--profile")
        .as_deref()
        .and_then(find_profile)
        .unwrap_or(EXILE_VILLAGE);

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

fn has_flag(name: &str) -> bool {
    env::args().any(|arg| arg == name)
}

fn option_value(name: &str) -> Option<String> {
    let args = env::args().collect::<Vec<_>>();
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}

fn find_variant(name: &str) -> Option<SettlementVariant> {
    VARIANTS
        .iter()
        .copied()
        .find(|variant| variant.name == name)
}

fn find_profile(name: &str) -> Option<DesignProfile> {
    PROFILES
        .iter()
        .copied()
        .find(|profile| profile.name == name)
}

fn simulate_batch(
    seed: &str,
    runs: usize,
    years: u32,
    variant: SettlementVariant,
    profile: DesignProfile,
) -> Vec<SettlementResult> {
    (0..runs)
        .map(|idx| simulate_settlement(&format!("{seed}-{idx}"), years, variant, profile))
        .collect()
}

fn summarize_batch(results: &[SettlementResult]) -> BatchSummary {
    let survived = results
        .iter()
        .filter(|result| final_population(result) > 0)
        .count();
    let collapsed = results.len().saturating_sub(survived);
    let final_population_sum = results.iter().map(final_population).sum::<u32>();
    let food_sum = results
        .iter()
        .map(|result| result.years.last().map(|year| year.food).unwrap_or(0))
        .sum::<i32>();
    let shortage_years = results
        .iter()
        .flat_map(|result| result.years.iter())
        .filter(|year| year.shortage)
        .count();
    let stability_sum = results
        .iter()
        .map(|result| result.years.last().map(|year| year.stability).unwrap_or(0))
        .sum::<i32>();
    let event_years = results
        .iter()
        .flat_map(|result| result.years.iter())
        .filter(|year| year.event)
        .count();
    let total_years = results
        .iter()
        .map(|result| result.years.len())
        .sum::<usize>();

    BatchSummary {
        runs: results.len(),
        survival_rate: percent_of(survived as u32, results.len() as u32),
        average_final_population: final_population_sum as f64 / results.len().max(1) as f64,
        average_food: food_sum as f64 / results.len().max(1) as f64,
        collapse_rate: percent_of(collapsed as u32, results.len() as u32),
        average_shortage_years: shortage_years as f64 / results.len().max(1) as f64,
        average_stability: stability_sum as f64 / results.len().max(1) as f64,
        event_year_rate: percent_of(event_years as u32, total_years as u32),
    }
}

fn compare_to_baseline(
    baseline: &BatchSummary,
    candidate_id: &str,
    candidate: &BatchSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("first-winter", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "survival_rate",
        baseline.survival_rate,
        candidate.survival_rate,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_final_population",
        baseline.average_final_population,
        candidate.average_final_population,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "collapse_rate",
        baseline.collapse_rate,
        candidate.collapse_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_shortage_years",
        baseline.average_shortage_years,
        candidate.average_shortage_years,
    ));
    report
}

fn compare_profile_to_baseline(
    baseline: &BatchSummary,
    candidate_id: &str,
    candidate: &BatchSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("first-winter-profile", "exile-village", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "survival_rate",
        baseline.survival_rate,
        candidate.survival_rate,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_final_population",
        baseline.average_final_population,
        candidate.average_final_population,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_stability",
        baseline.average_stability,
        candidate.average_stability,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_shortage_years",
        baseline.average_shortage_years,
        candidate.average_shortage_years,
    ));
    report
}

fn simulate_settlement(
    seed: &str,
    years_to_run: u32,
    variant: SettlementVariant,
    profile: DesignProfile,
) -> SettlementResult {
    let run = SimulationRun::new(
        "banish",
        &format!("first-winter-{}-{}", variant.name, profile.name),
        seed,
    );
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("planner", "settlement-planner");
    let mut years = Vec::new();
    let mut population = 18u32;
    let mut food = 125i32 + variant.food_bonus;
    let mut wood = 70i32 + variant.wood_bonus;
    let mut housing = 16u32 + variant.housing_bonus;
    let mut stability = 85i32;

    for year in 1..=years_to_run {
        trace.record_action();
        let weather_penalty = seasonal_penalty(&mut rng, variant, profile);
        let harvest_noise = rng.next_bounded((35 + profile.food_volatility).max(1) as u32) as i32;
        let timber_noise = rng.next_bounded((24 + profile.fuel_volatility).max(1) as u32) as i32;
        let harvest = population as i32 * 9 + harvest_noise + variant.food_bonus
            - profile.food_volatility / 2;
        let timber =
            population as i32 * 5 + timber_noise + variant.wood_bonus - profile.fuel_volatility / 2;
        food += harvest;
        wood += timber;

        let event = rng.percent_chance(profile.event_pressure);
        if event {
            let food_loss =
                8 + rng.next_bounded((profile.food_volatility + 8).max(1) as u32) as i32;
            let wood_loss =
                6 + rng.next_bounded((profile.fuel_volatility + 6).max(1) as u32) as i32;
            food -= food_loss;
            wood -= wood_loss;
            stability -= 4 + profile.social_pressure / 3;
            trace.record_blocked_turn();
        }

        let food_need = population as i32 * (13 + profile.logistics_drag / 5);
        let wood_need = population as i32 * 2 + weather_penalty + profile.logistics_drag;
        food -= food_need;
        wood -= wood_need;

        let mut deaths = 0;
        let mut shortage = false;
        if food < 0 {
            shortage = true;
            deaths += ((food.abs() as u32) / 18).max(1);
            food = 0;
            trace.record_blocked_turn();
            stability -= 5 + profile.social_pressure / 2;
        }
        if wood < 0 {
            shortage = true;
            deaths += ((wood.abs() as u32) / 14).max(1);
            wood = 0;
            trace.record_blocked_turn();
            stability -= 5 + profile.social_pressure / 2;
        }
        if population > housing {
            shortage = true;
            deaths += (population - housing).div_ceil(3);
            stability -= 4 + profile.social_pressure / 3;
        }
        if stability < 20 && population > 0 {
            deaths += 1;
            trace.record_blocked_turn();
        }
        deaths = deaths.min(population);
        population -= deaths;

        let births = if population > 0 && food > 20 && housing > population && stability > 45 {
            (1 + rng.next_bounded(profile.growth_pressure.max(1))).min(housing - population)
        } else {
            0
        };
        population += births;
        stability += births as i32 * 2;

        if wood > 45 && population >= housing {
            wood -= 28;
            housing += 3;
            trace.record_action();
        }
        if food > 80 && rng.percent_chance(35) {
            food -= 18;
            trace.record_action();
        }
        if !shortage && !event {
            stability += 5;
        }
        stability = stability.clamp(0, 100);

        years.push(SettlementYear {
            year,
            population,
            food,
            wood,
            housing,
            deaths,
            births,
            shortage,
            event,
            stability,
        });
    }

    let final_population = population;
    let shortage_years = years.iter().filter(|year| year.shortage).count() as u32;
    let event_years = years.iter().filter(|year| year.event).count() as u32;
    let mut findings = Vec::new();
    if final_population == 0 {
        findings.push(ValidationFinding::error(
            "settlement-collapse",
            "PRODUCT_PLAN.md#first-winter",
            "the settlement failed to retain any population",
        ));
    }
    if shortage_years > years_to_run / 2 {
        findings.push(ValidationFinding::warning(
            "recurring-shortage",
            "PRODUCT_PLAN.md#pressure-model",
            "food, fuel, or housing shortages occurred in most simulated years",
        ));
    }
    if final_population > 0 && final_population < 12 {
        findings.push(ValidationFinding::warning(
            "fragile-survival",
            "PRODUCT_PLAN.md#first-winter",
            "the settlement survived but fell below a stable labor pool",
        ));
    }
    if stability < 35 {
        findings.push(ValidationFinding::warning(
            "low-stability",
            "docs/world-builder-rubric.md#social-stability",
            "the settlement remained alive but its social stability collapsed",
        ));
    }

    SettlementResult {
        run,
        years,
        trace,
        metrics: vec![
            SimulationMetric::new("final_population", final_population as f64),
            SimulationMetric::new("survived", u32::from(final_population > 0) as f64),
            SimulationMetric::new("shortage_years", shortage_years as f64),
            SimulationMetric::new("housing_capacity", housing as f64),
            SimulationMetric::new("event_years", event_years as f64),
            SimulationMetric::new("stability", stability as f64),
        ],
        report: ValidationReport {
            subject: "first-winter".to_string(),
            findings,
        },
    }
}

fn seasonal_penalty(rng: &mut RunSeed, variant: SettlementVariant, profile: DesignProfile) -> i32 {
    let base = 12 + variant.winter_penalty + profile.fuel_volatility / 3;
    if rng.percent_chance(25) {
        base + 18
    } else {
        base + rng.next_bounded(10) as i32
    }
}

fn final_population(result: &SettlementResult) -> u32 {
    result.years.last().map(|year| year.population).unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settlement_sim_is_repeatable() {
        let left = simulate_settlement("fixed", 5, BASELINE, EXILE_VILLAGE);
        let right = simulate_settlement("fixed", 5, BASELINE, EXILE_VILLAGE);

        assert_eq!(final_population(&left), final_population(&right));
        assert_eq!(left.years[0].food, right.years[0].food);
    }

    #[test]
    fn settlement_sim_reports_years_and_metrics() {
        let result = simulate_settlement("coverage", 5, BASELINE, EXILE_VILLAGE);

        assert_eq!(result.years.len(), 5);
        assert!(!result.metrics.is_empty());
        assert!(result.trace.actions > 0);
    }

    #[test]
    fn batch_summary_reports_survival_pressure() {
        let results = simulate_batch("batch", 12, 5, BASELINE, EXILE_VILLAGE);
        let summary = summarize_batch(&results);

        assert_eq!(summary.runs, 12);
        assert!(summary.survival_rate >= 0.0);
        assert!(summary.average_shortage_years >= 0.0);
        assert!(summary.event_year_rate >= 0.0);
    }

    #[test]
    fn storehouse_variant_does_not_reduce_survival() {
        let baseline = summarize_batch(&simulate_batch("variant", 24, 5, BASELINE, EXILE_VILLAGE));
        let storehouse = summarize_batch(&simulate_batch(
            "variant",
            24,
            5,
            find_variant("storehouse-first").unwrap(),
            EXILE_VILLAGE,
        ));

        assert!(storehouse.survival_rate >= baseline.survival_rate);
    }

    #[test]
    fn profile_comparison_reports_risk_differences() {
        let baseline = summarize_batch(&simulate_batch("profiles", 24, 5, BASELINE, EXILE_VILLAGE));
        let storm = summarize_batch(&simulate_batch(
            "profiles",
            24,
            5,
            BASELINE,
            find_profile("storm-cycle").unwrap(),
        ));
        let report = compare_profile_to_baseline(&baseline, "storm-cycle", &storm);

        assert_eq!(report.deltas.len(), 4);
        assert!(storm.event_year_rate >= baseline.event_year_rate);
    }
}
