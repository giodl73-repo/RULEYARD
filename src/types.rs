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

pub(crate) const LAUNCHER_READINESS_SCOPE: &str = "prototype-evidence-not-release-ready";

#[derive(Debug, Clone, Copy)]
pub(crate) struct SettlementVariant {
    pub(crate) name: &'static str,
    pub(crate) food_bonus: i32,
    pub(crate) wood_bonus: i32,
    pub(crate) housing_bonus: u32,
    pub(crate) winter_penalty: i32,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct DesignProfile {
    pub(crate) name: &'static str,
    pub(crate) label: &'static str,
    pub(crate) food_volatility: i32,
    pub(crate) fuel_volatility: i32,
    pub(crate) logistics_drag: i32,
    pub(crate) event_pressure: u32,
    pub(crate) social_pressure: i32,
    pub(crate) growth_pressure: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct SettlementYear {
    pub(crate) year: u32,
    pub(crate) population: u32,
    pub(crate) food: i32,
    pub(crate) wood: i32,
    pub(crate) housing: u32,
    pub(crate) deaths: u32,
    pub(crate) births: u32,
    pub(crate) shortage: bool,
    pub(crate) event: bool,
    pub(crate) stability: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct SettlementResult {
    pub(crate) run: SimulationRun,
    pub(crate) years: Vec<SettlementYear>,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct BatchSummary {
    pub(crate) runs: usize,
    pub(crate) survival_rate: f64,
    pub(crate) average_final_population: f64,
    pub(crate) average_food: f64,
    pub(crate) collapse_rate: f64,
    pub(crate) average_shortage_years: f64,
    pub(crate) average_stability: f64,
    pub(crate) event_year_rate: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct HouseholdPolicy {
    pub(crate) name: &'static str,
    pub(crate) food_share: i32,
    pub(crate) labor_burden: i32,
    pub(crate) trust_bonus: i32,
    pub(crate) class_bias: i32,
    pub(crate) festival_cadence: u32,
}

#[derive(Debug, Clone)]
pub(crate) struct HouseholdResult {
    pub(crate) run: SimulationRun,
    pub(crate) households: Vec<HouseholdState>,
    pub(crate) seasons: u32,
    pub(crate) unrest_events: u32,
    pub(crate) productivity: i32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct HouseholdState {
    pub(crate) id: &'static str,
    pub(crate) class: &'static str,
    pub(crate) trust: i32,
    pub(crate) morale: i32,
    pub(crate) food_security: i32,
    pub(crate) labor: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct HouseholdSummary {
    pub(crate) runs: usize,
    pub(crate) average_trust: f64,
    pub(crate) average_morale: f64,
    pub(crate) unrest_rate: f64,
    pub(crate) fracture_rate: f64,
    pub(crate) average_productivity: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct LogisticsPolicy {
    pub(crate) name: &'static str,
    pub(crate) storage_bonus: i32,
    pub(crate) path_bonus: i32,
    pub(crate) carrier_bonus: i32,
    pub(crate) maintenance_bonus: i32,
    pub(crate) service_bonus: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct LogisticsResult {
    pub(crate) run: SimulationRun,
    pub(crate) days: u32,
    pub(crate) delivered: i32,
    pub(crate) demand: i32,
    pub(crate) spoilage: i32,
    pub(crate) bottlenecks: u32,
    pub(crate) service_failures: u32,
    pub(crate) maintenance_debt: i32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct LogisticsSummary {
    pub(crate) runs: usize,
    pub(crate) delivery_rate: f64,
    pub(crate) bottleneck_rate: f64,
    pub(crate) average_spoilage: f64,
    pub(crate) service_failure_rate: f64,
    pub(crate) average_maintenance_debt: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct StormPolicy {
    pub(crate) name: &'static str,
    pub(crate) carryover_bonus: i32,
    pub(crate) reputation_bonus: i32,
    pub(crate) salvage_bonus: i32,
    pub(crate) impatience_shift: i32,
    pub(crate) abandonment_cost: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct StormResult {
    pub(crate) run: SimulationRun,
    pub(crate) cycles: u32,
    pub(crate) settlements_completed: u32,
    pub(crate) settlements_abandoned: u32,
    pub(crate) carryover: i32,
    pub(crate) reputation: i32,
    pub(crate) impatience: i32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct StormSummary {
    pub(crate) runs: usize,
    pub(crate) completion_rate: f64,
    pub(crate) abandonment_rate: f64,
    pub(crate) average_carryover: f64,
    pub(crate) average_reputation: f64,
    pub(crate) average_impatience: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct StoryPolicy {
    pub(crate) name: &'static str,
    pub(crate) event_buffer: i32,
    pub(crate) bond_bonus: i32,
    pub(crate) scar_recovery: i32,
    pub(crate) memory_bonus: i32,
    pub(crate) spotlight_risk: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct ColonistState {
    pub(crate) id: &'static str,
    pub(crate) role: &'static str,
    pub(crate) bond: i32,
    pub(crate) stress: i32,
    pub(crate) scars: i32,
    pub(crate) memories: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct StoryResult {
    pub(crate) run: SimulationRun,
    pub(crate) chapters: u32,
    pub(crate) colonists: Vec<ColonistState>,
    pub(crate) memorable_events: u32,
    pub(crate) harm_events: u32,
    pub(crate) continuity: i32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct StorySummary {
    pub(crate) runs: usize,
    pub(crate) average_memorable_events: f64,
    pub(crate) harm_rate: f64,
    pub(crate) average_bond: f64,
    pub(crate) average_stress: f64,
    pub(crate) average_continuity: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PrototypeCandidate {
    pub(crate) name: &'static str,
    pub(crate) stream_weights: [f64; 5],
    pub(crate) readiness_bonus: f64,
    pub(crate) risk_penalty: f64,
    pub(crate) signal_policy: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PrototypeScore {
    pub(crate) name: &'static str,
    pub(crate) score: f64,
    pub(crate) strongest_stream: &'static str,
    pub(crate) signal_policy: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PilgrimPolicy {
    pub(crate) name: &'static str,
    pub(crate) pack_bonus: i32,
    pub(crate) anchor_bonus: i32,
    pub(crate) salvage_bonus: i32,
    pub(crate) pace_bonus: i32,
    pub(crate) strain_shift: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct PilgrimResult {
    pub(crate) run: SimulationRun,
    pub(crate) migrations: u32,
    pub(crate) packed: i32,
    pub(crate) permanent: i32,
    pub(crate) abandoned: i32,
    pub(crate) identity: i32,
    pub(crate) cargo: i32,
    pub(crate) strain: i32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct PilgrimSummary {
    pub(crate) runs: usize,
    pub(crate) average_identity: f64,
    pub(crate) average_cargo: f64,
    pub(crate) average_strain: f64,
    pub(crate) abandonment_rate: f64,
    pub(crate) permanence_rate: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct MarketPolicy {
    pub(crate) name: &'static str,
    pub(crate) cadence_bonus: i32,
    pub(crate) transparency_bonus: i32,
    pub(crate) ration_bonus: i32,
    pub(crate) rumor_control: i32,
    pub(crate) hoard_pressure: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct MarketResult {
    pub(crate) run: SimulationRun,
    pub(crate) seasons: u32,
    pub(crate) served_households: i32,
    pub(crate) demanded_households: i32,
    pub(crate) hidden_shortages: i32,
    pub(crate) rumors: i32,
    pub(crate) hoarding: i32,
    pub(crate) trust: i32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct MarketSummary {
    pub(crate) runs: usize,
    pub(crate) service_rate: f64,
    pub(crate) hidden_shortage_rate: f64,
    pub(crate) average_rumors: f64,
    pub(crate) average_hoarding: f64,
    pub(crate) average_trust: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct GranaryPolicy {
    pub(crate) name: &'static str,
    pub(crate) share_bonus: i32,
    pub(crate) audit_bonus: i32,
    pub(crate) reserve_bonus: i32,
    pub(crate) council_bonus: i32,
    pub(crate) free_ride_pressure: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct GranaryResult {
    pub(crate) run: SimulationRun,
    pub(crate) seasons: u32,
    pub(crate) shared_store: i32,
    pub(crate) hamlet_trust: i32,
    pub(crate) contribution_rate: f64,
    pub(crate) withdrawal_pressure: i32,
    pub(crate) free_riding: i32,
    pub(crate) spoilage: i32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct GranarySummary {
    pub(crate) runs: usize,
    pub(crate) average_shared_store: f64,
    pub(crate) average_trust: f64,
    pub(crate) contribution_rate: f64,
    pub(crate) average_withdrawal_pressure: f64,
    pub(crate) average_free_riding: f64,
    pub(crate) average_spoilage: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct LegibleLossResult {
    pub(crate) run: SimulationRun,
    pub(crate) packed: f64,
    pub(crate) shared: f64,
    pub(crate) revealed: f64,
    pub(crate) wasted: f64,
    pub(crate) remembered: f64,
    pub(crate) legibility_score: f64,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct LegibleLossSummary {
    pub(crate) runs: usize,
    pub(crate) packed: f64,
    pub(crate) shared: f64,
    pub(crate) revealed: f64,
    pub(crate) wasted: f64,
    pub(crate) remembered: f64,
    pub(crate) legibility_score: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PilgrimLossPolicy {
    pub(crate) name: &'static str,
    pub(crate) pilgrim_policy: &'static str,
    pub(crate) storm_policy: &'static str,
    pub(crate) movement_weight: f64,
    pub(crate) continuity_weight: f64,
    pub(crate) legibility_weight: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct PilgrimLossResult {
    pub(crate) run: SimulationRun,
    pub(crate) movement_identity: f64,
    pub(crate) campaign_continuity: f64,
    pub(crate) loss_legibility: f64,
    pub(crate) abandonment_pressure: f64,
    pub(crate) spine_score: f64,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct PilgrimLossSummary {
    pub(crate) runs: usize,
    pub(crate) movement_identity: f64,
    pub(crate) campaign_continuity: f64,
    pub(crate) loss_legibility: f64,
    pub(crate) abandonment_pressure: f64,
    pub(crate) spine_score: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableSliceDecision {
    pub(crate) phase: &'static str,
    pub(crate) verb: &'static str,
    pub(crate) decision: String,
    pub(crate) consequence: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableLossLedgerEntry {
    pub(crate) category: &'static str,
    pub(crate) label: &'static str,
    pub(crate) value: f64,
    pub(crate) explanation: String,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PlayablePackChoice {
    pub(crate) name: &'static str,
    pub(crate) label: &'static str,
    pub(crate) pack_shift: i32,
    pub(crate) cargo_shift: i32,
    pub(crate) identity_shift: i32,
    pub(crate) strain_shift: i32,
    pub(crate) anchor_shift: i32,
    pub(crate) abandon_shift: i32,
    pub(crate) carryover_shift: i32,
    pub(crate) reputation_shift: i32,
    pub(crate) memory_shift: i32,
    pub(crate) readiness_shift: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PlayableRouteChoice {
    pub(crate) name: &'static str,
    pub(crate) label: &'static str,
    pub(crate) strain_shift: i32,
    pub(crate) abandon_shift: i32,
    pub(crate) anchor_shift: i32,
    pub(crate) carryover_shift: i32,
    pub(crate) reputation_shift: i32,
    pub(crate) memory_shift: i32,
    pub(crate) loss_severity_shift: f64,
    pub(crate) readiness_shift: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PlayableAnchorChoice {
    pub(crate) name: &'static str,
    pub(crate) label: &'static str,
    pub(crate) anchor_shift: i32,
    pub(crate) salvage_shift: i32,
    pub(crate) abandon_shift: i32,
    pub(crate) carryover_shift: i32,
    pub(crate) reputation_shift: i32,
    pub(crate) memory_shift: i32,
    pub(crate) loss_severity_shift: f64,
    pub(crate) readiness_shift: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableSliceResult {
    pub(crate) run: SimulationRun,
    pub(crate) pack_choice: &'static str,
    pub(crate) route_choice: &'static str,
    pub(crate) anchor_choice: &'static str,
    pub(crate) decisions: Vec<PlayableSliceDecision>,
    pub(crate) loss_ledger: Vec<PlayableLossLedgerEntry>,
    pub(crate) packed_structures: i32,
    pub(crate) anchored_structures: i32,
    pub(crate) salvaged_structures: i32,
    pub(crate) abandoned_structures: i32,
    pub(crate) carryover: i32,
    pub(crate) reputation: i32,
    pub(crate) memory: i32,
    pub(crate) visible_loss_severity: f64,
    pub(crate) playable_readiness: f64,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PlayablePlan {
    pub(crate) name: &'static str,
    pub(crate) label: &'static str,
    pub(crate) pack: &'static str,
    pub(crate) route: &'static str,
    pub(crate) anchor: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayablePlanComparison {
    pub(crate) baseline: PlayableSliceResult,
    pub(crate) candidate: PlayableSliceResult,
    pub(crate) report: ComparisonReport,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayablePlanRecommendation {
    pub(crate) goal: &'static str,
    pub(crate) plan: PlayablePlan,
    pub(crate) result: PlayableSliceResult,
    pub(crate) score: f64,
    pub(crate) reason: String,
    pub(crate) prompt: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignHandoff {
    pub(crate) goal: &'static str,
    pub(crate) plan: PlayablePlan,
    pub(crate) first_run: PlayableSliceResult,
    pub(crate) next_run: PlayableSliceResult,
    pub(crate) inherited_memory: i32,
    pub(crate) inherited_carryover: i32,
    pub(crate) inherited_reputation: i32,
    pub(crate) next_memory: i32,
    pub(crate) next_carryover: i32,
    pub(crate) next_reputation: i32,
    pub(crate) continuity_score: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignSummary {
    pub(crate) handoff: PlayableCampaignHandoff,
    pub(crate) arc_lines: Vec<String>,
    pub(crate) inherited_total: i32,
    pub(crate) next_base_total: i32,
    pub(crate) next_inherited_total: i32,
    pub(crate) total_gain: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLog {
    pub(crate) preset: Option<PlayableCampaignPreset>,
    pub(crate) goals: Vec<&'static str>,
    pub(crate) entries: Vec<PlayableCampaignSummary>,
    pub(crate) total_continuity_gain: i32,
    pub(crate) average_continuity_score: f64,
    pub(crate) final_seed: String,
    pub(crate) best_goal: &'static str,
    pub(crate) best_plan: PlayablePlan,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct PlayableCampaignPreset {
    pub(crate) name: &'static str,
    pub(crate) label: &'static str,
    pub(crate) goals: &'static [&'static str],
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignReplayContract {
    pub(crate) version: &'static str,
    pub(crate) input_seed: String,
    pub(crate) input_preset: Option<PlayableCampaignPreset>,
    pub(crate) input_goals: Vec<&'static str>,
    pub(crate) policy_name: &'static str,
    pub(crate) log: PlayableCampaignLog,
    pub(crate) replay_command: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignPresetResult {
    pub(crate) preset: PlayableCampaignPreset,
    pub(crate) log: PlayableCampaignLog,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignPresetComparison {
    pub(crate) results: Vec<PlayableCampaignPresetResult>,
    pub(crate) best_preset: PlayableCampaignPreset,
    pub(crate) best_total_gain: i32,
    pub(crate) best_average_score: f64,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignPresetRecommendation {
    pub(crate) priority: &'static str,
    pub(crate) preset: PlayableCampaignPreset,
    pub(crate) log: PlayableCampaignLog,
    pub(crate) score: f64,
    pub(crate) reason: String,
    pub(crate) replay_command: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignReplayPreview {
    pub(crate) recommendation: PlayableCampaignPresetRecommendation,
    pub(crate) contract: PlayableCampaignReplayContract,
    pub(crate) first_goal: &'static str,
    pub(crate) first_plan: PlayablePlan,
    pub(crate) first_playable_command: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignPreviewChecklist {
    pub(crate) preview: PlayableCampaignReplayPreview,
    pub(crate) steps: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignChecklistExport {
    pub(crate) version: &'static str,
    pub(crate) checklist: PlayableCampaignPreviewChecklist,
    pub(crate) inspect_targets: Vec<&'static str>,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherAction {
    pub(crate) export: PlayableCampaignChecklistExport,
    pub(crate) run_command: String,
    pub(crate) after_targets: Vec<&'static str>,
    pub(crate) next_seed: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherConfirmation {
    pub(crate) action: PlayableCampaignLauncherAction,
    pub(crate) replay_command: String,
    pub(crate) confirmed: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherSession {
    pub(crate) confirmation: PlayableCampaignLauncherConfirmation,
    pub(crate) session_id: String,
    pub(crate) status: &'static str,
    pub(crate) started_seed: String,
    pub(crate) current_seed: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherResume {
    pub(crate) session: PlayableCampaignLauncherSession,
    pub(crate) status: &'static str,
    pub(crate) resume_seed: String,
    pub(crate) resume_command: String,
    pub(crate) inspect_targets: Vec<&'static str>,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherReport {
    pub(crate) resume: PlayableCampaignLauncherResume,
    pub(crate) status: &'static str,
    pub(crate) start_seed: String,
    pub(crate) resume_seed: String,
    pub(crate) seed_advanced: bool,
    pub(crate) unchanged_plan: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherTelemetry {
    pub(crate) version: &'static str,
    pub(crate) report: PlayableCampaignLauncherReport,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherManifest {
    pub(crate) version: &'static str,
    pub(crate) telemetry: PlayableCampaignLauncherTelemetry,
    pub(crate) manifest_id: String,
    pub(crate) save_status: &'static str,
    pub(crate) readiness_scope: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherRestoreChecklist {
    pub(crate) version: &'static str,
    pub(crate) manifest: PlayableCampaignLauncherManifest,
    pub(crate) checks: Vec<String>,
    pub(crate) ready: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherRestoreReceipt {
    pub(crate) version: &'static str,
    pub(crate) checklist: PlayableCampaignLauncherRestoreChecklist,
    pub(crate) receipt_id: String,
    pub(crate) resumed: bool,
    pub(crate) resumed_seed: String,
    pub(crate) resumed_command: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherCloseout {
    pub(crate) version: &'static str,
    pub(crate) receipt: PlayableCampaignLauncherRestoreReceipt,
    pub(crate) closeout_id: String,
    pub(crate) status: &'static str,
    pub(crate) completed: Vec<&'static str>,
    pub(crate) remaining_inspect: Vec<&'static str>,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherHandoffPacket {
    pub(crate) version: &'static str,
    pub(crate) closeout: PlayableCampaignLauncherCloseout,
    pub(crate) packet_id: String,
    pub(crate) target: &'static str,
    pub(crate) handoff_ready: bool,
    pub(crate) readiness_scope: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherUiSummary {
    pub(crate) version: &'static str,
    pub(crate) packet: PlayableCampaignLauncherHandoffPacket,
    pub(crate) card_id: String,
    pub(crate) title: String,
    pub(crate) subtitle: String,
    pub(crate) cta: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherStartCard {
    pub(crate) version: &'static str,
    pub(crate) confirmation: PlayableCampaignLauncherConfirmation,
    pub(crate) card_id: String,
    pub(crate) title: String,
    pub(crate) subtitle: String,
    pub(crate) cta: &'static str,
    pub(crate) target: &'static str,
    pub(crate) readiness_scope: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherCardComparison {
    pub(crate) version: &'static str,
    pub(crate) start: PlayableCampaignLauncherStartCard,
    pub(crate) resume: PlayableCampaignLauncherUiSummary,
    pub(crate) comparison_id: String,
    pub(crate) seed_change: String,
    pub(crate) target: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherCardExport {
    pub(crate) version: &'static str,
    pub(crate) comparison: PlayableCampaignLauncherCardComparison,
    pub(crate) export_id: String,
    pub(crate) target: &'static str,
    pub(crate) fields: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherCardExportReceipt {
    pub(crate) version: &'static str,
    pub(crate) export: PlayableCampaignLauncherCardExport,
    pub(crate) receipt_id: String,
    pub(crate) accepted: bool,
    pub(crate) required_fields: Vec<&'static str>,
    pub(crate) adoption_target: &'static str,
    pub(crate) readiness_scope: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherAdoptionPacket {
    pub(crate) version: &'static str,
    pub(crate) receipt: PlayableCampaignLauncherCardExportReceipt,
    pub(crate) packet_id: String,
    pub(crate) handoff_target: &'static str,
    pub(crate) adoption_ready: bool,
    pub(crate) ui_cards: Vec<String>,
    pub(crate) readiness_scope: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherRenderCardSlot {
    pub(crate) slot: &'static str,
    pub(crate) card_id: String,
    pub(crate) title: String,
    pub(crate) cta: String,
    pub(crate) command: String,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherUiRenderPacket {
    pub(crate) version: &'static str,
    pub(crate) adoption: PlayableCampaignLauncherAdoptionPacket,
    pub(crate) packet_id: String,
    pub(crate) target: &'static str,
    pub(crate) layout: &'static str,
    pub(crate) render_ready: bool,
    pub(crate) slots: Vec<PlayableCampaignLauncherRenderCardSlot>,
    pub(crate) readiness_scope: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherUiScreenSummary {
    pub(crate) version: &'static str,
    pub(crate) render: PlayableCampaignLauncherUiRenderPacket,
    pub(crate) screen_id: String,
    pub(crate) title: String,
    pub(crate) subtitle: String,
    pub(crate) primary_slot: &'static str,
    pub(crate) secondary_slot: &'static str,
    pub(crate) status: &'static str,
    pub(crate) readiness_scope: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherPlayerChoicePacket {
    pub(crate) version: &'static str,
    pub(crate) screen: PlayableCampaignLauncherUiScreenSummary,
    pub(crate) choice_id: String,
    pub(crate) selected_slot: &'static str,
    pub(crate) selected_card_id: String,
    pub(crate) selected_command: String,
    pub(crate) selected_seed: String,
    pub(crate) status: &'static str,
}

#[derive(Debug, Clone)]
pub(crate) struct PlayableCampaignLauncherCommandReceipt {
    pub(crate) version: &'static str,
    pub(crate) choice: PlayableCampaignLauncherPlayerChoicePacket,
    pub(crate) receipt_id: String,
    pub(crate) command_ready: bool,
    pub(crate) command_kind: &'static str,
    pub(crate) checks: Vec<&'static str>,
    pub(crate) next_boundary: &'static str,
    pub(crate) readiness_scope: &'static str,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct LanternPolicy {
    pub(crate) name: &'static str,
    pub(crate) oil_bonus: i32,
    pub(crate) census_bonus: i32,
    pub(crate) service_bonus: i32,
    pub(crate) trust_bonus: i32,
    pub(crate) upkeep_burden: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct LanternResult {
    pub(crate) run: SimulationRun,
    pub(crate) nights: u32,
    pub(crate) visible_households: i32,
    pub(crate) total_households: i32,
    pub(crate) missed_services: i32,
    pub(crate) lantern_uptime: f64,
    pub(crate) census_accuracy: f64,
    pub(crate) trust: i32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct LanternSummary {
    pub(crate) runs: usize,
    pub(crate) visibility_rate: f64,
    pub(crate) missed_service_rate: f64,
    pub(crate) lantern_uptime: f64,
    pub(crate) census_accuracy: f64,
    pub(crate) average_trust: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct OrchardPolicy {
    pub(crate) name: &'static str,
    pub(crate) maturity_bonus: i32,
    pub(crate) legitimacy_bonus: i32,
    pub(crate) food_bonus: i32,
    pub(crate) memory_bonus: i32,
    pub(crate) blight_risk: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct OrchardResult {
    pub(crate) run: SimulationRun,
    pub(crate) years: u32,
    pub(crate) orchard_maturity: i32,
    pub(crate) law_legitimacy: i32,
    pub(crate) food_yield: i32,
    pub(crate) repeal_cost: i32,
    pub(crate) civic_memory: i32,
    pub(crate) blight_events: u32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct OrchardSummary {
    pub(crate) runs: usize,
    pub(crate) average_maturity: f64,
    pub(crate) average_legitimacy: f64,
    pub(crate) average_food_yield: f64,
    pub(crate) average_repeal_cost: f64,
    pub(crate) average_memory: f64,
    pub(crate) blight_rate: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct BlacksoilPolicy {
    pub(crate) name: &'static str,
    pub(crate) extraction_bonus: i32,
    pub(crate) remediation_bonus: i32,
    pub(crate) vote_bonus: i32,
    pub(crate) ledger_bonus: i32,
    pub(crate) delay_risk: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct BlacksoilResult {
    pub(crate) run: SimulationRun,
    pub(crate) years: u32,
    pub(crate) ore_surplus: i32,
    pub(crate) soil_toxicity: i32,
    pub(crate) farm_yield: i32,
    pub(crate) remediation_labor: i32,
    pub(crate) compact_trust: i32,
    pub(crate) food_debt: i32,
    pub(crate) crisis_years: u32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct BlacksoilSummary {
    pub(crate) runs: usize,
    pub(crate) average_ore_surplus: f64,
    pub(crate) average_soil_toxicity: f64,
    pub(crate) average_farm_yield: f64,
    pub(crate) average_remediation_labor: f64,
    pub(crate) average_compact_trust: f64,
    pub(crate) average_food_debt: f64,
    pub(crate) crisis_rate: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct SaltPolicy {
    pub(crate) name: &'static str,
    pub(crate) storm_harvest_bonus: i32,
    pub(crate) drainage_bonus: i32,
    pub(crate) rotation_bonus: i32,
    pub(crate) seed_reserve_bonus: i32,
    pub(crate) exposure_risk: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct SaltResult {
    pub(crate) run: SimulationRun,
    pub(crate) years: u32,
    pub(crate) storm_yield: i32,
    pub(crate) salt_exposure: i32,
    pub(crate) field_fertility: i32,
    pub(crate) drainage_labor: i32,
    pub(crate) seed_reserve: i32,
    pub(crate) recovery_memory: i32,
    pub(crate) ruined_fields: u32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct SaltSummary {
    pub(crate) runs: usize,
    pub(crate) average_storm_yield: f64,
    pub(crate) average_salt_exposure: f64,
    pub(crate) average_field_fertility: f64,
    pub(crate) average_drainage_labor: f64,
    pub(crate) average_seed_reserve: f64,
    pub(crate) average_recovery_memory: f64,
    pub(crate) ruined_field_rate: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct LowlandPolicy {
    pub(crate) name: &'static str,
    pub(crate) bell_lead_bonus: i32,
    pub(crate) evacuation_bonus: i32,
    pub(crate) stockpile_bonus: i32,
    pub(crate) recovery_bonus: i32,
    pub(crate) wall_bias: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct LowlandResult {
    pub(crate) run: SimulationRun,
    pub(crate) years: u32,
    pub(crate) warning_lead: i32,
    pub(crate) evacuation_capacity: i32,
    pub(crate) mobile_stockpiles: i32,
    pub(crate) goods_saved: i32,
    pub(crate) flood_loss: i32,
    pub(crate) recovery_memory: i32,
    pub(crate) stranded_events: u32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct LowlandSummary {
    pub(crate) runs: usize,
    pub(crate) average_warning_lead: f64,
    pub(crate) average_evacuation_capacity: f64,
    pub(crate) average_mobile_stockpiles: f64,
    pub(crate) average_goods_saved: f64,
    pub(crate) average_flood_loss: f64,
    pub(crate) average_recovery_memory: f64,
    pub(crate) stranded_rate: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct HearthlinePolicy {
    pub(crate) name: &'static str,
    pub(crate) connector_bonus: i32,
    pub(crate) public_room_bonus: i32,
    pub(crate) fuel_share_bonus: i32,
    pub(crate) maintenance_bonus: i32,
    pub(crate) sprawl_risk: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct HearthlineResult {
    pub(crate) run: SimulationRun,
    pub(crate) winters: u32,
    pub(crate) connected_homes: i32,
    pub(crate) heated_rooms: i32,
    pub(crate) fuel_buffer: i32,
    pub(crate) travel_exposure: i32,
    pub(crate) civic_warmth: i32,
    pub(crate) cold_breaks: u32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct HearthlineSummary {
    pub(crate) runs: usize,
    pub(crate) connection_rate: f64,
    pub(crate) average_heated_rooms: f64,
    pub(crate) average_fuel_buffer: f64,
    pub(crate) average_travel_exposure: f64,
    pub(crate) average_civic_warmth: f64,
    pub(crate) cold_break_rate: f64,
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct RootwaterPolicy {
    pub(crate) name: &'static str,
    pub(crate) water_root_bonus: i32,
    pub(crate) farm_root_bonus: i32,
    pub(crate) road_root_bonus: i32,
    pub(crate) housing_root_bonus: i32,
    pub(crate) overgrowth_risk: i32,
}

#[derive(Debug, Clone)]
pub(crate) struct RootwaterResult {
    pub(crate) run: SimulationRun,
    pub(crate) seasons: u32,
    pub(crate) water_flow: i32,
    pub(crate) farm_yield: i32,
    pub(crate) route_capacity: i32,
    pub(crate) housing_canopy: i32,
    pub(crate) terrain_health: i32,
    pub(crate) overgrowth: i32,
    pub(crate) drought_breaks: u32,
    pub(crate) trace: ActorTrace,
    pub(crate) metrics: Vec<SimulationMetric>,
    pub(crate) report: ValidationReport,
}

#[derive(Debug, Clone)]
pub(crate) struct RootwaterSummary {
    pub(crate) runs: usize,
    pub(crate) average_water_flow: f64,
    pub(crate) average_farm_yield: f64,
    pub(crate) average_route_capacity: f64,
    pub(crate) average_housing_canopy: f64,
    pub(crate) average_terrain_health: f64,
    pub(crate) average_overgrowth: f64,
    pub(crate) drought_break_rate: f64,
}
