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
        food_bonus: -8,
        wood_bonus: -8,
        housing_bonus: 0,
        winter_penalty: 12,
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

    if has_flag("--compare-variants") {
        let runs = runs.max(24);
        let baseline = summarize_batch(&simulate_batch(&seed, runs, years, BASELINE));
        println!("BANISH simulator: First Winter variant comparison");
        println!("seed: {seed}");
        println!("years: {years}");
        println!("runs_per_variant: {runs}");
        for variant in VARIANTS {
            let summary = summarize_batch(&simulate_batch(&seed, runs, years, *variant));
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
        let summary = summarize_batch(&simulate_batch(&seed, runs, years, variant));
        println!("BANISH simulator: First Winter batch");
        println!("seed: {seed}");
        println!("variant: {}", variant.name);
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
        return;
    }

    let result = simulate_settlement(&seed, years, variant);
    println!("BANISH simulator: First Winter");
    println!("run_id: {}", result.run.run_id);
    println!("variant: {}", variant.name);
    println!("status: {}", result.report.status());
    println!("planner_actions: {}", result.trace.actions);
    println!("planner_blocked_turns: {}", result.trace.blocked_turns);
    for year in &result.years {
        println!(
            "year:{} population={} food={} wood={} housing={} births={} deaths={} shortage={}",
            year.year,
            year.population,
            year.food,
            year.wood,
            year.housing,
            year.births,
            year.deaths,
            year.shortage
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

fn simulate_batch(
    seed: &str,
    runs: usize,
    years: u32,
    variant: SettlementVariant,
) -> Vec<SettlementResult> {
    (0..runs)
        .map(|idx| simulate_settlement(&format!("{seed}-{idx}"), years, variant))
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

    BatchSummary {
        runs: results.len(),
        survival_rate: percent_of(survived as u32, results.len() as u32),
        average_final_population: final_population_sum as f64 / results.len().max(1) as f64,
        average_food: food_sum as f64 / results.len().max(1) as f64,
        collapse_rate: percent_of(collapsed as u32, results.len() as u32),
        average_shortage_years: shortage_years as f64 / results.len().max(1) as f64,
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

fn simulate_settlement(
    seed: &str,
    years_to_run: u32,
    variant: SettlementVariant,
) -> SettlementResult {
    let run = SimulationRun::new("banish", &format!("first-winter-{}", variant.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("planner", "settlement-planner");
    let mut years = Vec::new();
    let mut population = 18u32;
    let mut food = 90i32 + variant.food_bonus;
    let mut wood = 70i32 + variant.wood_bonus;
    let mut housing = 16u32 + variant.housing_bonus;

    for year in 1..=years_to_run {
        trace.record_action();
        let weather_penalty = seasonal_penalty(&mut rng, variant);
        let harvest = population as i32 * 9 + rng.next_bounded(35) as i32 + variant.food_bonus;
        let timber = population as i32 * 5 + rng.next_bounded(24) as i32 + variant.wood_bonus;
        food += harvest;
        wood += timber;

        let food_need = population as i32 * 18;
        let wood_need = population as i32 * 3 + weather_penalty;
        food -= food_need;
        wood -= wood_need;

        let mut deaths = 0;
        let mut shortage = false;
        if food < 0 {
            shortage = true;
            deaths += ((food.abs() as u32) / 12).max(1);
            food = 0;
            trace.record_blocked_turn();
        }
        if wood < 0 {
            shortage = true;
            deaths += ((wood.abs() as u32) / 10).max(1);
            wood = 0;
            trace.record_blocked_turn();
        }
        if population > housing {
            shortage = true;
            deaths += (population - housing).div_ceil(3);
        }
        deaths = deaths.min(population);
        population -= deaths;

        let births = if population > 0 && food > 20 && housing > population {
            (1 + rng.next_bounded(3)).min(housing - population)
        } else {
            0
        };
        population += births;

        if wood > 45 && population >= housing {
            wood -= 28;
            housing += 3;
            trace.record_action();
        }
        if food > 80 && rng.percent_chance(35) {
            food -= 18;
            trace.record_action();
        }

        years.push(SettlementYear {
            year,
            population,
            food,
            wood,
            housing,
            deaths,
            births,
            shortage,
        });
    }

    let final_population = population;
    let shortage_years = years.iter().filter(|year| year.shortage).count() as u32;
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

    SettlementResult {
        run,
        years,
        trace,
        metrics: vec![
            SimulationMetric::new("final_population", final_population as f64),
            SimulationMetric::new("survived", u32::from(final_population > 0) as f64),
            SimulationMetric::new("shortage_years", shortage_years as f64),
            SimulationMetric::new("housing_capacity", housing as f64),
        ],
        report: ValidationReport {
            subject: "first-winter".to_string(),
            findings,
        },
    }
}

fn seasonal_penalty(rng: &mut RunSeed, variant: SettlementVariant) -> i32 {
    let base = 12 + variant.winter_penalty;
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
        let left = simulate_settlement("fixed", 5, BASELINE);
        let right = simulate_settlement("fixed", 5, BASELINE);

        assert_eq!(final_population(&left), final_population(&right));
        assert_eq!(left.years[0].food, right.years[0].food);
    }

    #[test]
    fn settlement_sim_reports_years_and_metrics() {
        let result = simulate_settlement("coverage", 5, BASELINE);

        assert_eq!(result.years.len(), 5);
        assert!(!result.metrics.is_empty());
        assert!(result.trace.actions > 0);
    }

    #[test]
    fn batch_summary_reports_survival_pressure() {
        let results = simulate_batch("batch", 12, 5, BASELINE);
        let summary = summarize_batch(&results);

        assert_eq!(summary.runs, 12);
        assert!(summary.survival_rate >= 0.0);
        assert!(summary.average_shortage_years >= 0.0);
    }

    #[test]
    fn storehouse_variant_does_not_reduce_survival() {
        let baseline = summarize_batch(&simulate_batch("variant", 24, 5, BASELINE));
        let storehouse = summarize_batch(&simulate_batch(
            "variant",
            24,
            5,
            find_variant("storehouse-first").unwrap(),
        ));

        assert!(storehouse.survival_rate >= baseline.survival_rate);
    }
}
