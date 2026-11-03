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

pub(crate) fn has_flag(name: &str) -> bool {
    env::args().any(|arg| arg == name)
}

pub(crate) fn option_value(name: &str) -> Option<String> {
    let args = env::args().collect::<Vec<_>>();
    args.windows(2)
        .find(|pair| pair[0] == name)
        .map(|pair| pair[1].clone())
}

pub(crate) fn find_variant(name: &str) -> Option<SettlementVariant> {
    VARIANTS
        .iter()
        .copied()
        .find(|variant| variant.name == name)
}

pub(crate) fn find_profile(name: &str) -> Option<DesignProfile> {
    PROFILES
        .iter()
        .copied()
        .find(|profile| profile.name == name)
}

pub(crate) fn find_household_policy(name: &str) -> Option<HouseholdPolicy> {
    HOUSEHOLD_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_logistics_policy(name: &str) -> Option<LogisticsPolicy> {
    LOGISTICS_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_storm_policy(name: &str) -> Option<StormPolicy> {
    STORM_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_story_policy(name: &str) -> Option<StoryPolicy> {
    STORY_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_pilgrim_policy(name: &str) -> Option<PilgrimPolicy> {
    PILGRIM_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_market_policy(name: &str) -> Option<MarketPolicy> {
    MARKET_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_granary_policy(name: &str) -> Option<GranaryPolicy> {
    GRANARY_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_lantern_policy(name: &str) -> Option<LanternPolicy> {
    LANTERN_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_orchard_policy(name: &str) -> Option<OrchardPolicy> {
    ORCHARD_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_blacksoil_policy(name: &str) -> Option<BlacksoilPolicy> {
    BLACKSOIL_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_salt_policy(name: &str) -> Option<SaltPolicy> {
    SALT_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_lowland_policy(name: &str) -> Option<LowlandPolicy> {
    LOWLAND_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_hearthline_policy(name: &str) -> Option<HearthlinePolicy> {
    HEARTHLINE_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_rootwater_policy(name: &str) -> Option<RootwaterPolicy> {
    ROOTWATER_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_pilgrim_loss_policy(name: &str) -> Option<PilgrimLossPolicy> {
    PILGRIM_LOSS_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

pub(crate) fn find_playable_pack_choice(name: &str) -> Option<PlayablePackChoice> {
    PLAYABLE_PACK_CHOICES
        .iter()
        .copied()
        .find(|choice| choice.name == name)
}

pub(crate) fn find_playable_route_choice(name: &str) -> Option<PlayableRouteChoice> {
    PLAYABLE_ROUTE_CHOICES
        .iter()
        .copied()
        .find(|choice| choice.name == name)
}

pub(crate) fn find_playable_anchor_choice(name: &str) -> Option<PlayableAnchorChoice> {
    PLAYABLE_ANCHOR_CHOICES
        .iter()
        .copied()
        .find(|choice| choice.name == name)
}

pub(crate) fn find_playable_plan(name: &str) -> Option<PlayablePlan> {
    PLAYABLE_PLANS
        .iter()
        .copied()
        .find(|plan| plan.name == name)
}

pub(crate) fn find_playable_campaign_preset(name: &str) -> Option<PlayableCampaignPreset> {
    PLAYABLE_CAMPAIGN_PRESETS
        .iter()
        .copied()
        .find(|preset| preset.name == name)
}

pub(crate) fn summarize_batch(results: &[SettlementResult]) -> BatchSummary {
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

pub(crate) fn summarize_household_batch(results: &[HouseholdResult]) -> HouseholdSummary {
    let trust_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "average_trust"))
        .sum::<f64>();
    let morale_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "average_morale"))
        .sum::<f64>();
    let unrest_runs = results
        .iter()
        .filter(|result| result.unrest_events > 0)
        .count();
    let fracture_runs = results
        .iter()
        .filter(|result| metric_value(&result.metrics, "fractured_households") > 0.0)
        .count();
    let productivity_sum = results
        .iter()
        .map(|result| result.productivity)
        .sum::<i32>();

    HouseholdSummary {
        runs: results.len(),
        average_trust: trust_sum / results.len().max(1) as f64,
        average_morale: morale_sum / results.len().max(1) as f64,
        unrest_rate: percent_of(unrest_runs as u32, results.len() as u32),
        fracture_rate: percent_of(fracture_runs as u32, results.len() as u32),
        average_productivity: productivity_sum as f64 / results.len().max(1) as f64,
    }
}

pub(crate) fn summarize_logistics_batch(results: &[LogisticsResult]) -> LogisticsSummary {
    let delivery_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "delivery_rate"))
        .sum::<f64>();
    let bottleneck_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "bottleneck_rate"))
        .sum::<f64>();
    let spoilage_sum = results.iter().map(|result| result.spoilage).sum::<i32>();
    let service_failure_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "service_failure_rate"))
        .sum::<f64>();
    let maintenance_debt_sum = results
        .iter()
        .map(|result| result.maintenance_debt)
        .sum::<i32>();

    LogisticsSummary {
        runs: results.len(),
        delivery_rate: delivery_sum / results.len().max(1) as f64,
        bottleneck_rate: bottleneck_sum / results.len().max(1) as f64,
        average_spoilage: spoilage_sum as f64 / results.len().max(1) as f64,
        service_failure_rate: service_failure_sum / results.len().max(1) as f64,
        average_maintenance_debt: maintenance_debt_sum as f64 / results.len().max(1) as f64,
    }
}

pub(crate) fn summarize_storm_batch(results: &[StormResult]) -> StormSummary {
    let completed = results
        .iter()
        .map(|result| result.settlements_completed)
        .sum::<u32>();
    let abandoned = results
        .iter()
        .map(|result| result.settlements_abandoned)
        .sum::<u32>();
    let cycles = results.iter().map(|result| result.cycles).sum::<u32>();
    let carryover_sum = results.iter().map(|result| result.carryover).sum::<i32>();
    let reputation_sum = results.iter().map(|result| result.reputation).sum::<i32>();
    let impatience_sum = results.iter().map(|result| result.impatience).sum::<i32>();

    StormSummary {
        runs: results.len(),
        completion_rate: percent_of(completed, cycles),
        abandonment_rate: percent_of(abandoned, cycles),
        average_carryover: carryover_sum as f64 / results.len().max(1) as f64,
        average_reputation: reputation_sum as f64 / results.len().max(1) as f64,
        average_impatience: impatience_sum as f64 / results.len().max(1) as f64,
    }
}

pub(crate) fn summarize_story_batch(results: &[StoryResult]) -> StorySummary {
    let memorable_sum = results
        .iter()
        .map(|result| result.memorable_events)
        .sum::<u32>();
    let harm_sum = results.iter().map(|result| result.harm_events).sum::<u32>();
    let chapters = results.iter().map(|result| result.chapters).sum::<u32>();
    let bond_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "average_bond"))
        .sum::<f64>();
    let stress_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "average_stress"))
        .sum::<f64>();
    let continuity_sum = results.iter().map(|result| result.continuity).sum::<i32>();

    StorySummary {
        runs: results.len(),
        average_memorable_events: memorable_sum as f64 / results.len().max(1) as f64,
        harm_rate: percent_of(harm_sum, chapters),
        average_bond: bond_sum / results.len().max(1) as f64,
        average_stress: stress_sum / results.len().max(1) as f64,
        average_continuity: continuity_sum as f64 / results.len().max(1) as f64,
    }
}

pub(crate) fn score_prototypes(seed: &str, runs: usize) -> Vec<PrototypeScore> {
    let signal_strengths = stream_signal_strengths(seed, runs);
    let mut scores = PROTOTYPE_CANDIDATES
        .iter()
        .map(|candidate| {
            let stream_score = candidate
                .stream_weights
                .iter()
                .zip(signal_strengths.iter())
                .map(|(weight, signal)| weight * signal)
                .sum::<f64>();
            let strongest_stream_index = candidate
                .stream_weights
                .iter()
                .enumerate()
                .max_by(|left, right| left.1.total_cmp(right.1))
                .map(|(idx, _)| idx)
                .unwrap_or(0);
            PrototypeScore {
                name: candidate.name,
                score: stream_score + candidate.readiness_bonus - candidate.risk_penalty,
                strongest_stream: STREAM_NAMES[strongest_stream_index],
                signal_policy: candidate.signal_policy,
            }
        })
        .collect::<Vec<_>>();
    scores.sort_by(|left, right| right.score.total_cmp(&left.score));
    scores
}

pub(crate) fn stream_signal_strengths(seed: &str, runs: usize) -> [f64; 5] {
    let first_winter_baseline =
        summarize_batch(&simulate_batch(seed, runs, 5, BASELINE, EXILE_VILLAGE));
    let first_winter_candidate = summarize_batch(&simulate_batch(
        seed,
        runs,
        5,
        find_variant("storehouse-first").unwrap(),
        EXILE_VILLAGE,
    ));
    let household_baseline =
        summarize_household_batch(&simulate_household_batch(seed, runs, 8, HOUSEHOLD_BASELINE));
    let household_candidate = summarize_household_batch(&simulate_household_batch(
        seed,
        runs,
        8,
        find_household_policy("common-granary").unwrap(),
    ));
    let logistics_baseline = summarize_logistics_batch(&simulate_logistics_batch(
        seed,
        runs,
        30,
        LOGISTICS_BASELINE,
    ));
    let logistics_candidate = summarize_logistics_batch(&simulate_logistics_batch(
        seed,
        runs,
        30,
        find_logistics_policy("maintenance-first").unwrap(),
    ));
    let storm_baseline =
        summarize_storm_batch(&simulate_storm_batch(seed, runs, 5, STORM_BASELINE));
    let storm_candidate = summarize_storm_batch(&simulate_storm_batch(
        seed,
        runs,
        5,
        find_storm_policy("pilgrim-engine").unwrap(),
    ));
    let story_baseline =
        summarize_story_batch(&simulate_story_batch(seed, runs, 8, STORY_BASELINE));
    let story_candidate = summarize_story_batch(&simulate_story_batch(
        seed,
        runs,
        8,
        find_story_policy("chronicle-keepers").unwrap(),
    ));

    [
        comparison_strength(&compare_to_baseline(
            &first_winter_baseline,
            "storehouse-first",
            &first_winter_candidate,
        )),
        comparison_strength(&compare_household_to_baseline(
            &household_baseline,
            "common-granary",
            &household_candidate,
        )),
        comparison_strength(&compare_logistics_to_baseline(
            &logistics_baseline,
            "maintenance-first",
            &logistics_candidate,
        )),
        comparison_strength(&compare_storm_to_baseline(
            &storm_baseline,
            "pilgrim-engine",
            &storm_candidate,
        )),
        comparison_strength(&compare_story_to_baseline(
            &story_baseline,
            "chronicle-keepers",
            &story_candidate,
        )),
    ]
}

pub(crate) fn comparison_strength(report: &ComparisonReport) -> f64 {
    if report.deltas.is_empty() {
        0.0
    } else {
        percent_of(report.improved_count() as u32, report.deltas.len() as u32)
    }
}

pub(crate) fn summarize_pilgrim_batch(results: &[PilgrimResult]) -> PilgrimSummary {
    let identity_sum = results.iter().map(|result| result.identity).sum::<i32>();
    let cargo_sum = results.iter().map(|result| result.cargo).sum::<i32>();
    let strain_sum = results.iter().map(|result| result.strain).sum::<i32>();
    let abandoned = results.iter().map(|result| result.abandoned).sum::<i32>();
    let permanent = results.iter().map(|result| result.permanent).sum::<i32>();
    let structures = results
        .iter()
        .map(|result| result.packed + result.permanent + result.abandoned)
        .sum::<i32>()
        .max(1);

    PilgrimSummary {
        runs: results.len(),
        average_identity: identity_sum as f64 / results.len().max(1) as f64,
        average_cargo: cargo_sum as f64 / results.len().max(1) as f64,
        average_strain: strain_sum as f64 / results.len().max(1) as f64,
        abandonment_rate: abandoned as f64 * 100.0 / structures as f64,
        permanence_rate: permanent as f64 * 100.0 / structures as f64,
    }
}

pub(crate) fn summarize_market_batch(results: &[MarketResult]) -> MarketSummary {
    let service_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "service_rate"))
        .sum::<f64>();
    let hidden_sum = results
        .iter()
        .map(|result| metric_value(&result.metrics, "hidden_shortage_rate"))
        .sum::<f64>();
    let rumor_sum = results.iter().map(|result| result.rumors).sum::<i32>();
    let hoard_sum = results.iter().map(|result| result.hoarding).sum::<i32>();
    let trust_sum = results.iter().map(|result| result.trust).sum::<i32>();

    MarketSummary {
        runs: results.len(),
        service_rate: service_sum / results.len().max(1) as f64,
        hidden_shortage_rate: hidden_sum / results.len().max(1) as f64,
        average_rumors: rumor_sum as f64 / results.len().max(1) as f64,
        average_hoarding: hoard_sum as f64 / results.len().max(1) as f64,
        average_trust: trust_sum as f64 / results.len().max(1) as f64,
    }
}

pub(crate) fn summarize_granary_batch(results: &[GranaryResult]) -> GranarySummary {
    let store_sum = results
        .iter()
        .map(|result| result.shared_store)
        .sum::<i32>();
    let trust_sum = results
        .iter()
        .map(|result| result.hamlet_trust)
        .sum::<i32>();
    let contribution_sum = results
        .iter()
        .map(|result| result.contribution_rate)
        .sum::<f64>();
    let withdrawal_sum = results
        .iter()
        .map(|result| result.withdrawal_pressure)
        .sum::<i32>();
    let free_riding_sum = results.iter().map(|result| result.free_riding).sum::<i32>();
    let spoilage_sum = results.iter().map(|result| result.spoilage).sum::<i32>();

    GranarySummary {
        runs: results.len(),
        average_shared_store: store_sum as f64 / results.len().max(1) as f64,
        average_trust: trust_sum as f64 / results.len().max(1) as f64,
        contribution_rate: contribution_sum / results.len().max(1) as f64,
        average_withdrawal_pressure: withdrawal_sum as f64 / results.len().max(1) as f64,
        average_free_riding: free_riding_sum as f64 / results.len().max(1) as f64,
        average_spoilage: spoilage_sum as f64 / results.len().max(1) as f64,
    }
}

pub(crate) fn summarize_lantern_batch(results: &[LanternResult]) -> LanternSummary {
    let count = results.len().max(1) as f64;
    LanternSummary {
        runs: results.len(),
        visibility_rate: results
            .iter()
            .map(|result| metric_value(&result.metrics, "visibility_rate"))
            .sum::<f64>()
            / count,
        missed_service_rate: results
            .iter()
            .map(|result| metric_value(&result.metrics, "missed_service_rate"))
            .sum::<f64>()
            / count,
        lantern_uptime: results
            .iter()
            .map(|result| result.lantern_uptime)
            .sum::<f64>()
            / count,
        census_accuracy: results
            .iter()
            .map(|result| result.census_accuracy)
            .sum::<f64>()
            / count,
        average_trust: results.iter().map(|result| result.trust).sum::<i32>() as f64 / count,
    }
}

pub(crate) fn summarize_orchard_batch(results: &[OrchardResult]) -> OrchardSummary {
    let count = results.len().max(1) as f64;
    let blighted = results
        .iter()
        .filter(|result| result.blight_events > 0)
        .count() as u32;
    OrchardSummary {
        runs: results.len(),
        average_maturity: results
            .iter()
            .map(|result| result.orchard_maturity)
            .sum::<i32>() as f64
            / count,
        average_legitimacy: results
            .iter()
            .map(|result| result.law_legitimacy)
            .sum::<i32>() as f64
            / count,
        average_food_yield: results.iter().map(|result| result.food_yield).sum::<i32>() as f64
            / count,
        average_repeal_cost: results.iter().map(|result| result.repeal_cost).sum::<i32>() as f64
            / count,
        average_memory: results
            .iter()
            .map(|result| result.civic_memory)
            .sum::<i32>() as f64
            / count,
        blight_rate: percent_of(blighted, results.len() as u32),
    }
}

pub(crate) fn summarize_blacksoil_batch(results: &[BlacksoilResult]) -> BlacksoilSummary {
    let count = results.len().max(1) as f64;
    let crisis_runs = results
        .iter()
        .filter(|result| result.crisis_years > 0)
        .count() as u32;
    BlacksoilSummary {
        runs: results.len(),
        average_ore_surplus: results.iter().map(|result| result.ore_surplus).sum::<i32>() as f64
            / count,
        average_soil_toxicity: results
            .iter()
            .map(|result| result.soil_toxicity)
            .sum::<i32>() as f64
            / count,
        average_farm_yield: results.iter().map(|result| result.farm_yield).sum::<i32>() as f64
            / count,
        average_remediation_labor: results
            .iter()
            .map(|result| result.remediation_labor)
            .sum::<i32>() as f64
            / count,
        average_compact_trust: results
            .iter()
            .map(|result| result.compact_trust)
            .sum::<i32>() as f64
            / count,
        average_food_debt: results.iter().map(|result| result.food_debt).sum::<i32>() as f64
            / count,
        crisis_rate: percent_of(crisis_runs, results.len() as u32),
    }
}

pub(crate) fn summarize_salt_batch(results: &[SaltResult]) -> SaltSummary {
    let count = results.len().max(1) as f64;
    let ruined = results
        .iter()
        .filter(|result| result.ruined_fields > 0)
        .count() as u32;
    SaltSummary {
        runs: results.len(),
        average_storm_yield: results.iter().map(|result| result.storm_yield).sum::<i32>() as f64
            / count,
        average_salt_exposure: results
            .iter()
            .map(|result| result.salt_exposure)
            .sum::<i32>() as f64
            / count,
        average_field_fertility: results
            .iter()
            .map(|result| result.field_fertility)
            .sum::<i32>() as f64
            / count,
        average_drainage_labor: results
            .iter()
            .map(|result| result.drainage_labor)
            .sum::<i32>() as f64
            / count,
        average_seed_reserve: results
            .iter()
            .map(|result| result.seed_reserve)
            .sum::<i32>() as f64
            / count,
        average_recovery_memory: results
            .iter()
            .map(|result| result.recovery_memory)
            .sum::<i32>() as f64
            / count,
        ruined_field_rate: percent_of(ruined, results.len() as u32),
    }
}

pub(crate) fn summarize_lowland_batch(results: &[LowlandResult]) -> LowlandSummary {
    let count = results.len().max(1) as f64;
    let stranded = results
        .iter()
        .filter(|result| result.stranded_events > 0)
        .count() as u32;
    LowlandSummary {
        runs: results.len(),
        average_warning_lead: results
            .iter()
            .map(|result| result.warning_lead)
            .sum::<i32>() as f64
            / count,
        average_evacuation_capacity: results
            .iter()
            .map(|result| result.evacuation_capacity)
            .sum::<i32>() as f64
            / count,
        average_mobile_stockpiles: results
            .iter()
            .map(|result| result.mobile_stockpiles)
            .sum::<i32>() as f64
            / count,
        average_goods_saved: results.iter().map(|result| result.goods_saved).sum::<i32>() as f64
            / count,
        average_flood_loss: results.iter().map(|result| result.flood_loss).sum::<i32>() as f64
            / count,
        average_recovery_memory: results
            .iter()
            .map(|result| result.recovery_memory)
            .sum::<i32>() as f64
            / count,
        stranded_rate: percent_of(stranded, results.len() as u32),
    }
}

pub(crate) fn summarize_hearthline_batch(results: &[HearthlineResult]) -> HearthlineSummary {
    let count = results.len().max(1) as f64;
    let cold_break_runs = results
        .iter()
        .filter(|result| result.cold_breaks > 0)
        .count() as u32;
    HearthlineSummary {
        runs: results.len(),
        connection_rate: results
            .iter()
            .map(|result| percent_of(result.connected_homes as u32, 100).min(100.0))
            .sum::<f64>()
            / count,
        average_heated_rooms: results
            .iter()
            .map(|result| result.heated_rooms)
            .sum::<i32>() as f64
            / count,
        average_fuel_buffer: results.iter().map(|result| result.fuel_buffer).sum::<i32>() as f64
            / count,
        average_travel_exposure: results
            .iter()
            .map(|result| result.travel_exposure)
            .sum::<i32>() as f64
            / count,
        average_civic_warmth: results
            .iter()
            .map(|result| result.civic_warmth)
            .sum::<i32>() as f64
            / count,
        cold_break_rate: percent_of(cold_break_runs, results.len() as u32),
    }
}

pub(crate) fn summarize_rootwater_batch(results: &[RootwaterResult]) -> RootwaterSummary {
    let count = results.len().max(1) as f64;
    let drought_breaks = results
        .iter()
        .map(|result| result.drought_breaks)
        .sum::<u32>();
    let total_seasons = results.iter().map(|result| result.seasons).sum::<u32>();
    RootwaterSummary {
        runs: results.len(),
        average_water_flow: results.iter().map(|result| result.water_flow).sum::<i32>() as f64
            / count,
        average_farm_yield: results.iter().map(|result| result.farm_yield).sum::<i32>() as f64
            / count,
        average_route_capacity: results
            .iter()
            .map(|result| result.route_capacity)
            .sum::<i32>() as f64
            / count,
        average_housing_canopy: results
            .iter()
            .map(|result| result.housing_canopy)
            .sum::<i32>() as f64
            / count,
        average_terrain_health: results
            .iter()
            .map(|result| result.terrain_health)
            .sum::<i32>() as f64
            / count,
        average_overgrowth: results.iter().map(|result| result.overgrowth).sum::<i32>() as f64
            / count,
        drought_break_rate: percent_of(drought_breaks, total_seasons),
    }
}

pub(crate) fn summarize_legible_loss_batch(results: &[LegibleLossResult]) -> LegibleLossSummary {
    let count = results.len().max(1) as f64;
    LegibleLossSummary {
        runs: results.len(),
        packed: results.iter().map(|result| result.packed).sum::<f64>() / count,
        shared: results.iter().map(|result| result.shared).sum::<f64>() / count,
        revealed: results.iter().map(|result| result.revealed).sum::<f64>() / count,
        wasted: results.iter().map(|result| result.wasted).sum::<f64>() / count,
        remembered: results.iter().map(|result| result.remembered).sum::<f64>() / count,
        legibility_score: results
            .iter()
            .map(|result| result.legibility_score)
            .sum::<f64>()
            / count,
    }
}

pub(crate) fn summarize_pilgrim_loss_batch(results: &[PilgrimLossResult]) -> PilgrimLossSummary {
    let count = results.len().max(1) as f64;
    PilgrimLossSummary {
        runs: results.len(),
        movement_identity: results
            .iter()
            .map(|result| result.movement_identity)
            .sum::<f64>()
            / count,
        campaign_continuity: results
            .iter()
            .map(|result| result.campaign_continuity)
            .sum::<f64>()
            / count,
        loss_legibility: results
            .iter()
            .map(|result| result.loss_legibility)
            .sum::<f64>()
            / count,
        abandonment_pressure: results
            .iter()
            .map(|result| result.abandonment_pressure)
            .sum::<f64>()
            / count,
        spine_score: results.iter().map(|result| result.spine_score).sum::<f64>() / count,
    }
}

pub(crate) fn recommend_playable_plan(
    seed: &str,
    policy: PilgrimLossPolicy,
    goal: &str,
) -> PlayablePlanRecommendation {
    let normalized_goal = normalize_playable_goal(goal);
    let mut best_plan = BALANCED_PLAYABLE_PLAN;
    let mut best_result = simulate_playable_plan(seed, policy, best_plan);
    let mut best_score = score_playable_plan(&best_result, normalized_goal);

    for plan in PLAYABLE_PLANS.iter().copied().skip(1) {
        let result = simulate_playable_plan(seed, policy, plan);
        let score = score_playable_plan(&result, normalized_goal);
        if score > best_score {
            best_plan = plan;
            best_result = result;
            best_score = score;
        }
    }

    PlayablePlanRecommendation {
        goal: normalized_goal,
        plan: best_plan,
        reason: playable_goal_reason(normalized_goal, &best_result),
        prompt: playable_plan_prompt(normalized_goal, best_plan, &best_result),
        result: best_result,
        score: best_score,
    }
}

pub(crate) fn summarize_campaign_handoff(
    seed: &str,
    handoff: PlayableCampaignHandoff,
) -> PlayableCampaignSummary {
    let next_seed = format!("{seed}-next");
    let inherited_total =
        handoff.inherited_memory + handoff.inherited_carryover + handoff.inherited_reputation;
    let next_base_total =
        handoff.next_run.memory + handoff.next_run.carryover + handoff.next_run.reputation;
    let next_inherited_total =
        handoff.next_memory + handoff.next_carryover + handoff.next_reputation;
    let total_gain = next_inherited_total - next_base_total;
    let arc_lines = vec![
        format!(
            "first_settlement={} leaves memory {}, carryover {}, reputation {}, readiness {:.1}, and visible loss {:.1}.",
            handoff.plan.label,
            handoff.first_run.memory,
            handoff.first_run.carryover,
            handoff.first_run.reputation,
            handoff.first_run.playable_readiness,
            handoff.first_run.visible_loss_severity
        ),
        format!(
            "inheritance={} memory, {} carryover, and {} reputation move forward from the loss ledger.",
            handoff.inherited_memory, handoff.inherited_carryover, handoff.inherited_reputation
        ),
        format!(
            "second_settlement={} base values become memory {}, carryover {}, reputation {} after inheritance.",
            next_seed, handoff.next_memory, handoff.next_carryover, handoff.next_reputation
        ),
        format!(
            "campaign_meaning=the next settlement gains {} total continuity and reaches score {:.1}.",
            total_gain, handoff.continuity_score
        ),
    ];

    PlayableCampaignSummary {
        handoff,
        arc_lines,
        inherited_total,
        next_base_total,
        next_inherited_total,
        total_gain,
    }
}

pub(crate) fn resolve_campaign_log_goals(
    goals_arg: Option<&str>,
    preset_arg: Option<&str>,
) -> (Vec<&'static str>, Option<PlayableCampaignPreset>) {
    if let Some(goals) = goals_arg {
        return (parse_campaign_log_goals(goals), None);
    }
    if let Some(preset) = preset_arg.and_then(find_playable_campaign_preset) {
        return (preset.goals.to_vec(), Some(preset));
    }
    (parse_campaign_log_goals("memory,salvage,safety"), None)
}

pub(crate) fn summarize_campaign_log(
    preset: Option<PlayableCampaignPreset>,
    goals: Vec<&'static str>,
    entries: Vec<PlayableCampaignSummary>,
    final_seed: String,
) -> PlayableCampaignLog {
    let total_continuity_gain = entries.iter().map(|entry| entry.total_gain).sum::<i32>();
    let average_continuity_score = if entries.is_empty() {
        0.0
    } else {
        entries
            .iter()
            .map(|entry| entry.handoff.continuity_score)
            .sum::<f64>()
            / entries.len() as f64
    };
    let best_entry = entries
        .iter()
        .max_by(|left, right| {
            left.handoff
                .continuity_score
                .total_cmp(&right.handoff.continuity_score)
        })
        .expect("campaign log always has at least one entry");
    let best_goal = best_entry.handoff.goal;
    let best_plan = best_entry.handoff.plan;

    PlayableCampaignLog {
        preset,
        goals,
        entries,
        total_continuity_gain,
        average_continuity_score,
        final_seed,
        best_goal,
        best_plan,
    }
}

pub(crate) fn campaign_replay_command(
    seed: &str,
    policy_name: &str,
    goals: &[&str],
    preset: Option<PlayableCampaignPreset>,
) -> String {
    if let Some(preset) = preset {
        format!(
            "cargo run --quiet -- --stream playable --seed {seed} --policy {policy_name} --campaign-replay --campaign-preset {}",
            preset.name
        )
    } else {
        format!(
            "cargo run --quiet -- --stream playable --seed {seed} --policy {policy_name} --campaign-replay --goals {}",
            goals.join(",")
        )
    }
}

pub(crate) fn recommend_campaign_preset(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignPresetRecommendation {
    let normalized_priority = normalize_campaign_priority(priority);
    let best_result = PLAYABLE_CAMPAIGN_PRESETS
        .iter()
        .copied()
        .map(|preset| PlayableCampaignPresetResult {
            preset,
            log: simulate_campaign_log(seed, policy, None, Some(preset.name)),
        })
        .max_by(|left, right| {
            score_campaign_preset(&left.log, normalized_priority)
                .total_cmp(&score_campaign_preset(&right.log, normalized_priority))
        })
        .expect("campaign presets are always configured");
    let score = score_campaign_preset(&best_result.log, normalized_priority);
    let replay_command = campaign_replay_command(
        seed,
        policy.name,
        &best_result.log.goals,
        Some(best_result.preset),
    );

    PlayableCampaignPresetRecommendation {
        priority: normalized_priority,
        preset: best_result.preset,
        reason: campaign_preset_reason(normalized_priority, &best_result.log),
        log: best_result.log,
        score,
        replay_command,
    }
}

pub(crate) fn normalize_campaign_priority(priority: &str) -> &'static str {
    match priority {
        "score" | "average" | "readiness" => "score",
        "memory" | "remembered" => "memory",
        "salvage" | "carryover" | "material" => "salvage",
        "safety" | "safe" | "low-loss" => "safety",
        "reputation" | "public" | "trust" => "reputation",
        _ => "continuity",
    }
}

pub(crate) fn score_campaign_preset(log: &PlayableCampaignLog, priority: &str) -> f64 {
    match priority {
        "score" => log.average_continuity_score,
        "memory" => log
            .entries
            .iter()
            .map(|entry| entry.handoff.next_memory as f64)
            .sum(),
        "salvage" => log
            .entries
            .iter()
            .map(|entry| entry.handoff.next_carryover as f64)
            .sum(),
        "safety" => log
            .entries
            .iter()
            .map(|entry| 160.0 - entry.handoff.first_run.visible_loss_severity)
            .sum(),
        "reputation" => log
            .entries
            .iter()
            .map(|entry| entry.handoff.next_reputation as f64)
            .sum(),
        _ => log.total_continuity_gain as f64,
    }
}

pub(crate) fn campaign_preset_reason(priority: &str, log: &PlayableCampaignLog) -> String {
    match priority {
        "score" => format!(
            "highest average continuity score at {:.1}",
            log.average_continuity_score
        ),
        "memory" => format!(
            "highest carried memory total at {}",
            log.entries
                .iter()
                .map(|entry| entry.handoff.next_memory)
                .sum::<i32>()
        ),
        "salvage" => format!(
            "highest carried material total at {}",
            log.entries
                .iter()
                .map(|entry| entry.handoff.next_carryover)
                .sum::<i32>()
        ),
        "safety" => "lowest visible-loss pressure across the arc".to_string(),
        "reputation" => format!(
            "highest public reputation total at {}",
            log.entries
                .iter()
                .map(|entry| entry.handoff.next_reputation)
                .sum::<i32>()
        ),
        _ => format!(
            "highest total continuity gain at {}",
            log.total_continuity_gain
        ),
    }
}

pub(crate) fn preview_campaign_replay(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignReplayPreview {
    let recommendation = recommend_campaign_preset(seed, policy, priority);
    let contract =
        simulate_campaign_replay_contract(seed, policy, None, Some(recommendation.preset.name));
    let first_entry = contract
        .log
        .entries
        .first()
        .expect("recommended replay always has at least one entry");
    let first_goal = first_entry.handoff.goal;
    let first_plan = first_entry.handoff.plan;
    let first_playable_command = playable_plan_command(seed, first_plan);

    PlayableCampaignReplayPreview {
        recommendation,
        contract,
        first_goal,
        first_plan,
        first_playable_command,
    }
}

pub(crate) fn build_campaign_preview_checklist(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignPreviewChecklist {
    let preview = preview_campaign_replay(seed, policy, priority);
    let steps = vec![
        format!("choose_priority={}", preview.recommendation.priority),
        format!(
            "use_preset={} goals={}",
            preview.recommendation.preset.name,
            preview.contract.input_goals.join(",")
        ),
        format!("run_first_playable={}", preview.first_playable_command),
        format!("save_replay_contract={}", preview.recommendation.replay_command),
        format!(
            "inspect_after_run=memory,carryover,reputation,loss_ledger,continuity_score; first_goal={} first_plan={}",
            preview.first_goal, preview.first_plan.name
        ),
        format!(
            "continue_from={} total_gain={} average_continuity_score={:.1}",
            preview.contract.log.final_seed,
            preview.contract.log.total_continuity_gain,
            preview.contract.log.average_continuity_score
        ),
    ];

    PlayableCampaignPreviewChecklist { preview, steps }
}

pub(crate) fn export_campaign_preview_checklist(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignChecklistExport {
    PlayableCampaignChecklistExport {
        version: "pilgrim-loss-checklist-export-v1",
        checklist: build_campaign_preview_checklist(seed, policy, priority),
        inspect_targets: vec![
            "memory",
            "carryover",
            "reputation",
            "loss_ledger",
            "continuity_score",
        ],
    }
}

pub(crate) fn build_campaign_launcher_action(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherAction {
    let export = export_campaign_preview_checklist(seed, policy, priority);
    PlayableCampaignLauncherAction {
        run_command: export.checklist.preview.first_playable_command.clone(),
        after_targets: export.inspect_targets.clone(),
        next_seed: export.checklist.preview.contract.log.final_seed.clone(),
        export,
    }
}

pub(crate) fn confirm_campaign_launcher_action(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherConfirmation {
    let action = build_campaign_launcher_action(seed, policy, priority);
    let replay_command = action
        .export
        .checklist
        .preview
        .recommendation
        .replay_command
        .clone();

    PlayableCampaignLauncherConfirmation {
        action,
        replay_command,
        confirmed: true,
    }
}

pub(crate) fn summarize_campaign_launcher_session(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherSession {
    let confirmation = confirm_campaign_launcher_action(seed, policy, priority);
    let preset = confirmation
        .action
        .export
        .checklist
        .preview
        .recommendation
        .preset
        .name;
    let priority = confirmation
        .action
        .export
        .checklist
        .preview
        .recommendation
        .priority;

    PlayableCampaignLauncherSession {
        session_id: format!("pilgrim-loss-{preset}-{priority}-{seed}"),
        started_seed: seed.to_string(),
        current_seed: confirmation.action.next_seed.clone(),
        confirmation,
        status: "started",
    }
}

pub(crate) fn resume_campaign_launcher_session(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherResume {
    let session = summarize_campaign_launcher_session(seed, policy, priority);
    let first_plan = session
        .confirmation
        .action
        .export
        .checklist
        .preview
        .first_plan;
    let resume_command = playable_plan_command(&session.current_seed, first_plan);

    PlayableCampaignLauncherResume {
        resume_seed: session.current_seed.clone(),
        resume_command,
        inspect_targets: session.confirmation.action.after_targets.clone(),
        session,
        status: "ready",
    }
}

pub(crate) fn export_campaign_launcher_telemetry(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherTelemetry {
    PlayableCampaignLauncherTelemetry {
        version: "pilgrim-loss-launcher-telemetry-v1",
        report: report_campaign_launcher_session(seed, policy, priority),
    }
}

pub(crate) fn build_campaign_launcher_manifest(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherManifest {
    let telemetry = export_campaign_launcher_telemetry(seed, policy, priority);
    let session_id = telemetry.report.resume.session.session_id.clone();

    PlayableCampaignLauncherManifest {
        manifest_id: format!("save-{session_id}"),
        telemetry,
        version: "pilgrim-loss-launcher-manifest-v1",
        save_status: "ready",
        readiness_scope: LAUNCHER_READINESS_SCOPE,
    }
}

pub(crate) fn build_campaign_launcher_restore_checklist(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherRestoreChecklist {
    let manifest = build_campaign_launcher_manifest(seed, policy, priority);
    let report = &manifest.telemetry.report;
    let resume = &report.resume;
    let session = &resume.session;
    let preview = &session.confirmation.action.export.checklist.preview;

    PlayableCampaignLauncherRestoreChecklist {
        checks: vec![
            format!("manifest_version={}", manifest.version),
            format!("manifest_id={}", manifest.manifest_id),
            format!("save_status={}", manifest.save_status),
            format!("session_id={}", session.session_id),
            format!("resume_seed={}", report.resume_seed),
            format!("resume_command={}", resume.resume_command),
            format!(
                "continuity=total_gain:{} average_score:{:.1}",
                preview.contract.log.total_continuity_gain,
                preview.contract.log.average_continuity_score
            ),
            format!("inspect_targets={}", resume.inspect_targets.join(",")),
        ],
        manifest,
        ready: true,
        version: "pilgrim-loss-launcher-restore-v1",
    }
}

pub(crate) fn build_campaign_launcher_restore_receipt(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherRestoreReceipt {
    let checklist = build_campaign_launcher_restore_checklist(seed, policy, priority);
    let manifest_id = checklist.manifest.manifest_id.clone();
    let report = &checklist.manifest.telemetry.report;

    PlayableCampaignLauncherRestoreReceipt {
        receipt_id: format!("resume-{manifest_id}"),
        resumed_seed: report.resume_seed.clone(),
        resumed_command: report.resume.resume_command.clone(),
        checklist,
        resumed: true,
        version: "pilgrim-loss-launcher-receipt-v1",
    }
}

pub(crate) fn build_campaign_launcher_closeout(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherCloseout {
    let receipt = build_campaign_launcher_restore_receipt(seed, policy, priority);
    let receipt_id = receipt.receipt_id.clone();
    let inspect_targets = receipt
        .checklist
        .manifest
        .telemetry
        .report
        .resume
        .inspect_targets
        .clone();

    PlayableCampaignLauncherCloseout {
        closeout_id: format!("closeout-{receipt_id}"),
        receipt,
        status: "closed",
        completed: vec!["manifest_verified", "restore_resumed", "receipt_recorded"],
        remaining_inspect: inspect_targets,
        version: "pilgrim-loss-launcher-closeout-v1",
    }
}

pub(crate) fn build_campaign_launcher_handoff_packet(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherHandoffPacket {
    let closeout = build_campaign_launcher_closeout(seed, policy, priority);
    let closeout_id = closeout.closeout_id.clone();

    PlayableCampaignLauncherHandoffPacket {
        packet_id: format!("handoff-{closeout_id}"),
        closeout,
        target: "future-ui",
        handoff_ready: true,
        version: "pilgrim-loss-launcher-handoff-v1",
        readiness_scope: LAUNCHER_READINESS_SCOPE,
    }
}

pub(crate) fn build_campaign_launcher_ui_summary(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherUiSummary {
    let packet = build_campaign_launcher_handoff_packet(seed, policy, priority);
    let packet_id = packet.packet_id.clone();
    let receipt = &packet.closeout.receipt;
    let preview = &receipt
        .checklist
        .manifest
        .telemetry
        .report
        .resume
        .session
        .confirmation
        .action
        .export
        .checklist
        .preview;

    PlayableCampaignLauncherUiSummary {
        card_id: format!("card-{packet_id}"),
        title: format!(
            "Resume {} / {}",
            preview.recommendation.preset.label, preview.first_plan.label
        ),
        subtitle: format!(
            "Continue from {} with {} inspect targets",
            receipt.resumed_seed,
            packet.closeout.remaining_inspect.len()
        ),
        packet,
        cta: "Resume pilgrimage",
        version: "pilgrim-loss-launcher-ui-v1",
    }
}

pub(crate) fn build_campaign_launcher_start_card(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherStartCard {
    let confirmation = confirm_campaign_launcher_action(seed, policy, priority);
    let preview = &confirmation.action.export.checklist.preview;

    PlayableCampaignLauncherStartCard {
        card_id: format!(
            "start-card-{}-{}-{seed}",
            preview.recommendation.preset.name, preview.recommendation.priority
        ),
        title: format!(
            "Start {} / {}",
            preview.recommendation.preset.label, preview.first_plan.label
        ),
        subtitle: format!(
            "Begin at {seed}; next save seed {}",
            confirmation.action.next_seed
        ),
        confirmation,
        cta: "Start pilgrimage",
        target: "future-ui",
        version: "pilgrim-loss-launcher-start-card-v1",
        readiness_scope: LAUNCHER_READINESS_SCOPE,
    }
}

pub(crate) fn export_campaign_launcher_cards(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherCardExport {
    let comparison = compare_campaign_launcher_cards(seed, policy, priority);
    let start_preview = &comparison
        .start
        .confirmation
        .action
        .export
        .checklist
        .preview;
    let resume_receipt = &comparison.resume.packet.closeout.receipt;
    let fields = vec![
        (
            "start_card_id".to_string(),
            comparison.start.card_id.clone(),
        ),
        (
            "resume_card_id".to_string(),
            comparison.resume.card_id.clone(),
        ),
        ("start_title".to_string(), comparison.start.title.clone()),
        ("resume_title".to_string(), comparison.resume.title.clone()),
        ("start_cta".to_string(), comparison.start.cta.to_string()),
        ("resume_cta".to_string(), comparison.resume.cta.to_string()),
        (
            "start_run".to_string(),
            comparison.start.confirmation.action.run_command.clone(),
        ),
        (
            "resume_run".to_string(),
            resume_receipt.resumed_command.clone(),
        ),
        ("seed_change".to_string(), comparison.seed_change.clone()),
        (
            "total_gain".to_string(),
            start_preview.contract.log.total_continuity_gain.to_string(),
        ),
        (
            "average_continuity_score".to_string(),
            format!("{:.1}", start_preview.contract.log.average_continuity_score),
        ),
        (
            "inspect_targets".to_string(),
            comparison
                .resume
                .packet
                .closeout
                .remaining_inspect
                .join(","),
        ),
    ];

    PlayableCampaignLauncherCardExport {
        export_id: format!("export-{}", comparison.comparison_id),
        comparison,
        target: "future-ui-save",
        fields,
        version: "pilgrim-loss-launcher-card-export-v1",
    }
}

pub(crate) fn receipt_campaign_launcher_card_export(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherCardExportReceipt {
    let export = export_campaign_launcher_cards(seed, policy, priority);
    let required_fields = vec![
        "start_card_id",
        "resume_card_id",
        "start_title",
        "resume_title",
        "start_cta",
        "resume_cta",
        "start_run",
        "resume_run",
        "seed_change",
        "total_gain",
        "average_continuity_score",
        "inspect_targets",
    ];
    let accepted = required_fields
        .iter()
        .all(|required| export.fields.iter().any(|(field, _)| field == required));

    PlayableCampaignLauncherCardExportReceipt {
        receipt_id: format!("receipt-{}", export.export_id),
        export,
        accepted,
        required_fields,
        adoption_target: "launcher-ui",
        version: "pilgrim-loss-launcher-card-export-receipt-v1",
        readiness_scope: LAUNCHER_READINESS_SCOPE,
    }
}

pub(crate) fn build_campaign_launcher_adoption_packet(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherAdoptionPacket {
    let receipt = receipt_campaign_launcher_card_export(seed, policy, priority);
    let comparison = &receipt.export.comparison;
    let ui_cards = vec![
        comparison.start.card_id.clone(),
        comparison.resume.card_id.clone(),
    ];
    let adoption_ready =
        receipt.accepted && receipt.export.fields.len() == receipt.required_fields.len();

    PlayableCampaignLauncherAdoptionPacket {
        packet_id: format!("adopt-{}", receipt.receipt_id),
        handoff_target: comparison.resume.packet.target,
        receipt,
        adoption_ready,
        ui_cards,
        version: "pilgrim-loss-launcher-adoption-packet-v1",
        readiness_scope: LAUNCHER_READINESS_SCOPE,
    }
}

pub(crate) fn required_launcher_card_export_field(
    export: &PlayableCampaignLauncherCardExport,
    name: &str,
) -> String {
    export
        .fields
        .iter()
        .find(|(field, _)| field == name)
        .map(|(_, value)| value.clone())
        .expect("launcher card export missing required field")
}

pub(crate) fn build_campaign_launcher_ui_render_packet(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherUiRenderPacket {
    let adoption = build_campaign_launcher_adoption_packet(seed, policy, priority);
    let export = &adoption.receipt.export;
    let slots = vec![
        PlayableCampaignLauncherRenderCardSlot {
            slot: "start",
            card_id: required_launcher_card_export_field(export, "start_card_id"),
            title: required_launcher_card_export_field(export, "start_title"),
            cta: required_launcher_card_export_field(export, "start_cta"),
            command: required_launcher_card_export_field(export, "start_run"),
        },
        PlayableCampaignLauncherRenderCardSlot {
            slot: "resume",
            card_id: required_launcher_card_export_field(export, "resume_card_id"),
            title: required_launcher_card_export_field(export, "resume_title"),
            cta: required_launcher_card_export_field(export, "resume_cta"),
            command: required_launcher_card_export_field(export, "resume_run"),
        },
    ];
    let render_ready = adoption.adoption_ready && slots.len() == 2;

    PlayableCampaignLauncherUiRenderPacket {
        packet_id: format!("render-{}", adoption.packet_id),
        adoption,
        target: "launcher-ui-render",
        layout: "start-resume",
        render_ready,
        slots,
        version: "pilgrim-loss-launcher-ui-render-packet-v1",
        readiness_scope: LAUNCHER_READINESS_SCOPE,
    }
}

pub(crate) fn build_campaign_launcher_ui_screen_summary(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherUiScreenSummary {
    let render = build_campaign_launcher_ui_render_packet(seed, policy, priority);
    let comparison = &render.adoption.receipt.export.comparison;
    let preview = &comparison
        .start
        .confirmation
        .action
        .export
        .checklist
        .preview;
    let screen_id = format!("screen-{}", render.packet_id);
    let title = format!("{} launcher", preview.recommendation.preset.label);
    let subtitle = format!(
        "Choose start or resume for {} with {} continuity gain",
        preview.first_plan.label, preview.contract.log.total_continuity_gain
    );
    let status = if render.render_ready {
        "render-ready"
    } else {
        "blocked"
    };

    PlayableCampaignLauncherUiScreenSummary {
        screen_id,
        title,
        subtitle,
        render,
        primary_slot: "start",
        secondary_slot: "resume",
        status,
        version: "pilgrim-loss-launcher-ui-screen-v1",
        readiness_scope: LAUNCHER_READINESS_SCOPE,
    }
}

pub(crate) fn normalize_launcher_choice(choice: &str) -> &'static str {
    match choice {
        "resume" | "continue" | "load" => "resume",
        _ => "start",
    }
}

pub(crate) fn build_campaign_launcher_player_choice_packet(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
    choice: &str,
) -> PlayableCampaignLauncherPlayerChoicePacket {
    let screen = build_campaign_launcher_ui_screen_summary(seed, policy, priority);
    let selected_slot = normalize_launcher_choice(choice);
    let selected = screen
        .render
        .slots
        .iter()
        .find(|slot| slot.slot == selected_slot)
        .expect("launcher screen missing selected slot");
    let comparison = &screen.render.adoption.receipt.export.comparison;
    let selected_seed = if selected_slot == "resume" {
        comparison
            .resume
            .packet
            .closeout
            .receipt
            .resumed_seed
            .clone()
    } else {
        comparison
            .start
            .confirmation
            .action
            .export
            .checklist
            .preview
            .contract
            .input_seed
            .clone()
    };

    PlayableCampaignLauncherPlayerChoicePacket {
        choice_id: format!("choice-{}-{selected_slot}", screen.screen_id),
        selected_card_id: selected.card_id.clone(),
        selected_command: selected.command.clone(),
        screen,
        selected_slot,
        selected_seed,
        status: "choice-recorded",
        version: "pilgrim-loss-launcher-player-choice-v1",
    }
}

pub(crate) fn receipt_campaign_launcher_command(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
    choice: &str,
) -> PlayableCampaignLauncherCommandReceipt {
    let choice = build_campaign_launcher_player_choice_packet(seed, policy, priority, choice);
    let command_ready = !choice.selected_command.is_empty()
        && choice.selected_command.contains("--stream playable")
        && choice
            .selected_command
            .contains(&format!("--seed {}", choice.selected_seed));
    let command_kind = if choice.selected_slot == "resume" {
        "resume-command"
    } else {
        "start-command"
    };

    PlayableCampaignLauncherCommandReceipt {
        receipt_id: format!("command-receipt-{}", choice.choice_id),
        choice,
        command_ready,
        command_kind,
        checks: vec!["slot-selected", "seed-bound", "command-present"],
        next_boundary: "execute-launch-command",
        version: "pilgrim-loss-launcher-command-receipt-v1",
        readiness_scope: LAUNCHER_READINESS_SCOPE,
    }
}

pub(crate) fn normalize_playable_goal(goal: &str) -> &'static str {
    match goal {
        "memory" | "remembered" => "memory",
        "salvage" | "carryover" | "material" => "salvage",
        "safety" | "safe" | "low-loss" => "safety",
        "reputation" | "public" | "trust" => "reputation",
        _ => "readiness",
    }
}

pub(crate) fn score_playable_plan(result: &PlayableSliceResult, goal: &str) -> f64 {
    match goal {
        "memory" => result.memory as f64 + result.playable_readiness * 0.25,
        "salvage" => result.carryover as f64 + result.salvaged_structures as f64 * 4.0,
        "safety" => {
            120.0 - result.visible_loss_severity - result.abandoned_structures as f64 * 12.0
                + result.playable_readiness * 0.2
        }
        "reputation" => result.reputation as f64 + result.memory as f64 * 0.15,
        _ => result.playable_readiness,
    }
}

pub(crate) fn playable_goal_reason(goal: &str, result: &PlayableSliceResult) -> String {
    match goal {
        "memory" => format!(
            "maximizes carry-forward memory at {} with readiness {:.1}",
            result.memory, result.playable_readiness
        ),
        "salvage" => format!(
            "maximizes material continuity with carryover {} and {} salvaged",
            result.carryover, result.salvaged_structures
        ),
        "safety" => format!(
            "minimizes visible loss with severity {:.1} and {} abandoned",
            result.visible_loss_severity, result.abandoned_structures
        ),
        "reputation" => format!(
            "maximizes public reputation at {} while preserving memory {}",
            result.reputation, result.memory
        ),
        _ => format!(
            "maximizes playable readiness at {:.1}",
            result.playable_readiness
        ),
    }
}

pub(crate) fn playable_plan_prompt(
    goal: &str,
    plan: PlayablePlan,
    result: &PlayableSliceResult,
) -> String {
    format!(
        "Try {} for {}: use --pack {} --route {} --anchor {} to reach readiness {:.1}, memory {}, carryover {}, reputation {}, and loss severity {:.1}.",
        plan.label,
        goal,
        plan.pack,
        plan.route,
        plan.anchor,
        result.playable_readiness,
        result.memory,
        result.carryover,
        result.reputation,
        result.visible_loss_severity
    )
}

pub(crate) fn playable_plan_command(seed: &str, plan: PlayablePlan) -> String {
    format!(
        "cargo run --quiet -- --stream playable --seed {seed} --pack {} --route {} --anchor {}",
        plan.pack, plan.route, plan.anchor
    )
}

pub(crate) fn average_household_value(
    households: &[HouseholdState],
    value: impl Fn(&HouseholdState) -> i32,
) -> f64 {
    households.iter().map(value).sum::<i32>() as f64 / households.len().max(1) as f64
}

pub(crate) fn average_colonist_value(
    colonists: &[ColonistState],
    value: impl Fn(&ColonistState) -> i32,
) -> f64 {
    colonists.iter().map(value).sum::<i32>() as f64 / colonists.len().max(1) as f64
}

pub(crate) fn seasonal_penalty(
    rng: &mut RunSeed,
    variant: SettlementVariant,
    profile: DesignProfile,
) -> i32 {
    let base = 12 + variant.winter_penalty + profile.fuel_volatility / 3;
    if rng.percent_chance(25) {
        base + 18
    } else {
        base + rng.next_bounded(10) as i32
    }
}

pub(crate) fn final_population(result: &SettlementResult) -> u32 {
    result.years.last().map(|year| year.population).unwrap_or(0)
}
