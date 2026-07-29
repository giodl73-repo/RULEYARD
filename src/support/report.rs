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

pub(crate) fn compare_to_baseline(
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

pub(crate) fn compare_profile_to_baseline(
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

pub(crate) fn compare_household_to_baseline(
    baseline: &HouseholdSummary,
    candidate_id: &str,
    candidate: &HouseholdSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("household-stability", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_trust",
        baseline.average_trust,
        candidate.average_trust,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_morale",
        baseline.average_morale,
        candidate.average_morale,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "unrest_rate",
        baseline.unrest_rate,
        candidate.unrest_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "fracture_rate",
        baseline.fracture_rate,
        candidate.fracture_rate,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_productivity",
        baseline.average_productivity,
        candidate.average_productivity,
    ));
    report
}

pub(crate) fn compare_logistics_to_baseline(
    baseline: &LogisticsSummary,
    candidate_id: &str,
    candidate: &LogisticsSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("logistics-flow", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "delivery_rate",
        baseline.delivery_rate,
        candidate.delivery_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "bottleneck_rate",
        baseline.bottleneck_rate,
        candidate.bottleneck_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_spoilage",
        baseline.average_spoilage,
        candidate.average_spoilage,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "service_failure_rate",
        baseline.service_failure_rate,
        candidate.service_failure_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_maintenance_debt",
        baseline.average_maintenance_debt,
        candidate.average_maintenance_debt,
    ));
    report
}

pub(crate) fn compare_storm_to_baseline(
    baseline: &StormSummary,
    candidate_id: &str,
    candidate: &StormSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("storm-cycle", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "completion_rate",
        baseline.completion_rate,
        candidate.completion_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "abandonment_rate",
        baseline.abandonment_rate,
        candidate.abandonment_rate,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_carryover",
        baseline.average_carryover,
        candidate.average_carryover,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_reputation",
        baseline.average_reputation,
        candidate.average_reputation,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_impatience",
        baseline.average_impatience,
        candidate.average_impatience,
    ));
    report
}

pub(crate) fn compare_story_to_baseline(
    baseline: &StorySummary,
    candidate_id: &str,
    candidate: &StorySummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("story-colony", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_memorable_events",
        baseline.average_memorable_events,
        candidate.average_memorable_events,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "harm_rate",
        baseline.harm_rate,
        candidate.harm_rate,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_bond",
        baseline.average_bond,
        candidate.average_bond,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_stress",
        baseline.average_stress,
        candidate.average_stress,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_continuity",
        baseline.average_continuity,
        candidate.average_continuity,
    ));
    report
}

pub(crate) fn compare_pilgrim_to_baseline(
    baseline: &PilgrimSummary,
    candidate_id: &str,
    candidate: &PilgrimSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("pilgrim-engine", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_identity",
        baseline.average_identity,
        candidate.average_identity,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_cargo",
        baseline.average_cargo,
        candidate.average_cargo,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_strain",
        baseline.average_strain,
        candidate.average_strain,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "abandonment_rate",
        baseline.abandonment_rate,
        candidate.abandonment_rate,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "permanence_rate",
        baseline.permanence_rate,
        candidate.permanence_rate,
    ));
    report
}

pub(crate) fn compare_market_to_baseline(
    baseline: &MarketSummary,
    candidate_id: &str,
    candidate: &MarketSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("last-market-day", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "service_rate",
        baseline.service_rate,
        candidate.service_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "hidden_shortage_rate",
        baseline.hidden_shortage_rate,
        candidate.hidden_shortage_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_rumors",
        baseline.average_rumors,
        candidate.average_rumors,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_hoarding",
        baseline.average_hoarding,
        candidate.average_hoarding,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_trust",
        baseline.average_trust,
        candidate.average_trust,
    ));
    report
}

pub(crate) fn compare_granary_to_baseline(
    baseline: &GranarySummary,
    candidate_id: &str,
    candidate: &GranarySummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("common-granary", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_shared_store",
        baseline.average_shared_store,
        candidate.average_shared_store,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_trust",
        baseline.average_trust,
        candidate.average_trust,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "contribution_rate",
        baseline.contribution_rate,
        candidate.contribution_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_withdrawal_pressure",
        baseline.average_withdrawal_pressure,
        candidate.average_withdrawal_pressure,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_free_riding",
        baseline.average_free_riding,
        candidate.average_free_riding,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_spoilage",
        baseline.average_spoilage,
        candidate.average_spoilage,
    ));
    report
}

pub(crate) fn compare_lantern_to_baseline(
    baseline: &LanternSummary,
    candidate_id: &str,
    candidate: &LanternSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("lantern-census", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "visibility_rate",
        baseline.visibility_rate,
        candidate.visibility_rate,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "missed_service_rate",
        baseline.missed_service_rate,
        candidate.missed_service_rate,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "lantern_uptime",
        baseline.lantern_uptime,
        candidate.lantern_uptime,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "census_accuracy",
        baseline.census_accuracy,
        candidate.census_accuracy,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_trust",
        baseline.average_trust,
        candidate.average_trust,
    ));
    report
}

pub(crate) fn compare_orchard_to_baseline(
    baseline: &OrchardSummary,
    candidate_id: &str,
    candidate: &OrchardSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("orchard-law", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_maturity",
        baseline.average_maturity,
        candidate.average_maturity,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_legitimacy",
        baseline.average_legitimacy,
        candidate.average_legitimacy,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_food_yield",
        baseline.average_food_yield,
        candidate.average_food_yield,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_repeal_cost",
        baseline.average_repeal_cost,
        candidate.average_repeal_cost,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_memory",
        baseline.average_memory,
        candidate.average_memory,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "blight_rate",
        baseline.blight_rate,
        candidate.blight_rate,
    ));
    report
}

pub(crate) fn compare_blacksoil_to_baseline(
    baseline: &BlacksoilSummary,
    candidate_id: &str,
    candidate: &BlacksoilSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("blacksoil-compact", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_ore_surplus",
        baseline.average_ore_surplus,
        candidate.average_ore_surplus,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_soil_toxicity",
        baseline.average_soil_toxicity,
        candidate.average_soil_toxicity,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_farm_yield",
        baseline.average_farm_yield,
        candidate.average_farm_yield,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_remediation_labor",
        baseline.average_remediation_labor,
        candidate.average_remediation_labor,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_compact_trust",
        baseline.average_compact_trust,
        candidate.average_compact_trust,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_food_debt",
        baseline.average_food_debt,
        candidate.average_food_debt,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "crisis_rate",
        baseline.crisis_rate,
        candidate.crisis_rate,
    ));
    report
}

pub(crate) fn compare_salt_to_baseline(
    baseline: &SaltSummary,
    candidate_id: &str,
    candidate: &SaltSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("salt-year", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_storm_yield",
        baseline.average_storm_yield,
        candidate.average_storm_yield,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_salt_exposure",
        baseline.average_salt_exposure,
        candidate.average_salt_exposure,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_field_fertility",
        baseline.average_field_fertility,
        candidate.average_field_fertility,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_drainage_labor",
        baseline.average_drainage_labor,
        candidate.average_drainage_labor,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_seed_reserve",
        baseline.average_seed_reserve,
        candidate.average_seed_reserve,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_recovery_memory",
        baseline.average_recovery_memory,
        candidate.average_recovery_memory,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "ruined_field_rate",
        baseline.ruined_field_rate,
        candidate.ruined_field_rate,
    ));
    report
}

pub(crate) fn compare_lowland_to_baseline(
    baseline: &LowlandSummary,
    candidate_id: &str,
    candidate: &LowlandSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("lowland-bell", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_warning_lead",
        baseline.average_warning_lead,
        candidate.average_warning_lead,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_evacuation_capacity",
        baseline.average_evacuation_capacity,
        candidate.average_evacuation_capacity,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_mobile_stockpiles",
        baseline.average_mobile_stockpiles,
        candidate.average_mobile_stockpiles,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_goods_saved",
        baseline.average_goods_saved,
        candidate.average_goods_saved,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_flood_loss",
        baseline.average_flood_loss,
        candidate.average_flood_loss,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_recovery_memory",
        baseline.average_recovery_memory,
        candidate.average_recovery_memory,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "stranded_rate",
        baseline.stranded_rate,
        candidate.stranded_rate,
    ));
    report
}

pub(crate) fn compare_hearthline_to_baseline(
    baseline: &HearthlineSummary,
    candidate_id: &str,
    candidate: &HearthlineSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("hearthline", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "connection_rate",
        baseline.connection_rate,
        candidate.connection_rate,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_heated_rooms",
        baseline.average_heated_rooms,
        candidate.average_heated_rooms,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_fuel_buffer",
        baseline.average_fuel_buffer,
        candidate.average_fuel_buffer,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_travel_exposure",
        baseline.average_travel_exposure,
        candidate.average_travel_exposure,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_civic_warmth",
        baseline.average_civic_warmth,
        candidate.average_civic_warmth,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "cold_break_rate",
        baseline.cold_break_rate,
        candidate.cold_break_rate,
    ));
    report
}

pub(crate) fn compare_rootwater_to_baseline(
    baseline: &RootwaterSummary,
    candidate_id: &str,
    candidate: &RootwaterSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("rootwater", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_water_flow",
        baseline.average_water_flow,
        candidate.average_water_flow,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_farm_yield",
        baseline.average_farm_yield,
        candidate.average_farm_yield,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_route_capacity",
        baseline.average_route_capacity,
        candidate.average_route_capacity,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_housing_canopy",
        baseline.average_housing_canopy,
        candidate.average_housing_canopy,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "average_terrain_health",
        baseline.average_terrain_health,
        candidate.average_terrain_health,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "average_overgrowth",
        baseline.average_overgrowth,
        candidate.average_overgrowth,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "drought_break_rate",
        baseline.drought_break_rate,
        candidate.drought_break_rate,
    ));
    report
}

pub(crate) fn compare_pilgrim_loss_to_baseline(
    baseline: &PilgrimLossSummary,
    candidate_id: &str,
    candidate: &PilgrimLossSummary,
) -> ComparisonReport {
    let mut report = ComparisonReport::new("pilgrim-loss", "baseline", candidate_id);
    report.add_delta(ComparisonDelta::higher_is_better(
        "movement_identity",
        baseline.movement_identity,
        candidate.movement_identity,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "campaign_continuity",
        baseline.campaign_continuity,
        candidate.campaign_continuity,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "loss_legibility",
        baseline.loss_legibility,
        candidate.loss_legibility,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "abandonment_pressure",
        baseline.abandonment_pressure,
        candidate.abandonment_pressure,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "spine_score",
        baseline.spine_score,
        candidate.spine_score,
    ));
    report
}

pub(crate) fn compare_playable_plans(
    seed: &str,
    policy: PilgrimLossPolicy,
    baseline_plan: PlayablePlan,
    candidate_plan: PlayablePlan,
) -> PlayablePlanComparison {
    let baseline = simulate_playable_plan(seed, policy, baseline_plan);
    let candidate = simulate_playable_plan(seed, policy, candidate_plan);
    let mut report =
        ComparisonReport::new("playable-plan", baseline_plan.name, candidate_plan.name);
    report.add_delta(ComparisonDelta::higher_is_better(
        "playable_readiness",
        baseline.playable_readiness,
        candidate.playable_readiness,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "memory",
        baseline.memory as f64,
        candidate.memory as f64,
    ));
    report.add_delta(ComparisonDelta::higher_is_better(
        "carryover",
        baseline.carryover as f64,
        candidate.carryover as f64,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "visible_loss_severity",
        baseline.visible_loss_severity,
        candidate.visible_loss_severity,
    ));
    report.add_delta(ComparisonDelta::lower_is_better(
        "abandoned_structures",
        baseline.abandoned_structures as f64,
        candidate.abandoned_structures as f64,
    ));

    PlayablePlanComparison {
        baseline,
        candidate,
        report,
    }
}

pub(crate) fn compare_campaign_presets(
    seed: &str,
    policy: PilgrimLossPolicy,
) -> PlayableCampaignPresetComparison {
    let mut results = PLAYABLE_CAMPAIGN_PRESETS
        .iter()
        .copied()
        .map(|preset| PlayableCampaignPresetResult {
            preset,
            log: simulate_campaign_log(seed, policy, None, Some(preset.name)),
        })
        .collect::<Vec<_>>();
    results.sort_by(|left, right| {
        right
            .log
            .total_continuity_gain
            .cmp(&left.log.total_continuity_gain)
            .then_with(|| {
                right
                    .log
                    .average_continuity_score
                    .total_cmp(&left.log.average_continuity_score)
            })
    });
    let best = results
        .first()
        .expect("campaign presets are always configured");

    PlayableCampaignPresetComparison {
        best_preset: best.preset,
        best_total_gain: best.log.total_continuity_gain,
        best_average_score: best.log.average_continuity_score,
        results,
    }
}

pub(crate) fn report_campaign_launcher_session(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherReport {
    let resume = resume_campaign_launcher_session(seed, policy, priority);
    let first_plan = resume
        .session
        .confirmation
        .action
        .export
        .checklist
        .preview
        .first_plan;

    PlayableCampaignLauncherReport {
        start_seed: resume.session.started_seed.clone(),
        resume_seed: resume.resume_seed.clone(),
        seed_advanced: resume.session.started_seed != resume.resume_seed,
        unchanged_plan: format!(
            "pack={} route={} anchor={}",
            first_plan.pack, first_plan.route, first_plan.anchor
        ),
        resume,
        status: "compared",
    }
}

pub(crate) fn compare_campaign_launcher_cards(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherCardComparison {
    let start = build_campaign_launcher_start_card(seed, policy, priority);
    let resume = build_campaign_launcher_ui_summary(seed, policy, priority);
    let start_seed = start
        .confirmation
        .action
        .export
        .checklist
        .preview
        .contract
        .input_seed
        .clone();
    let resume_seed = resume.packet.closeout.receipt.resumed_seed.clone();

    PlayableCampaignLauncherCardComparison {
        comparison_id: format!("compare-{}-{}", start.card_id, resume.card_id),
        seed_change: format!("{start_seed}=>{resume_seed}"),
        start,
        resume,
        target: "future-ui",
        version: "pilgrim-loss-launcher-card-comparison-v1",
    }
}

pub(crate) fn metric_value(metrics: &[SimulationMetric], name: &str) -> f64 {
    metrics
        .iter()
        .find(|metric| metric.name == name)
        .map(|metric| metric.value)
        .unwrap_or(0.0)
}

