//! Split from main.rs (ROUTE-style layout).
#![allow(unused_imports, dead_code, unused_variables)]
use crate::*;
use rally_core::{
    percent_of, ActorTrace, ComparisonDelta, ComparisonReport, RunSeed, SimulationMetric,
    SimulationRun, ValidationFinding, ValidationReport,
};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

pub(crate) fn simulate_batch(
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

pub(crate) fn simulate_settlement(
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
            deaths += (food.unsigned_abs() / 18).max(1);
            food = 0;
            trace.record_blocked_turn();
            stability -= 5 + profile.social_pressure / 2;
        }
        if wood < 0 {
            shortage = true;
            deaths += (wood.unsigned_abs() / 14).max(1);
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

pub(crate) fn simulate_household(
    seed: &str,
    seasons: u32,
    policy: HouseholdPolicy,
) -> HouseholdResult {
    let run = SimulationRun::new("banish", &format!("household-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("council", "household-council");
    let mut households = vec![
        HouseholdState {
            id: "H1",
            class: "farm",
            trust: 62,
            morale: 58,
            food_security: 54,
            labor: 54,
        },
        HouseholdState {
            id: "H2",
            class: "craft",
            trust: 56,
            morale: 55,
            food_security: 50,
            labor: 60,
        },
        HouseholdState {
            id: "H3",
            class: "labor",
            trust: 48,
            morale: 52,
            food_security: 44,
            labor: 68,
        },
        HouseholdState {
            id: "H4",
            class: "elder",
            trust: 68,
            morale: 60,
            food_security: 58,
            labor: 36,
        },
    ];
    let mut unrest_events = 0;
    let mut productivity = 0;

    for season in 1..=seasons {
        trace.record_action();
        let shock = rng.percent_chance(22);
        for household in &mut households {
            let class_adjustment = if household.class == "labor" {
                -policy.class_bias
            } else if household.class == "elder" {
                policy.class_bias / 2
            } else {
                policy.class_bias / 3
            };
            let food_delta = policy.food_share + class_adjustment - rng.next_bounded(11) as i32;
            let labor_delta = policy.labor_burden + rng.next_bounded(7) as i32;
            household.food_security = (household.food_security + food_delta).clamp(0, 100);
            household.labor = (household.labor + labor_delta).clamp(0, 100);
            household.trust =
                (household.trust + policy.trust_bonus + class_adjustment / 2).clamp(0, 100);
            household.morale =
                (household.morale + policy.trust_bonus / 2 - labor_delta / 2).clamp(0, 100);
            if shock {
                household.food_security = (household.food_security - 10).clamp(0, 100);
                household.trust = (household.trust - 6).clamp(0, 100);
                trace.record_blocked_turn();
            }
            if policy.festival_cadence > 0 && season % policy.festival_cadence == 0 {
                household.morale = (household.morale + 12).clamp(0, 100);
                household.trust = (household.trust + 5).clamp(0, 100);
            }
            if household.trust < 30 || household.food_security < 25 {
                unrest_events += 1;
                household.labor = (household.labor - 8).clamp(0, 100);
                trace.record_blocked_turn();
            }
            productivity += (household.labor + household.morale + household.food_security) / 12;
        }
    }

    let average_trust = average_household_value(&households, |household| household.trust);
    let average_morale = average_household_value(&households, |household| household.morale);
    let fractured = households
        .iter()
        .filter(|household| household.trust < 25 || household.morale < 25)
        .count() as u32;
    let mut findings = Vec::new();
    if fractured > 0 {
        findings.push(ValidationFinding::warning(
            "household-fracture",
            "docs/evolved-categories.md#3-society-survival",
            "one or more households fell below trust or morale viability",
        ));
    }
    if unrest_events > seasons {
        findings.push(ValidationFinding::warning(
            "recurring-unrest",
            "docs/evolved-categories.md#household-stability",
            "policy generated repeated unrest across the seasonal run",
        ));
    }
    if average_trust < 40.0 {
        findings.push(ValidationFinding::warning(
            "low-trust",
            "docs/original-designs.md#design-003---the-common-granary",
            "the settlement stayed governable only at low trust",
        ));
    }

    HouseholdResult {
        run,
        households,
        seasons,
        unrest_events,
        productivity,
        trace,
        metrics: vec![
            SimulationMetric::new("average_trust", average_trust),
            SimulationMetric::new("average_morale", average_morale),
            SimulationMetric::new("unrest_events", unrest_events as f64),
            SimulationMetric::new("fractured_households", fractured as f64),
            SimulationMetric::new("productivity", productivity as f64),
        ],
        report: ValidationReport {
            subject: "household-stability".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_household_batch(
    seed: &str,
    runs: usize,
    seasons: u32,
    policy: HouseholdPolicy,
) -> Vec<HouseholdResult> {
    (0..runs)
        .map(|idx| simulate_household(&format!("{seed}-{idx}"), seasons, policy))
        .collect()
}

pub(crate) fn simulate_logistics(
    seed: &str,
    days: u32,
    policy: LogisticsPolicy,
) -> LogisticsResult {
    let run = SimulationRun::new("banish", &format!("logistics-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("quartermaster", "logistics-planner");
    let mut delivered = 0;
    let mut demand = 0;
    let mut spoilage = 0;
    let mut bottlenecks = 0;
    let mut service_failures = 0;
    let mut maintenance_debt = 18 - policy.maintenance_bonus;
    let storage_capacity = 90 + policy.storage_bonus;
    let path_capacity = 28 + policy.path_bonus;
    let carrier_capacity = 24 + policy.carrier_bonus;
    let service_capacity = 20 + policy.service_bonus;
    let mut stored = 42;

    for _day in 1..=days {
        trace.record_action();
        let production = 22 + rng.next_bounded(14) as i32;
        let daily_demand = 24 + rng.next_bounded(10) as i32;
        demand += daily_demand;
        stored += production;
        if stored > storage_capacity {
            spoilage += stored - storage_capacity;
            stored = storage_capacity;
        }

        let flow_capacity = path_capacity
            .min(carrier_capacity)
            .min((service_capacity - maintenance_debt / 5).max(4));
        let moved = stored.min(flow_capacity).min(daily_demand);
        delivered += moved;
        stored -= moved;
        if moved < daily_demand {
            bottlenecks += 1;
            trace.record_blocked_turn();
        }
        if moved < daily_demand / 2 {
            service_failures += 1;
        }
        maintenance_debt += 2 + rng.next_bounded(4) as i32 - policy.maintenance_bonus / 3;
        maintenance_debt = maintenance_debt.clamp(0, 80);
    }

    let delivery_rate = percent_of(delivered.max(0) as u32, demand.max(1) as u32);
    let bottleneck_rate = percent_of(bottlenecks, days);
    let service_failure_rate = percent_of(service_failures, days);
    let mut findings = Vec::new();
    if delivery_rate < 75.0 {
        findings.push(ValidationFinding::warning(
            "low-delivery-rate",
            "docs/evolved-categories.md#1-deep-fortress--logistics-machine",
            "logistics flow delivered less than three quarters of settlement demand",
        ));
    }
    if bottleneck_rate > 50.0 {
        findings.push(ValidationFinding::warning(
            "recurring-bottleneck",
            "docs/evolved-categories.md#logistics-flow",
            "path, carrier, storage, or service capacity bottlenecked most days",
        ));
    }
    if maintenance_debt > 55 {
        findings.push(ValidationFinding::warning(
            "maintenance-debt",
            "docs/original-designs.md#design-010---the-last-market-day",
            "deferred maintenance became a hidden drag on service delivery",
        ));
    }

    LogisticsResult {
        run,
        days,
        delivered,
        demand,
        spoilage,
        bottlenecks,
        service_failures,
        maintenance_debt,
        trace,
        metrics: vec![
            SimulationMetric::new("delivery_rate", delivery_rate),
            SimulationMetric::new("bottleneck_rate", bottleneck_rate),
            SimulationMetric::new("spoilage", spoilage as f64),
            SimulationMetric::new("service_failure_rate", service_failure_rate),
            SimulationMetric::new("maintenance_debt", maintenance_debt as f64),
        ],
        report: ValidationReport {
            subject: "logistics-flow".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_logistics_batch(
    seed: &str,
    runs: usize,
    days: u32,
    policy: LogisticsPolicy,
) -> Vec<LogisticsResult> {
    (0..runs)
        .map(|idx| simulate_logistics(&format!("{seed}-{idx}"), days, policy))
        .collect()
}

pub(crate) fn simulate_storm(seed: &str, cycles: u32, policy: StormPolicy) -> StormResult {
    let run = SimulationRun::new("banish", &format!("storm-cycle-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("viceroy", "cycle-planner");
    let mut settlements_completed = 0;
    let mut settlements_abandoned = 0;
    let mut carryover = 24 + policy.carryover_bonus;
    let mut reputation = 30 + policy.reputation_bonus;
    let mut impatience = 24 + policy.impatience_shift;

    for cycle in 1..=cycles {
        trace.record_action();
        let storm_pressure = 18 + cycle as i32 * 4 + rng.next_bounded(18) as i32;
        let preparation = carryover / 2 + reputation / 3 + rng.next_bounded(16) as i32;
        let completion_score = preparation - storm_pressure - impatience / 4;
        if completion_score >= 0 {
            settlements_completed += 1;
            reputation += 10 + policy.reputation_bonus / 4;
            carryover += 8 + policy.carryover_bonus / 3;
            impatience = (impatience - 6).max(0);
        } else if completion_score + policy.salvage_bonus >= -10 {
            settlements_abandoned += 1;
            let salvage = 6 + policy.salvage_bonus + rng.next_bounded(8) as i32;
            carryover += salvage - policy.abandonment_cost;
            reputation -= 4 + policy.abandonment_cost.max(0) / 2;
            impatience += 8 + policy.impatience_shift.max(0);
            trace.record_blocked_turn();
        } else {
            settlements_abandoned += 1;
            carryover = (carryover / 2 + policy.salvage_bonus / 2 - policy.abandonment_cost).max(0);
            reputation -= 12 + policy.abandonment_cost.max(0);
            impatience += 16 + policy.impatience_shift.max(0);
            trace.record_blocked_turn();
        }
        carryover = carryover.clamp(0, 160);
        reputation = reputation.clamp(0, 160);
        impatience = impatience.clamp(0, 160);
    }

    let completion_rate = percent_of(settlements_completed, cycles);
    let abandonment_rate = percent_of(settlements_abandoned, cycles);
    let mut findings = Vec::new();
    if completion_rate < 50.0 {
        findings.push(ValidationFinding::warning(
            "low-cycle-completion",
            "docs/evolved-categories.md#5-storm-cycle--run-settlement",
            "fewer than half of settlement cycles reached completion",
        ));
    }
    if abandonment_rate > 50.0 {
        findings.push(ValidationFinding::warning(
            "abandonment-spiral",
            "docs/original-designs.md#design-007---pilgrim-engine",
            "abandonment became the dominant run outcome",
        ));
    }
    if impatience > reputation {
        findings.push(ValidationFinding::warning(
            "impatience-leads",
            "docs/streams.md#planned-streams",
            "campaign pressure exceeded reputation by the end of the cycle",
        ));
    }

    StormResult {
        run,
        cycles,
        settlements_completed,
        settlements_abandoned,
        carryover,
        reputation,
        impatience,
        trace,
        metrics: vec![
            SimulationMetric::new("completion_rate", completion_rate),
            SimulationMetric::new("abandonment_rate", abandonment_rate),
            SimulationMetric::new("carryover", carryover as f64),
            SimulationMetric::new("reputation", reputation as f64),
            SimulationMetric::new("impatience", impatience as f64),
        ],
        report: ValidationReport {
            subject: "storm-cycle".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_storm_batch(
    seed: &str,
    runs: usize,
    cycles: u32,
    policy: StormPolicy,
) -> Vec<StormResult> {
    (0..runs)
        .map(|idx| simulate_storm(&format!("{seed}-{idx}"), cycles, policy))
        .collect()
}

pub(crate) fn simulate_story(seed: &str, chapters: u32, policy: StoryPolicy) -> StoryResult {
    let run = SimulationRun::new("banish", &format!("story-colony-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("chronicler", "story-director");
    let mut colonists = vec![
        ColonistState {
            id: "C1",
            role: "grower",
            bond: 52,
            stress: 34,
            scars: 0,
            memories: 1,
        },
        ColonistState {
            id: "C2",
            role: "builder",
            bond: 48,
            stress: 38,
            scars: 1,
            memories: 1,
        },
        ColonistState {
            id: "C3",
            role: "scout",
            bond: 44,
            stress: 42,
            scars: 0,
            memories: 2,
        },
        ColonistState {
            id: "C4",
            role: "healer",
            bond: 58,
            stress: 32,
            scars: 0,
            memories: 1,
        },
    ];
    let mut memorable_events = 0;
    let mut harm_events = 0;
    let mut continuity = 34 + policy.memory_bonus;

    for chapter in 1..=chapters {
        trace.record_action();
        let incident_pressure =
            32 + chapter as i32 * 3 + policy.spotlight_risk - policy.event_buffer;
        let incident = rng.percent_chance(incident_pressure.clamp(5, 90) as u32);
        let focus = rng.next_bounded(colonists.len() as u32) as usize;
        let support = ((focus + 1) % colonists.len()).min(colonists.len() - 1);

        if incident {
            memorable_events += 1;
            trace.record_blocked_turn();
            let stress_delta = 12 + rng.next_bounded(14) as i32 + policy.spotlight_risk / 2
                - policy.event_buffer / 4;
            colonists[focus].stress = (colonists[focus].stress + stress_delta).clamp(0, 100);
            colonists[focus].memories =
                (colonists[focus].memories + 1 + policy.memory_bonus / 6).clamp(0, 100);
            if colonists[focus].stress > 72 {
                harm_events += 1;
                colonists[focus].scars =
                    (colonists[focus].scars + 1 - policy.scar_recovery / 8).clamp(0, 20);
                colonists[focus].bond = (colonists[focus].bond - 8).clamp(0, 100);
            }
            colonists[support].bond =
                (colonists[support].bond + 4 + policy.bond_bonus / 3).clamp(0, 100);
            continuity += 3 + policy.memory_bonus / 3;
        } else {
            for colonist in &mut colonists {
                colonist.bond = (colonist.bond + 2 + policy.bond_bonus / 4).clamp(0, 100);
                colonist.stress = (colonist.stress - 4 - policy.scar_recovery / 4).clamp(0, 100);
            }
            continuity += 1 + policy.memory_bonus / 5;
        }

        for colonist in &mut colonists {
            colonist.bond = (colonist.bond + policy.bond_bonus / 4).clamp(0, 100);
            colonist.stress =
                (colonist.stress - policy.scar_recovery / 3 + colonist.scars).clamp(0, 100);
            if colonist.bond > 70 && colonist.stress < 60 {
                colonist.memories = (colonist.memories + 1).clamp(0, 100);
                continuity += 1;
            }
        }
        continuity = continuity.clamp(0, 180);
    }

    let average_bond = average_colonist_value(&colonists, |colonist| colonist.bond);
    let average_stress = average_colonist_value(&colonists, |colonist| colonist.stress);
    let harm_rate = percent_of(harm_events, chapters);
    let mut findings = Vec::new();
    if memorable_events == 0 {
        findings.push(ValidationFinding::warning(
            "flat-colony-story",
            "docs/evolved-categories.md#4-story-colony",
            "the colony produced no memorable incident pressure",
        ));
    }
    if harm_rate > 50.0 {
        findings.push(ValidationFinding::warning(
            "harm-dominates-story",
            "docs/evolved-categories.md#4-story-colony",
            "story pressure was mostly expressed as colonist harm",
        ));
    }
    if average_bond < 45.0 {
        findings.push(ValidationFinding::warning(
            "weak-colony-bonds",
            "docs/world-builder-rubric.md#population-individuality",
            "colonist relationships did not become a useful story substrate",
        ));
    }
    if continuity < 55 {
        findings.push(ValidationFinding::warning(
            "low-continuity",
            "docs/original-designs.md#design-006---lantern-census",
            "events did not accumulate enough shared memory for continuity",
        ));
    }

    StoryResult {
        run,
        chapters,
        colonists,
        memorable_events,
        harm_events,
        continuity,
        trace,
        metrics: vec![
            SimulationMetric::new("memorable_events", memorable_events as f64),
            SimulationMetric::new("harm_rate", harm_rate),
            SimulationMetric::new("average_bond", average_bond),
            SimulationMetric::new("average_stress", average_stress),
            SimulationMetric::new("continuity", continuity as f64),
        ],
        report: ValidationReport {
            subject: "story-colony".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_story_batch(
    seed: &str,
    runs: usize,
    chapters: u32,
    policy: StoryPolicy,
) -> Vec<StoryResult> {
    (0..runs)
        .map(|idx| simulate_story(&format!("{seed}-{idx}"), chapters, policy))
        .collect()
}

pub(crate) fn simulate_pilgrim(
    seed: &str,
    migrations: u32,
    policy: PilgrimPolicy,
) -> PilgrimResult {
    let run = SimulationRun::new("banish", &format!("pilgrim-engine-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("caravan", "migration-planner");
    let mut packed = 18 + policy.pack_bonus;
    let mut permanent = 10 + policy.anchor_bonus;
    let mut abandoned = 0;
    let mut identity = 42 + policy.anchor_bonus / 2;
    let mut cargo = 46 + policy.pack_bonus;
    let mut strain = 26 + policy.strain_shift;

    for migration in 1..=migrations {
        trace.record_action();
        let terrain_drag = 30 + migration as i32 * 5 + rng.next_bounded(22) as i32;
        let carrying_capacity = cargo + packed / 2 + policy.pace_bonus - strain / 4;
        if carrying_capacity >= terrain_drag {
            packed += 5 + policy.pack_bonus / 4;
            permanent += 3 + policy.anchor_bonus / 5;
            identity += 7 + policy.anchor_bonus / 4;
            cargo += 6 + policy.salvage_bonus / 4;
            strain = (strain + terrain_drag / 8 - policy.pace_bonus / 2).clamp(0, 140);
        } else if carrying_capacity + policy.salvage_bonus >= terrain_drag - 12 {
            let salvage = 7 + policy.salvage_bonus + rng.next_bounded(9) as i32;
            abandoned += 2;
            packed += 2 + policy.pack_bonus / 5;
            permanent += 1 + policy.anchor_bonus / 6;
            identity += 2 + policy.anchor_bonus / 5;
            cargo += salvage;
            strain += 7 + policy.strain_shift.max(0);
            trace.record_blocked_turn();
        } else {
            abandoned += 5;
            packed = (packed - 4 + policy.pack_bonus / 6).max(0);
            permanent = (permanent - 2 + policy.anchor_bonus / 8).max(0);
            identity -= 10;
            cargo = (cargo / 2 + policy.salvage_bonus / 2).max(0);
            strain += 16 + policy.strain_shift.max(0);
            trace.record_blocked_turn();
        }
        identity = identity.clamp(0, 180);
        cargo = cargo.clamp(0, 180);
        packed = packed.clamp(0, 180);
        permanent = permanent.clamp(0, 180);
        strain = strain.clamp(0, 180);
    }

    let structures = (packed + permanent + abandoned).max(1);
    let abandonment_rate = abandoned as f64 * 100.0 / structures as f64;
    let permanence_rate = permanent as f64 * 100.0 / structures as f64;
    let mut findings = Vec::new();
    if identity < 55 {
        findings.push(ValidationFinding::warning(
            "weak-caravan-identity",
            "docs/original-designs.md#design-007---pilgrim-engine",
            "the moving settlement did not retain a strong identity across migrations",
        ));
    }
    if abandonment_rate > 35.0 {
        findings.push(ValidationFinding::warning(
            "abandonment-dominates",
            "docs/streams.md#current-interpretation",
            "too much of the settlement identity was lost as abandoned structure",
        ));
    }
    if strain > 80 {
        findings.push(ValidationFinding::warning(
            "migration-strain",
            "PRODUCT_PLAN.md#prototype-selection",
            "migration strain became the dominant prototype pressure",
        ));
    }

    PilgrimResult {
        run,
        migrations,
        packed,
        permanent,
        abandoned,
        identity,
        cargo,
        strain,
        trace,
        metrics: vec![
            SimulationMetric::new("identity", identity as f64),
            SimulationMetric::new("cargo", cargo as f64),
            SimulationMetric::new("strain", strain as f64),
            SimulationMetric::new("abandonment_rate", abandonment_rate),
            SimulationMetric::new("permanence_rate", permanence_rate),
        ],
        report: ValidationReport {
            subject: "pilgrim-engine".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_pilgrim_batch(
    seed: &str,
    runs: usize,
    migrations: u32,
    policy: PilgrimPolicy,
) -> Vec<PilgrimResult> {
    (0..runs)
        .map(|idx| simulate_pilgrim(&format!("{seed}-{idx}"), migrations, policy))
        .collect()
}

pub(crate) fn simulate_market(seed: &str, seasons: u32, policy: MarketPolicy) -> MarketResult {
    let run = SimulationRun::new("banish", &format!("last-market-day-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("market-council", "distribution-planner");
    let households = 18;
    let mut served_households = 0;
    let mut hidden_shortages = 0;
    let mut demanded_households = 0;
    let mut rumors = 6;
    let mut hoarding = 8 + policy.hoard_pressure.max(0);
    let mut trust = 54 + policy.transparency_bonus / 2;
    let mut stores = 72 + policy.ration_bonus;

    for season in 1..=seasons {
        trace.record_action();
        let market_capacity = 10 + policy.cadence_bonus / 2 + policy.ration_bonus / 3
            - hoarding / 5
            + rng.next_bounded(7) as i32;
        let demand = households + season as i32 + rng.next_bounded(8) as i32;
        demanded_households += demand;
        let served = market_capacity.min(demand).min(stores.max(0));
        served_households += served.max(0);
        stores += 18 + rng.next_bounded(14) as i32 - demand / 2;
        stores -= served / 2;

        let unserved = (demand - served).max(0);
        if unserved > 0 {
            hidden_shortages += (unserved - policy.transparency_bonus / 4).max(0);
            rumors += unserved / 2 + 2 - policy.rumor_control / 4;
            hoarding += unserved / 3 + policy.hoard_pressure.max(0);
            trust -= 5 + unserved / 3;
            trace.record_blocked_turn();
        } else {
            trust += 5 + policy.transparency_bonus / 5;
            rumors -= 2 + policy.rumor_control / 5;
            hoarding += policy.hoard_pressure;
        }

        if stores < 20 {
            hidden_shortages += 2;
            rumors += 3 - policy.rumor_control / 6;
            trust -= 4;
            trace.record_blocked_turn();
        }
        if season % 2 == 0 {
            stores += policy.ration_bonus / 2;
            trust += policy.transparency_bonus / 6;
        }
        stores = stores.clamp(0, 160);
        rumors = rumors.clamp(0, 140);
        hoarding = hoarding.clamp(0, 140);
        trust = trust.clamp(0, 140);
    }

    let total_demand = demanded_households.max(1);
    let service_rate = served_households as f64 * 100.0 / total_demand.max(1) as f64;
    let hidden_shortage_rate = hidden_shortages as f64 * 100.0 / total_demand.max(1) as f64;
    let mut findings = Vec::new();
    if service_rate < 75.0 {
        findings.push(ValidationFinding::warning(
            "low-market-service",
            "docs/original-designs.md#design-010---the-last-market-day",
            "market cadence failed to serve enough households",
        ));
    }
    if hidden_shortage_rate > 20.0 {
        findings.push(ValidationFinding::warning(
            "hidden-shortages",
            "docs/prototypes.md#active-prototypes",
            "unseen shortages became a major distribution failure",
        ));
    }
    if rumors > trust {
        findings.push(ValidationFinding::warning(
            "rumor-market",
            "PRODUCT_PLAN.md#prototype-selection",
            "rumors exceeded trust and began driving market behavior",
        ));
    }

    MarketResult {
        run,
        seasons,
        served_households,
        demanded_households,
        hidden_shortages,
        rumors,
        hoarding,
        trust,
        trace,
        metrics: vec![
            SimulationMetric::new("service_rate", service_rate),
            SimulationMetric::new("hidden_shortage_rate", hidden_shortage_rate),
            SimulationMetric::new("rumors", rumors as f64),
            SimulationMetric::new("hoarding", hoarding as f64),
            SimulationMetric::new("trust", trust as f64),
        ],
        report: ValidationReport {
            subject: "last-market-day".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_market_batch(
    seed: &str,
    runs: usize,
    seasons: u32,
    policy: MarketPolicy,
) -> Vec<MarketResult> {
    (0..runs)
        .map(|idx| simulate_market(&format!("{seed}-{idx}"), seasons, policy))
        .collect()
}

pub(crate) fn simulate_granary(seed: &str, seasons: u32, policy: GranaryPolicy) -> GranaryResult {
    let run = SimulationRun::new("banish", &format!("common-granary-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("granary-council", "hamlet-steward");
    let hamlets = 5;
    let mut shared_store = 70 + policy.reserve_bonus;
    let mut hamlet_trust = 52 + policy.council_bonus;
    let mut contributed = 0;
    let mut expected = 0;
    let mut withdrawal_pressure = 8;
    let mut free_riding = 5 + policy.free_ride_pressure.max(0);
    let mut spoilage = 0;

    for season in 1..=seasons {
        trace.record_action();
        let harvest = 36 + rng.next_bounded(24) as i32 + policy.share_bonus;
        let target_contribution = hamlets * (9 + season as i32 / 2);
        let actual_contribution =
            (harvest + policy.share_bonus + hamlet_trust / 6 - free_riding / 2).max(0);
        expected += target_contribution;
        contributed += actual_contribution.min(target_contribution + policy.share_bonus.max(0));
        shared_store += actual_contribution;

        let demand = hamlets * (12 + rng.next_bounded(5) as i32);
        let withdrawals = demand + withdrawal_pressure / 3 - policy.reserve_bonus / 4;
        shared_store -= withdrawals;
        if shared_store < 0 {
            withdrawal_pressure += shared_store.abs() / 2 + 6;
            hamlet_trust -= 8;
            free_riding += 4 + policy.free_ride_pressure.max(0);
            shared_store = 0;
            trace.record_blocked_turn();
        } else {
            hamlet_trust += 4 + policy.council_bonus / 4;
            withdrawal_pressure = (withdrawal_pressure - 3 - policy.audit_bonus / 5).max(0);
            free_riding += policy.free_ride_pressure - policy.audit_bonus / 4;
        }

        if shared_store > 150 + policy.reserve_bonus {
            let loss = shared_store - (150 + policy.reserve_bonus);
            spoilage += loss;
            shared_store -= loss;
        }
        if rng.percent_chance(18) {
            withdrawal_pressure += 5;
            hamlet_trust -= 3 - policy.council_bonus / 6;
            trace.record_blocked_turn();
        }
        shared_store = shared_store.clamp(0, 220);
        hamlet_trust = hamlet_trust.clamp(0, 160);
        withdrawal_pressure = withdrawal_pressure.clamp(0, 160);
        free_riding = free_riding.clamp(0, 160);
    }

    let contribution_rate = contributed as f64 * 100.0 / expected.max(1) as f64;
    let mut findings = Vec::new();
    if contribution_rate < 75.0 {
        findings.push(ValidationFinding::warning(
            "low-granary-contribution",
            "docs/original-designs.md#design-003---the-common-granary",
            "hamlets did not contribute enough to keep shared storage legitimate",
        ));
    }
    if hamlet_trust < 45 {
        findings.push(ValidationFinding::warning(
            "granary-trust-collapse",
            "docs/prototypes.md#active-prototypes",
            "shared storage survived only with weak hamlet trust",
        ));
    }
    if free_riding > 35 {
        findings.push(ValidationFinding::warning(
            "free-riding-pressure",
            "PRODUCT_PLAN.md#active-prototypes",
            "free-riding became a major threat to the common store",
        ));
    }

    GranaryResult {
        run,
        seasons,
        shared_store,
        hamlet_trust,
        contribution_rate,
        withdrawal_pressure,
        free_riding,
        spoilage,
        trace,
        metrics: vec![
            SimulationMetric::new("shared_store", shared_store as f64),
            SimulationMetric::new("hamlet_trust", hamlet_trust as f64),
            SimulationMetric::new("contribution_rate", contribution_rate),
            SimulationMetric::new("withdrawal_pressure", withdrawal_pressure as f64),
            SimulationMetric::new("free_riding", free_riding as f64),
            SimulationMetric::new("spoilage", spoilage as f64),
        ],
        report: ValidationReport {
            subject: "common-granary".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_granary_batch(
    seed: &str,
    runs: usize,
    seasons: u32,
    policy: GranaryPolicy,
) -> Vec<GranaryResult> {
    (0..runs)
        .map(|idx| simulate_granary(&format!("{seed}-{idx}"), seasons, policy))
        .collect()
}

pub(crate) fn simulate_lantern(seed: &str, nights: u32, policy: LanternPolicy) -> LanternResult {
    let run = SimulationRun::new("banish", &format!("lantern-census-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("lamp-warden", "census-planner");
    let households = 24;
    let mut lit_households = 16 + policy.oil_bonus / 3;
    let mut visible_households = 0;
    let mut missed_services = 0;
    let mut accurate_counts = 0;
    let mut trust = 50 + policy.trust_bonus;
    let mut oil = 58 + policy.oil_bonus;

    for night in 1..=nights {
        trace.record_action();
        let weather_drag = 8 + rng.next_bounded(12) as i32 + night as i32 / 2;
        let upkeep = 10 + policy.upkeep_burden + weather_drag / 3;
        oil -= upkeep;
        let relit = (policy.oil_bonus / 2 + policy.service_bonus / 3 + trust / 12).max(0);
        lit_households += relit - weather_drag / 2;
        if oil < 0 {
            lit_households += oil / 3;
            trust -= 4;
            oil = 0;
            trace.record_blocked_turn();
        }
        lit_households = lit_households.clamp(0, households);
        visible_households += lit_households;

        let census_noise = rng.next_bounded(8) as i32 - policy.census_bonus / 4;
        let counted =
            (lit_households + policy.census_bonus / 3 - census_noise).clamp(0, households);
        accurate_counts += counted;
        let invisible = households - counted;
        if invisible > 0 {
            missed_services += (invisible - policy.service_bonus / 4).max(0);
            trust -= invisible / 3;
            trace.record_blocked_turn();
        } else {
            trust += 3 + policy.trust_bonus / 4;
        }
        oil += 9 + rng.next_bounded(8) as i32 + policy.oil_bonus / 4;
        trust = trust.clamp(0, 140);
        oil = oil.clamp(0, 140);
    }

    let possible_household_nights = households * nights as i32;
    let visibility_rate = visible_households as f64 * 100.0 / possible_household_nights as f64;
    let missed_service_rate = missed_services as f64 * 100.0 / possible_household_nights as f64;
    let lantern_uptime = visibility_rate;
    let census_accuracy = accurate_counts as f64 * 100.0 / possible_household_nights as f64;
    let mut findings = Vec::new();
    if visibility_rate < 75.0 {
        findings.push(ValidationFinding::warning(
            "low-household-visibility",
            "docs/original-designs.md#design-006---lantern-census",
            "too many households became invisible to planners",
        ));
    }
    if missed_service_rate > 20.0 {
        findings.push(ValidationFinding::warning(
            "missed-services",
            "docs/prototypes.md#legible-loss-thesis",
            "invisible households missed too many services",
        ));
    }
    if trust < 45 {
        findings.push(ValidationFinding::warning(
            "census-distrust",
            "PRODUCT_PLAN.md#prototype-thesis-legible-loss",
            "the lantern census revealed households without preserving trust",
        ));
    }

    LanternResult {
        run,
        nights,
        visible_households,
        total_households: possible_household_nights,
        missed_services,
        lantern_uptime,
        census_accuracy,
        trust,
        trace,
        metrics: vec![
            SimulationMetric::new("visibility_rate", visibility_rate),
            SimulationMetric::new("missed_service_rate", missed_service_rate),
            SimulationMetric::new("lantern_uptime", lantern_uptime),
            SimulationMetric::new("census_accuracy", census_accuracy),
            SimulationMetric::new("trust", trust as f64),
        ],
        report: ValidationReport {
            subject: "lantern-census".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_lantern_batch(
    seed: &str,
    runs: usize,
    nights: u32,
    policy: LanternPolicy,
) -> Vec<LanternResult> {
    (0..runs)
        .map(|idx| simulate_lantern(&format!("{seed}-{idx}"), nights, policy))
        .collect()
}

pub(crate) fn simulate_orchard(seed: &str, years: u32, policy: OrchardPolicy) -> OrchardResult {
    let run = SimulationRun::new("banish", &format!("orchard-law-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("orchard-council", "law-gardener");
    let mut orchard_maturity = 12 + policy.maturity_bonus;
    let mut law_legitimacy = 46 + policy.legitimacy_bonus;
    let mut food_yield = 18 + policy.food_bonus;
    let mut repeal_cost = 8;
    let mut civic_memory = 24 + policy.memory_bonus;
    let mut blight_events = 0;

    for year in 1..=years {
        trace.record_action();
        let blight_chance = (18 + policy.blight_risk - orchard_maturity / 12).clamp(2, 75) as u32;
        if rng.percent_chance(blight_chance) {
            blight_events += 1;
            orchard_maturity -= 6;
            food_yield -= 5;
            law_legitimacy -= 4;
            trace.record_blocked_turn();
        } else {
            orchard_maturity += 5 + policy.maturity_bonus / 5;
            food_yield += 4 + policy.food_bonus / 4;
            civic_memory += 3 + policy.memory_bonus / 4;
        }

        if year % 3 == 0 {
            law_legitimacy += policy.legitimacy_bonus / 3 + orchard_maturity / 20;
            repeal_cost += 3 + civic_memory / 30;
        }
        if food_yield < 25 {
            law_legitimacy -= 5;
            civic_memory -= 2;
            trace.record_blocked_turn();
        }
        orchard_maturity = orchard_maturity.clamp(0, 180);
        law_legitimacy = law_legitimacy.clamp(0, 180);
        food_yield = food_yield.clamp(0, 180);
        repeal_cost = repeal_cost.clamp(0, 140);
        civic_memory = civic_memory.clamp(0, 180);
    }

    let blight_rate = percent_of(blight_events, years);
    let mut findings = Vec::new();
    if law_legitimacy < 60 {
        findings.push(ValidationFinding::warning(
            "weak-law-legitimacy",
            "docs/original-designs.md#design-008---orchard-law",
            "orchard law did not become legitimate enough to preserve civic memory",
        ));
    }
    if repeal_cost > 75 {
        findings.push(ValidationFinding::warning(
            "law-too-sticky",
            "docs/prototypes.md#orchard-law-interpretation",
            "law memory became so durable that changing course may be too expensive",
        ));
    }
    if blight_rate > 35.0 {
        findings.push(ValidationFinding::warning(
            "orchard-blight",
            "PRODUCT_PLAN.md#prototype-thesis-legible-loss",
            "ecological risk repeatedly damaged law and food together",
        ));
    }

    OrchardResult {
        run,
        years,
        orchard_maturity,
        law_legitimacy,
        food_yield,
        repeal_cost,
        civic_memory,
        blight_events,
        trace,
        metrics: vec![
            SimulationMetric::new("orchard_maturity", orchard_maturity as f64),
            SimulationMetric::new("law_legitimacy", law_legitimacy as f64),
            SimulationMetric::new("food_yield", food_yield as f64),
            SimulationMetric::new("repeal_cost", repeal_cost as f64),
            SimulationMetric::new("civic_memory", civic_memory as f64),
            SimulationMetric::new("blight_rate", blight_rate),
        ],
        report: ValidationReport {
            subject: "orchard-law".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_orchard_batch(
    seed: &str,
    runs: usize,
    years: u32,
    policy: OrchardPolicy,
) -> Vec<OrchardResult> {
    (0..runs)
        .map(|idx| simulate_orchard(&format!("{seed}-{idx}"), years, policy))
        .collect()
}

pub(crate) fn simulate_blacksoil(
    seed: &str,
    years: u32,
    policy: BlacksoilPolicy,
) -> BlacksoilResult {
    let run = SimulationRun::new(
        "banish",
        &format!("blacksoil-compact-{}", policy.name),
        seed,
    );
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("mine-council", "compact-steward");
    let mut ore_surplus = 28 + policy.extraction_bonus;
    let mut soil_toxicity = 18 + policy.delay_risk.max(0);
    let mut farm_yield = 70;
    let mut remediation_labor = 12 + policy.remediation_bonus;
    let mut compact_trust = 38 + policy.vote_bonus + policy.ledger_bonus / 2;
    let mut food_debt = 8;
    let mut crisis_years = 0;

    for year in 1..=years {
        trace.record_action();
        let ore_push = 9 + policy.extraction_bonus / 3 + rng.next_bounded(6) as i32;
        let voted_labor = 4 + policy.vote_bonus / 4 + policy.ledger_bonus / 5;
        let remediation = remediation_labor + voted_labor + policy.remediation_bonus / 3;
        ore_surplus += ore_push - remediation / 5;
        soil_toxicity += (ore_push + policy.delay_risk - remediation / 4).max(-12);
        farm_yield += remediation / 4 - soil_toxicity / 12;
        compact_trust += policy.vote_bonus / 4 + policy.ledger_bonus / 4 - soil_toxicity / 18;
        remediation_labor += policy.vote_bonus / 5 + policy.remediation_bonus / 6;

        if year % 4 == 0 {
            compact_trust += policy.ledger_bonus / 3;
            ore_surplus -= 4;
        }
        if farm_yield < 52 || soil_toxicity > 78 {
            crisis_years += 1;
            food_debt += (58 - farm_yield).max(4) + soil_toxicity / 16;
            compact_trust -= 8;
            trace.record_blocked_turn();
        } else {
            food_debt -= 5 + remediation / 12;
            compact_trust += 3;
        }

        ore_surplus = ore_surplus.clamp(0, 190);
        soil_toxicity = soil_toxicity.clamp(0, 160);
        farm_yield = farm_yield.clamp(0, 160);
        remediation_labor = remediation_labor.clamp(0, 150);
        compact_trust = compact_trust.clamp(0, 170);
        food_debt = food_debt.clamp(0, 180);
    }

    let crisis_rate = percent_of(crisis_years, years);
    let mut findings = Vec::new();
    if soil_toxicity > 70 {
        findings.push(ValidationFinding::warning(
            "soil-debt-high",
            "docs/original-designs.md#design-009---blacksoil-compact",
            "mining prosperity accumulated more soil debt than the compact could repair",
        ));
    }
    if compact_trust < 60 {
        findings.push(ValidationFinding::warning(
            "compact-trust-low",
            "docs/prototypes.md#blacksoil-compact-interpretation",
            "citizens did not trust remediation votes enough to sustain the compact",
        ));
    }
    if food_debt > 55 {
        findings.push(ValidationFinding::warning(
            "food-debt-high",
            "PRODUCT_PLAN.md#prototype-thesis-legible-loss",
            "industrial surplus turned into future food debt",
        ));
    }

    BlacksoilResult {
        run,
        years,
        ore_surplus,
        soil_toxicity,
        farm_yield,
        remediation_labor,
        compact_trust,
        food_debt,
        crisis_years,
        trace,
        metrics: vec![
            SimulationMetric::new("ore_surplus", ore_surplus as f64),
            SimulationMetric::new("soil_toxicity", soil_toxicity as f64),
            SimulationMetric::new("farm_yield", farm_yield as f64),
            SimulationMetric::new("remediation_labor", remediation_labor as f64),
            SimulationMetric::new("compact_trust", compact_trust as f64),
            SimulationMetric::new("food_debt", food_debt as f64),
            SimulationMetric::new("crisis_rate", crisis_rate),
        ],
        report: ValidationReport {
            subject: "blacksoil-compact".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_blacksoil_batch(
    seed: &str,
    runs: usize,
    years: u32,
    policy: BlacksoilPolicy,
) -> Vec<BlacksoilResult> {
    (0..runs)
        .map(|idx| simulate_blacksoil(&format!("{seed}-{idx}"), years, policy))
        .collect()
}

pub(crate) fn simulate_salt(seed: &str, years: u32, policy: SaltPolicy) -> SaltResult {
    let run = SimulationRun::new("banish", &format!("salt-year-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("coast-council", "salt-reader");
    let mut storm_yield = 24 + policy.storm_harvest_bonus;
    let mut salt_exposure = 22 + policy.exposure_risk.max(0);
    let mut field_fertility = 62;
    let mut drainage_labor = 10 + policy.drainage_bonus;
    let mut seed_reserve = 18 + policy.seed_reserve_bonus;
    let mut recovery_memory = 20 + policy.rotation_bonus;
    let mut ruined_fields = 0;

    for year in 1..=years {
        trace.record_action();
        let storm_force =
            8 + policy.storm_harvest_bonus / 4 + policy.exposure_risk + rng.next_bounded(10) as i32;
        let drainage = drainage_labor + policy.drainage_bonus / 2 + recovery_memory / 10;
        let rotation = policy.rotation_bonus + seed_reserve / 12;

        storm_yield += storm_force.max(0) + field_fertility / 16;
        salt_exposure += storm_force + policy.exposure_risk - drainage / 3 - rotation / 3;
        field_fertility += storm_force / 4 + rotation / 3 - salt_exposure / 12;
        seed_reserve +=
            field_fertility / 18 + policy.seed_reserve_bonus / 4 - storm_force.max(0) / 6;
        drainage_labor += policy.drainage_bonus / 5 + rotation / 6;

        if year % 3 == 0 {
            recovery_memory += policy.rotation_bonus / 3 + seed_reserve / 20;
        }
        if salt_exposure > 72 || field_fertility < 45 {
            ruined_fields += 1;
            field_fertility -= 12;
            seed_reserve -= 8;
            recovery_memory += 2;
            trace.record_blocked_turn();
        } else {
            recovery_memory += 3;
        }

        storm_yield = storm_yield.clamp(0, 190);
        salt_exposure = salt_exposure.clamp(0, 160);
        field_fertility = field_fertility.clamp(0, 170);
        drainage_labor = drainage_labor.clamp(0, 150);
        seed_reserve = seed_reserve.clamp(0, 150);
        recovery_memory = recovery_memory.clamp(0, 160);
    }

    let ruined_field_rate = percent_of(ruined_fields, years);
    let mut findings = Vec::new();
    if salt_exposure > 55 {
        findings.push(ValidationFinding::warning(
            "salt-exposure-high",
            "docs/original-designs.md#design-005---salt-year",
            "storm fertility became salt debt faster than fields could recover",
        ));
    }
    if seed_reserve < 35 {
        findings.push(ValidationFinding::warning(
            "seed-reserve-low",
            "docs/prototypes.md#salt-year-interpretation",
            "coastal fields lack enough seed reserve to make recovery strategic",
        ));
    }
    if ruined_field_rate > 35.0 {
        findings.push(ValidationFinding::warning(
            "fields-ruined",
            "PRODUCT_PLAN.md#prototype-thesis-legible-loss",
            "too many storm years turned productive disaster into unrecoverable field loss",
        ));
    }

    SaltResult {
        run,
        years,
        storm_yield,
        salt_exposure,
        field_fertility,
        drainage_labor,
        seed_reserve,
        recovery_memory,
        ruined_fields,
        trace,
        metrics: vec![
            SimulationMetric::new("storm_yield", storm_yield as f64),
            SimulationMetric::new("salt_exposure", salt_exposure as f64),
            SimulationMetric::new("field_fertility", field_fertility as f64),
            SimulationMetric::new("drainage_labor", drainage_labor as f64),
            SimulationMetric::new("seed_reserve", seed_reserve as f64),
            SimulationMetric::new("recovery_memory", recovery_memory as f64),
            SimulationMetric::new("ruined_field_rate", ruined_field_rate),
        ],
        report: ValidationReport {
            subject: "salt-year".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_salt_batch(
    seed: &str,
    runs: usize,
    years: u32,
    policy: SaltPolicy,
) -> Vec<SaltResult> {
    (0..runs)
        .map(|idx| simulate_salt(&format!("{seed}-{idx}"), years, policy))
        .collect()
}

pub(crate) fn simulate_lowland(seed: &str, years: u32, policy: LowlandPolicy) -> LowlandResult {
    let run = SimulationRun::new("banish", &format!("lowland-bell-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("flood-council", "bell-warden");
    let mut warning_lead = 12 + policy.bell_lead_bonus;
    let mut evacuation_capacity = 18 + policy.evacuation_bonus;
    let mut mobile_stockpiles = 20 + policy.stockpile_bonus;
    let mut goods_saved = 18;
    let mut flood_loss = 34 - policy.wall_bias / 3;
    let mut recovery_memory = 18 + policy.recovery_bonus;
    let mut stranded_events = 0;

    for year in 1..=years {
        trace.record_action();
        let spring_surge = if year % 4 == 0 { 8 } else { 0 };
        let flood_force = 18 + spring_surge + rng.next_bounded(16) as i32 - policy.wall_bias / 4;
        let warning = warning_lead + policy.bell_lead_bonus / 3 + recovery_memory / 12;
        let evacuation = evacuation_capacity + policy.evacuation_bonus / 3 + warning / 4;
        let movable_goods = mobile_stockpiles + policy.stockpile_bonus / 2 + warning / 5;
        let saved = (evacuation + movable_goods + warning - flood_force).max(0);

        goods_saved += saved / 4;
        flood_loss += flood_force + policy.wall_bias / 5 + 6 - saved / 4;
        recovery_memory += policy.recovery_bonus / 3 + saved / 12;
        warning_lead += policy.bell_lead_bonus / 5 + recovery_memory / 24;
        evacuation_capacity += policy.evacuation_bonus / 5 + recovery_memory / 26;
        mobile_stockpiles += policy.stockpile_bonus / 5 + recovery_memory / 28;

        if saved + warning / 2 < flood_force || warning < 22 {
            stranded_events += 1;
            recovery_memory += 2;
            goods_saved -= 4;
            trace.record_blocked_turn();
        } else {
            flood_loss -= 6;
        }

        warning_lead = warning_lead.clamp(0, 150);
        evacuation_capacity = evacuation_capacity.clamp(0, 170);
        mobile_stockpiles = mobile_stockpiles.clamp(0, 170);
        goods_saved = goods_saved.clamp(0, 190);
        flood_loss = flood_loss.clamp(0, 190);
        recovery_memory = recovery_memory.clamp(0, 160);
    }

    let stranded_rate = percent_of(stranded_events, years);
    let mut findings = Vec::new();
    if warning_lead < 35 {
        findings.push(ValidationFinding::warning(
            "warning-lead-low",
            "docs/original-designs.md#design-002---lowland-bell",
            "bells did not create enough lead time before flood losses arrived",
        ));
    }
    if flood_loss > 65 {
        findings.push(ValidationFinding::warning(
            "flood-loss-high",
            "docs/prototypes.md#lowland-bell-interpretation",
            "flood response saved too little mobile stock before water rose",
        ));
    }
    if stranded_rate > 35.0 {
        findings.push(ValidationFinding::warning(
            "stranded-districts",
            "PRODUCT_PLAN.md#prototype-thesis-legible-loss",
            "too many districts were stranded instead of partially recoverable",
        ));
    }

    LowlandResult {
        run,
        years,
        warning_lead,
        evacuation_capacity,
        mobile_stockpiles,
        goods_saved,
        flood_loss,
        recovery_memory,
        stranded_events,
        trace,
        metrics: vec![
            SimulationMetric::new("warning_lead", warning_lead as f64),
            SimulationMetric::new("evacuation_capacity", evacuation_capacity as f64),
            SimulationMetric::new("mobile_stockpiles", mobile_stockpiles as f64),
            SimulationMetric::new("goods_saved", goods_saved as f64),
            SimulationMetric::new("flood_loss", flood_loss as f64),
            SimulationMetric::new("recovery_memory", recovery_memory as f64),
            SimulationMetric::new("stranded_rate", stranded_rate),
        ],
        report: ValidationReport {
            subject: "lowland-bell".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_lowland_batch(
    seed: &str,
    runs: usize,
    years: u32,
    policy: LowlandPolicy,
) -> Vec<LowlandResult> {
    (0..runs)
        .map(|idx| simulate_lowland(&format!("{seed}-{idx}"), years, policy))
        .collect()
}

pub(crate) fn simulate_hearthline(
    seed: &str,
    winters: u32,
    policy: HearthlinePolicy,
) -> HearthlineResult {
    let run = SimulationRun::new("banish", &format!("hearthline-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("winter-council", "hearth-keeper");
    let mut connected_homes = 28 + policy.connector_bonus;
    let mut heated_rooms = 10 + policy.public_room_bonus;
    let mut fuel_buffer = 24 + policy.fuel_share_bonus;
    let mut travel_exposure = 42 + policy.sprawl_risk;
    let mut civic_warmth = 24 + policy.public_room_bonus / 2;
    let mut cold_breaks = 0;

    for winter in 1..=winters {
        trace.record_action();
        let cold_snap = 16 + rng.next_bounded(16) as i32 + if winter % 3 == 0 { 8 } else { 0 };
        let maintenance = policy.maintenance_bonus + connected_homes / 10 + heated_rooms / 8;
        let shared_heat = heated_rooms + policy.public_room_bonus / 2 + fuel_buffer / 6;
        let network_heat = connected_homes + policy.connector_bonus + maintenance;

        connected_homes += policy.connector_bonus / 4 + maintenance / 5 - policy.sprawl_risk / 4;
        heated_rooms += policy.public_room_bonus / 5 + maintenance / 7;
        fuel_buffer += policy.fuel_share_bonus / 3 + shared_heat / 12 - cold_snap / 3;
        travel_exposure += cold_snap + policy.sprawl_risk - network_heat / 4 - shared_heat / 5;
        civic_warmth += shared_heat / 8 + network_heat / 12 - travel_exposure.max(0) / 18;

        if travel_exposure > 55 || fuel_buffer < 18 || connected_homes < 35 {
            cold_breaks += 1;
            civic_warmth -= 8;
            fuel_buffer -= 5;
            trace.record_blocked_turn();
        } else {
            civic_warmth += 4;
            travel_exposure -= 6;
        }

        connected_homes = connected_homes.clamp(0, 140);
        heated_rooms = heated_rooms.clamp(0, 130);
        fuel_buffer = fuel_buffer.clamp(0, 150);
        travel_exposure = travel_exposure.clamp(0, 150);
        civic_warmth = civic_warmth.clamp(0, 160);
    }

    let connection_rate = percent_of(connected_homes as u32, 100).min(100.0);
    let cold_break_rate = percent_of(cold_breaks, winters);
    let mut findings = Vec::new();
    if connection_rate < 60.0 {
        findings.push(ValidationFinding::warning(
            "hearthline-disconnected",
            "docs/original-designs.md#design-001---hearthline",
            "heated public rooms did not connect enough homes into a civic warmth network",
        ));
    }
    if travel_exposure > 45 {
        findings.push(ValidationFinding::warning(
            "travel-exposure-high",
            "docs/prototypes.md#hearthline-interpretation",
            "winter travel between homes, workshops, and food stores remained too exposed",
        ));
    }
    if cold_break_rate > 35.0 {
        findings.push(ValidationFinding::warning(
            "cold-breaks",
            "PRODUCT_PLAN.md#prototype-thesis-legible-loss",
            "disconnected housing broke stability before starvation became the main threat",
        ));
    }

    HearthlineResult {
        run,
        winters,
        connected_homes,
        heated_rooms,
        fuel_buffer,
        travel_exposure,
        civic_warmth,
        cold_breaks,
        trace,
        metrics: vec![
            SimulationMetric::new("connection_rate", connection_rate),
            SimulationMetric::new("heated_rooms", heated_rooms as f64),
            SimulationMetric::new("fuel_buffer", fuel_buffer as f64),
            SimulationMetric::new("travel_exposure", travel_exposure as f64),
            SimulationMetric::new("civic_warmth", civic_warmth as f64),
            SimulationMetric::new("cold_break_rate", cold_break_rate),
        ],
        report: ValidationReport {
            subject: "hearthline".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_hearthline_batch(
    seed: &str,
    runs: usize,
    winters: u32,
    policy: HearthlinePolicy,
) -> Vec<HearthlineResult> {
    (0..runs)
        .map(|idx| simulate_hearthline(&format!("{seed}-{idx}"), winters, policy))
        .collect()
}

pub(crate) fn simulate_rootwater(
    seed: &str,
    seasons: u32,
    policy: RootwaterPolicy,
) -> RootwaterResult {
    let run = SimulationRun::new("banish", &format!("rootwater-{}", policy.name), seed);
    let mut rng = run.rng();
    let mut trace = ActorTrace::new("root-council", "water-gardener");
    let mut water_flow = 30 + policy.water_root_bonus;
    let mut farm_yield = 28 + policy.farm_root_bonus;
    let mut route_capacity = 22 + policy.road_root_bonus;
    let mut housing_canopy = 20 + policy.housing_root_bonus;
    let mut terrain_health = 36;
    let mut overgrowth = 22 + policy.overgrowth_risk.max(0);
    let mut drought_breaks = 0;

    for season in 1..=seasons {
        trace.record_action();
        let drought = 12 + rng.next_bounded(14) as i32 + if season % 4 == 0 { 10 } else { 0 };
        let root_balance = policy.water_root_bonus
            + policy.farm_root_bonus
            + policy.road_root_bonus
            + policy.housing_root_bonus;
        let tending = root_balance / 5 + terrain_health / 12 - policy.overgrowth_risk;

        water_flow += policy.water_root_bonus / 3 + tending / 4 - drought / 4;
        farm_yield += policy.farm_root_bonus / 3 + water_flow / 12 - drought / 5;
        route_capacity += policy.road_root_bonus / 3 + terrain_health / 14 - overgrowth / 8;
        housing_canopy += policy.housing_root_bonus / 3 + terrain_health / 16 - drought / 8;
        terrain_health += root_balance / 8 + water_flow / 18 - overgrowth / 7 - drought / 10;
        overgrowth +=
            policy.overgrowth_risk + farm_yield / 22 + housing_canopy / 24 - route_capacity / 8;

        if water_flow < 35 || route_capacity < 35 || terrain_health < 40 {
            drought_breaks += 1;
            farm_yield -= 8;
            housing_canopy -= 5;
            trace.record_blocked_turn();
        } else {
            terrain_health += 4;
            overgrowth -= 5;
        }

        water_flow = water_flow.clamp(0, 170);
        farm_yield = farm_yield.clamp(0, 170);
        route_capacity = route_capacity.clamp(0, 170);
        housing_canopy = housing_canopy.clamp(0, 170);
        terrain_health = terrain_health.clamp(0, 180);
        overgrowth = overgrowth.clamp(0, 160);
    }

    let drought_break_rate = percent_of(drought_breaks, seasons);
    let mut findings = Vec::new();
    if terrain_health < 65 {
        findings.push(ValidationFinding::warning(
            "terrain-health-low",
            "docs/original-designs.md#design-004---rootwater",
            "living terrain did not recover enough after root infrastructure choices",
        ));
    }
    if route_capacity < 60 {
        findings.push(ValidationFinding::warning(
            "root-routes-low",
            "docs/prototypes.md#rootwater-interpretation",
            "root roads could not keep pace with water, farm, and housing growth",
        ));
    }
    if drought_break_rate > 35.0 {
        findings.push(ValidationFinding::warning(
            "drought-breaks",
            "PRODUCT_PLAN.md#prototype-thesis-legible-loss",
            "drought repeatedly broke the living infrastructure network",
        ));
    }

    RootwaterResult {
        run,
        seasons,
        water_flow,
        farm_yield,
        route_capacity,
        housing_canopy,
        terrain_health,
        overgrowth,
        drought_breaks,
        trace,
        metrics: vec![
            SimulationMetric::new("water_flow", water_flow as f64),
            SimulationMetric::new("farm_yield", farm_yield as f64),
            SimulationMetric::new("route_capacity", route_capacity as f64),
            SimulationMetric::new("housing_canopy", housing_canopy as f64),
            SimulationMetric::new("terrain_health", terrain_health as f64),
            SimulationMetric::new("overgrowth", overgrowth as f64),
            SimulationMetric::new("drought_break_rate", drought_break_rate),
        ],
        report: ValidationReport {
            subject: "rootwater".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_rootwater_batch(
    seed: &str,
    runs: usize,
    seasons: u32,
    policy: RootwaterPolicy,
) -> Vec<RootwaterResult> {
    (0..runs)
        .map(|idx| simulate_rootwater(&format!("{seed}-{idx}"), seasons, policy))
        .collect()
}

pub(crate) fn simulate_legible_loss(seed: &str) -> LegibleLossResult {
    let run = SimulationRun::new("banish", "legible-loss", seed);
    let mut trace = ActorTrace::new("prototype-council", "loss-reader");
    let pilgrim = summarize_pilgrim_batch(&simulate_pilgrim_batch(
        seed,
        24,
        6,
        find_pilgrim_policy("balanced-pilgrim").unwrap(),
    ));
    trace.record_action();
    let market = summarize_market_batch(&simulate_market_batch(
        seed,
        24,
        8,
        find_market_policy("market-commons").unwrap(),
    ));
    trace.record_action();
    let granary = summarize_granary_batch(&simulate_granary_batch(
        seed,
        24,
        8,
        find_granary_policy("open-ledger").unwrap(),
    ));
    trace.record_action();
    let lantern = summarize_lantern_batch(&simulate_lantern_batch(
        seed,
        24,
        12,
        find_lantern_policy("night-watch").unwrap(),
    ));
    trace.record_action();
    let orchard = summarize_orchard_batch(&simulate_orchard_batch(
        seed,
        24,
        10,
        find_orchard_policy("living-law").unwrap(),
    ));
    trace.record_action();
    let blacksoil = summarize_blacksoil_batch(&simulate_blacksoil_batch(
        seed,
        24,
        12,
        find_blacksoil_policy("blacksoil-compact").unwrap(),
    ));
    trace.record_action();
    let salt = summarize_salt_batch(&simulate_salt_batch(
        seed,
        24,
        9,
        find_salt_policy("salt-year").unwrap(),
    ));
    trace.record_action();
    let lowland = summarize_lowland_batch(&simulate_lowland_batch(
        seed,
        24,
        8,
        find_lowland_policy("lowland-bell").unwrap(),
    ));
    trace.record_action();
    let hearthline = summarize_hearthline_batch(&simulate_hearthline_batch(
        seed,
        24,
        7,
        find_hearthline_policy("hearthline").unwrap(),
    ));
    trace.record_action();
    let rootwater = summarize_rootwater_batch(&simulate_rootwater_batch(
        seed,
        24,
        10,
        find_rootwater_policy("rootwater").unwrap(),
    ));
    trace.record_action();

    let packed = (pilgrim.average_cargo
        + (100.0 - pilgrim.abandonment_rate)
        + lowland.average_mobile_stockpiles.min(120.0)
        + lowland.average_goods_saved.min(120.0))
        / 4.0;
    let shared = (granary.average_trust
        + granary.contribution_rate.min(120.0)
        + blacksoil.average_compact_trust.min(120.0)
        + salt.average_seed_reserve.min(120.0)
        + hearthline.average_civic_warmth.min(120.0)
        + rootwater.average_terrain_health.min(120.0))
        / 6.0;
    let revealed = (market.service_rate
        + (100.0 - market.hidden_shortage_rate)
        + lantern.visibility_rate
        + lantern.census_accuracy
        + lowland.average_warning_lead.min(120.0))
        / 5.0;
    let wasted = ((granary.average_spoilage
        + market.average_hoarding
        + orchard.blight_rate
        + blacksoil.average_soil_toxicity
        + blacksoil.average_food_debt
        + salt.average_salt_exposure
        + salt.ruined_field_rate
        + lowland.average_flood_loss
        + lowland.stranded_rate
        + hearthline.average_travel_exposure
        + hearthline.cold_break_rate
        + rootwater.average_overgrowth
        + rootwater.drought_break_rate)
        / 13.0)
        .min(100.0);
    let remembered = (pilgrim.average_identity
        + granary.average_trust
        + market.average_trust
        + lantern.average_trust
        + orchard.average_memory
        + orchard.average_legitimacy
        + blacksoil.average_compact_trust.min(120.0)
        + salt.average_recovery_memory
        + lowland.average_recovery_memory
        + hearthline.average_civic_warmth.min(120.0)
        + rootwater.average_terrain_health.min(120.0))
        / 11.0;
    let legibility_score = (packed + shared + revealed + remembered + (100.0 - wasted)) / 5.0;
    let mut findings = Vec::new();

    if revealed < 65.0 {
        findings.push(ValidationFinding::warning(
            "loss-not-visible",
            "docs/prototypes.md#legible-loss-thesis",
            "crisis losses are not visible early enough to become decisions",
        ));
    }
    if wasted > 35.0 {
        findings.push(ValidationFinding::warning(
            "waste-too-high",
            "docs/prototypes.md#common-granary-interpretation",
            "successful reserves are turning into waste instead of meaningful tradeoff",
        ));
    }
    if remembered < 70.0 {
        findings.push(ValidationFinding::warning(
            "weak-memory",
            "docs/prototypes.md#pilgrim-engine-interpretation",
            "prototype outcomes do not yet preserve enough campaign/community memory",
        ));
    }

    LegibleLossResult {
        run,
        packed,
        shared,
        revealed,
        wasted,
        remembered,
        legibility_score,
        trace,
        metrics: vec![
            SimulationMetric::new("packed", packed),
            SimulationMetric::new("shared", shared),
            SimulationMetric::new("revealed", revealed),
            SimulationMetric::new("wasted", wasted),
            SimulationMetric::new("remembered", remembered),
            SimulationMetric::new("legibility_score", legibility_score),
        ],
        report: ValidationReport {
            subject: "legible-loss".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_legible_loss_batch(seed: &str, runs: usize) -> Vec<LegibleLossResult> {
    (0..runs)
        .map(|idx| simulate_legible_loss(&format!("{seed}-{idx}")))
        .collect()
}

pub(crate) fn simulate_pilgrim_loss(seed: &str, policy: PilgrimLossPolicy) -> PilgrimLossResult {
    let run = SimulationRun::new("banish", &format!("pilgrim-loss-{}", policy.name), seed);
    let mut trace = ActorTrace::new("spine-council", "pilgrim-loss-reader");
    let pilgrim_policy = find_pilgrim_policy(policy.pilgrim_policy).unwrap();
    let storm_policy = find_storm_policy(policy.storm_policy).unwrap();
    let pilgrim = summarize_pilgrim_batch(&simulate_pilgrim_batch(seed, 12, 6, pilgrim_policy));
    trace.record_action();
    let storm = summarize_storm_batch(&simulate_storm_batch(seed, 12, 5, storm_policy));
    trace.record_action();
    let loss = simulate_legible_loss(seed);
    trace.record_action();

    let movement_identity = ((pilgrim.average_identity.min(120.0))
        + pilgrim.average_cargo.min(120.0)
        + (100.0 - pilgrim.average_strain).max(0.0)
        + (100.0 - pilgrim.abandonment_rate).max(0.0))
        / 4.0;
    let campaign_continuity = (storm.completion_rate
        + storm.average_carryover.min(120.0)
        + storm.average_reputation.min(120.0)
        + (100.0 - storm.average_impatience).max(0.0)
        + (100.0 - storm.abandonment_rate).max(0.0))
        / 5.0;
    let loss_legibility = loss.legibility_score.min(120.0);
    let abandonment_pressure = ((pilgrim.abandonment_rate
        + storm.abandonment_rate
        + pilgrim.average_strain
        + storm.average_impatience)
        / 4.0)
        .clamp(0.0, 100.0);
    let weight_total =
        policy.movement_weight + policy.continuity_weight + policy.legibility_weight + 1.0;
    let spine_score = ((movement_identity * policy.movement_weight)
        + (campaign_continuity * policy.continuity_weight)
        + (loss_legibility * policy.legibility_weight)
        + ((100.0 - abandonment_pressure) * 1.0))
        / weight_total;
    let mut findings = Vec::new();

    if movement_identity < 65.0 {
        findings.push(ValidationFinding::warning(
            "weak-movement-identity",
            "docs/stream-mixing-matrix.md#recommended-first-playable-spines",
            "moving settlement identity is not strong enough to anchor the playable spine",
        ));
    }
    if campaign_continuity < 65.0 {
        findings.push(ValidationFinding::warning(
            "weak-campaign-continuity",
            "docs/stream-mixing-matrix.md#current-recommendation",
            "settlements do not carry enough forward between runs",
        ));
    }
    if abandonment_pressure > 40.0 {
        findings.push(ValidationFinding::warning(
            "abandonment-too-punitive",
            "docs/prototypes.md#pilgrim-engine-interpretation",
            "abandonment pressure is too high for loss to feel strategic",
        ));
    }

    PilgrimLossResult {
        run,
        movement_identity,
        campaign_continuity,
        loss_legibility,
        abandonment_pressure,
        spine_score,
        trace,
        metrics: vec![
            SimulationMetric::new("movement_identity", movement_identity),
            SimulationMetric::new("campaign_continuity", campaign_continuity),
            SimulationMetric::new("loss_legibility", loss_legibility),
            SimulationMetric::new("abandonment_pressure", abandonment_pressure),
            SimulationMetric::new("spine_score", spine_score),
        ],
        report: ValidationReport {
            subject: "pilgrim-loss".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_pilgrim_loss_batch(
    seed: &str,
    runs: usize,
    policy: PilgrimLossPolicy,
) -> Vec<PilgrimLossResult> {
    (0..runs)
        .map(|idx| simulate_pilgrim_loss(&format!("{seed}-{idx}"), policy))
        .collect()
}

pub(crate) fn simulate_playable_slice(
    seed: &str,
    policy: PilgrimLossPolicy,
    pack_choice: PlayablePackChoice,
    route_choice: PlayableRouteChoice,
    anchor_choice: PlayableAnchorChoice,
) -> PlayableSliceResult {
    let run = SimulationRun::new("banish", &format!("playable-slice-{}", policy.name), seed);
    let mut trace = ActorTrace::new("spine-council", "playable-slice-planner");
    let pilgrim_policy = find_pilgrim_policy(policy.pilgrim_policy).unwrap();
    let storm_policy = find_storm_policy(policy.storm_policy).unwrap();
    let pilgrim = simulate_pilgrim(seed, 1, pilgrim_policy);
    trace.record_action();
    let storm = simulate_storm(seed, 1, storm_policy);
    trace.record_action();
    let loss = simulate_legible_loss(seed);
    trace.record_action();
    let spine = simulate_pilgrim_loss(seed, policy);
    trace.record_action();

    let cargo = (pilgrim.cargo + pack_choice.cargo_shift).clamp(0, 180);
    let identity = (pilgrim.identity + pack_choice.identity_shift).clamp(0, 180);
    let strain =
        (pilgrim.strain + pack_choice.strain_shift + route_choice.strain_shift).clamp(0, 180);
    let forced_abandonment =
        ((strain + storm.impatience) / 55 + pack_choice.abandon_shift + route_choice.abandon_shift)
            .max(1);
    let abandoned_structures =
        (pilgrim.abandoned + forced_abandonment + anchor_choice.abandon_shift).max(1);
    let packed_structures = (pilgrim.packed + pack_choice.pack_shift).clamp(0, 180);
    let anchored_structures = (pilgrim.permanent
        + storm.carryover / 8
        + pack_choice.anchor_shift
        + route_choice.anchor_shift
        + anchor_choice.anchor_shift)
        .max(0);
    let salvaged_structures = (abandoned_structures / 2
        + cargo / 24
        + anchor_choice.salvage_shift
        + storm.carryover / 40)
        .max(0);
    let carryover = (storm.carryover
        + cargo / 3
        + salvaged_structures * 2
        + loss.remembered.round() as i32 / 5
        + pack_choice.carryover_shift
        + route_choice.carryover_shift
        + anchor_choice.carryover_shift)
        .clamp(0, 180);
    let reputation = (storm.reputation
        + identity / 4
        + loss.shared.round() as i32 / 6
        + pack_choice.reputation_shift
        + route_choice.reputation_shift
        + anchor_choice.reputation_shift)
        .clamp(0, 180);
    let memory = (loss.remembered.round() as i32
        + identity / 3
        + anchored_structures / 2
        + salvaged_structures
        + pack_choice.memory_shift
        + route_choice.memory_shift
        + anchor_choice.memory_shift)
        .clamp(0, 180);
    let visible_loss_severity = (loss.wasted + abandoned_structures as f64 * 8.0
        - salvaged_structures as f64 * 1.5
        + route_choice.loss_severity_shift
        + anchor_choice.loss_severity_shift)
        .clamp(0.0, 120.0);
    let playable_readiness = ((((spine.spine_score * 0.45)
        + (spine.movement_identity * 0.2)
        + (spine.campaign_continuity * 0.2)
        + (loss.legibility_score * 0.15))
        + pack_choice.readiness_shift)
        + route_choice.readiness_shift
        + anchor_choice.readiness_shift)
        .clamp(0.0, 120.0);
    let loss_ledger = vec![
        PlayableLossLedgerEntry {
            category: "packed",
            label: "Mobile structures",
            value: packed_structures as f64,
            explanation: format!(
                "{} preserved {} cargo and {} identity",
                pack_choice.label, cargo, identity
            ),
        },
        PlayableLossLedgerEntry {
            category: "anchored",
            label: "Permanent settlement",
            value: anchored_structures as f64,
            explanation: format!("{} made the new site permanent", anchor_choice.label),
        },
        PlayableLossLedgerEntry {
            category: "salvaged",
            label: "Recovered material",
            value: salvaged_structures as f64,
            explanation: format!(
                "{} recovered material from {} abandoned structure(s)",
                anchor_choice.label, abandoned_structures
            ),
        },
        PlayableLossLedgerEntry {
            category: "abandoned",
            label: "Visible loss",
            value: abandoned_structures as f64,
            explanation: format!(
                "{} left visible loss at severity {:.1}",
                route_choice.label, visible_loss_severity
            ),
        },
        PlayableLossLedgerEntry {
            category: "wasted",
            label: "Unrecoverable waste",
            value: loss.wasted,
            explanation: "resources that could not become cargo, salvage, or memory".to_string(),
        },
        PlayableLossLedgerEntry {
            category: "remembered",
            label: "Campaign memory",
            value: memory as f64,
            explanation: format!(
                "carry-forward memory now explains reputation {}",
                reputation
            ),
        },
    ];

    let decisions = vec![
        PlayableSliceDecision {
            phase: "prepare",
            verb: "pack",
            decision: format!(
                "choose {} and pack {} mobile structures with {} cargo",
                pack_choice.label, packed_structures, cargo
            ),
            consequence: format!("identity starts at {}", identity),
        },
        PlayableSliceDecision {
            phase: "migrate",
            verb: "move",
            decision: format!(
                "take {} and accept {} route strain",
                route_choice.label, strain
            ),
            consequence: format!(
                "leave {} structure(s) for visible loss severity {:.1}",
                abandoned_structures, visible_loss_severity
            ),
        },
        PlayableSliceDecision {
            phase: "settle",
            verb: "anchor",
            decision: format!(
                "choose {} and anchor {} structures",
                anchor_choice.label, anchored_structures
            ),
            consequence: format!(
                "salvage {} structure(s), carryover rises to {}",
                salvaged_structures, carryover
            ),
        },
        PlayableSliceDecision {
            phase: "lose-visibly",
            verb: "read-loss",
            decision: format!(
                "read packed {}, anchored {}, salvaged {}, abandoned {}, wasted {:.0}, remembered {}",
                packed_structures,
                anchored_structures,
                salvaged_structures,
                abandoned_structures,
                loss.wasted,
                memory
            ),
            consequence: format!("loss legibility is {:.1}", loss.legibility_score),
        },
        PlayableSliceDecision {
            phase: "carry-forward",
            verb: "continue",
            decision: format!("bank {} memory and {} reputation", memory, reputation),
            consequence: format!("playable readiness is {:.1}", playable_readiness),
        },
    ];

    let mut findings = Vec::new();
    if abandoned_structures == 0 {
        findings.push(ValidationFinding::warning(
            "no-visible-loss",
            "docs/vertical-slice.md#core-loop",
            "the slice needs at least one abandoned structure to make loss legible",
        ));
    }
    if carryover < 35 {
        findings.push(ValidationFinding::warning(
            "weak-carry-forward",
            "docs/vertical-slice.md#required-systems",
            "the playable slice did not preserve enough carryover for the next settlement",
        ));
    }
    if playable_readiness < 85.0 {
        findings.push(ValidationFinding::warning(
            "slice-not-ready",
            "docs/vertical-slice.md#acceptance-gates",
            "the playable state model is below the readiness target for the vertical slice",
        ));
    }

    PlayableSliceResult {
        run,
        pack_choice: pack_choice.name,
        route_choice: route_choice.name,
        anchor_choice: anchor_choice.name,
        decisions,
        loss_ledger,
        packed_structures,
        anchored_structures,
        salvaged_structures,
        abandoned_structures,
        carryover,
        reputation,
        memory,
        visible_loss_severity,
        playable_readiness,
        trace,
        metrics: vec![
            SimulationMetric::new("packed_structures", packed_structures as f64),
            SimulationMetric::new("anchored_structures", anchored_structures as f64),
            SimulationMetric::new("salvaged_structures", salvaged_structures as f64),
            SimulationMetric::new("abandoned_structures", abandoned_structures as f64),
            SimulationMetric::new("carryover", carryover as f64),
            SimulationMetric::new("reputation", reputation as f64),
            SimulationMetric::new("memory", memory as f64),
            SimulationMetric::new("visible_loss_severity", visible_loss_severity),
            SimulationMetric::new("playable_readiness", playable_readiness),
        ],
        report: ValidationReport {
            subject: "playable-slice".to_string(),
            findings,
        },
    }
}

pub(crate) fn simulate_playable_plan(
    seed: &str,
    policy: PilgrimLossPolicy,
    plan: PlayablePlan,
) -> PlayableSliceResult {
    simulate_playable_slice(
        seed,
        policy,
        find_playable_pack_choice(plan.pack).unwrap(),
        find_playable_route_choice(plan.route).unwrap(),
        find_playable_anchor_choice(plan.anchor).unwrap(),
    )
}

pub(crate) fn simulate_campaign_handoff(
    seed: &str,
    policy: PilgrimLossPolicy,
    goal: &str,
) -> PlayableCampaignHandoff {
    let recommendation = recommend_playable_plan(seed, policy, goal);
    let next_seed = format!("{seed}-next");
    let next_run = simulate_playable_plan(&next_seed, policy, recommendation.plan);
    let inherited_memory = (recommendation.result.memory / 4).max(1);
    let inherited_carryover = (recommendation.result.carryover / 5).max(1);
    let inherited_reputation = (recommendation.result.reputation / 6).max(1);
    let next_memory = (next_run.memory + inherited_memory).clamp(0, 220);
    let next_carryover = (next_run.carryover + inherited_carryover).clamp(0, 220);
    let next_reputation = (next_run.reputation + inherited_reputation).clamp(0, 220);
    let continuity_score = ((next_memory as f64 * 0.35)
        + (next_carryover as f64 * 0.35)
        + (next_reputation as f64 * 0.2)
        + (next_run.playable_readiness * 0.1))
        .clamp(0.0, 220.0);

    PlayableCampaignHandoff {
        goal: recommendation.goal,
        plan: recommendation.plan,
        first_run: recommendation.result,
        next_run,
        inherited_memory,
        inherited_carryover,
        inherited_reputation,
        next_memory,
        next_carryover,
        next_reputation,
        continuity_score,
    }
}

pub(crate) fn simulate_campaign_summary(
    seed: &str,
    policy: PilgrimLossPolicy,
    goal: &str,
) -> PlayableCampaignSummary {
    let handoff = simulate_campaign_handoff(seed, policy, goal);
    summarize_campaign_handoff(seed, handoff)
}

pub(crate) fn simulate_campaign_log(
    seed: &str,
    policy: PilgrimLossPolicy,
    goals_arg: Option<&str>,
    preset_arg: Option<&str>,
) -> PlayableCampaignLog {
    let (goals, preset) = resolve_campaign_log_goals(goals_arg, preset_arg);
    let mut current_seed = seed.to_string();
    let mut entries = Vec::new();

    for goal in &goals {
        let summary = simulate_campaign_summary(&current_seed, policy, goal);
        current_seed = format!("{current_seed}-next");
        entries.push(summary);
    }

    summarize_campaign_log(preset, goals, entries, current_seed)
}

pub(crate) fn simulate_campaign_replay_contract(
    seed: &str,
    policy: PilgrimLossPolicy,
    goals_arg: Option<&str>,
    preset_arg: Option<&str>,
) -> PlayableCampaignReplayContract {
    let log = simulate_campaign_log(seed, policy, goals_arg, preset_arg);
    let replay_command = campaign_replay_command(seed, policy.name, &log.goals, log.preset);

    PlayableCampaignReplayContract {
        version: "pilgrim-loss-replay-v1",
        input_seed: seed.to_string(),
        input_preset: log.preset,
        input_goals: log.goals.clone(),
        policy_name: policy.name,
        log,
        replay_command,
    }
}
