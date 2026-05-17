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

#[derive(Debug, Clone, Copy)]
struct HouseholdPolicy {
    name: &'static str,
    food_share: i32,
    labor_burden: i32,
    trust_bonus: i32,
    class_bias: i32,
    festival_cadence: u32,
}

#[derive(Debug, Clone)]
struct HouseholdResult {
    run: SimulationRun,
    households: Vec<HouseholdState>,
    seasons: u32,
    unrest_events: u32,
    productivity: i32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct HouseholdState {
    id: &'static str,
    class: &'static str,
    trust: i32,
    morale: i32,
    food_security: i32,
    labor: i32,
}

#[derive(Debug, Clone)]
struct HouseholdSummary {
    runs: usize,
    average_trust: f64,
    average_morale: f64,
    unrest_rate: f64,
    fracture_rate: f64,
    average_productivity: f64,
}

#[derive(Debug, Clone, Copy)]
struct LogisticsPolicy {
    name: &'static str,
    storage_bonus: i32,
    path_bonus: i32,
    carrier_bonus: i32,
    maintenance_bonus: i32,
    service_bonus: i32,
}

#[derive(Debug, Clone)]
struct LogisticsResult {
    run: SimulationRun,
    days: u32,
    delivered: i32,
    demand: i32,
    spoilage: i32,
    bottlenecks: u32,
    service_failures: u32,
    maintenance_debt: i32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct LogisticsSummary {
    runs: usize,
    delivery_rate: f64,
    bottleneck_rate: f64,
    average_spoilage: f64,
    service_failure_rate: f64,
    average_maintenance_debt: f64,
}

#[derive(Debug, Clone, Copy)]
struct StormPolicy {
    name: &'static str,
    carryover_bonus: i32,
    reputation_bonus: i32,
    salvage_bonus: i32,
    impatience_shift: i32,
    abandonment_cost: i32,
}

#[derive(Debug, Clone)]
struct StormResult {
    run: SimulationRun,
    cycles: u32,
    settlements_completed: u32,
    settlements_abandoned: u32,
    carryover: i32,
    reputation: i32,
    impatience: i32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct StormSummary {
    runs: usize,
    completion_rate: f64,
    abandonment_rate: f64,
    average_carryover: f64,
    average_reputation: f64,
    average_impatience: f64,
}

#[derive(Debug, Clone, Copy)]
struct StoryPolicy {
    name: &'static str,
    event_buffer: i32,
    bond_bonus: i32,
    scar_recovery: i32,
    memory_bonus: i32,
    spotlight_risk: i32,
}

#[derive(Debug, Clone)]
struct ColonistState {
    id: &'static str,
    role: &'static str,
    bond: i32,
    stress: i32,
    scars: i32,
    memories: i32,
}

#[derive(Debug, Clone)]
struct StoryResult {
    run: SimulationRun,
    chapters: u32,
    colonists: Vec<ColonistState>,
    memorable_events: u32,
    harm_events: u32,
    continuity: i32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct StorySummary {
    runs: usize,
    average_memorable_events: f64,
    harm_rate: f64,
    average_bond: f64,
    average_stress: f64,
    average_continuity: f64,
}

#[derive(Debug, Clone, Copy)]
struct PrototypeCandidate {
    name: &'static str,
    stream_weights: [f64; 5],
    readiness_bonus: f64,
    risk_penalty: f64,
    signal_policy: &'static str,
}

#[derive(Debug, Clone)]
struct PrototypeScore {
    name: &'static str,
    score: f64,
    strongest_stream: &'static str,
    signal_policy: &'static str,
}

#[derive(Debug, Clone, Copy)]
struct PilgrimPolicy {
    name: &'static str,
    pack_bonus: i32,
    anchor_bonus: i32,
    salvage_bonus: i32,
    pace_bonus: i32,
    strain_shift: i32,
}

#[derive(Debug, Clone)]
struct PilgrimResult {
    run: SimulationRun,
    migrations: u32,
    packed: i32,
    permanent: i32,
    abandoned: i32,
    identity: i32,
    cargo: i32,
    strain: i32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct PilgrimSummary {
    runs: usize,
    average_identity: f64,
    average_cargo: f64,
    average_strain: f64,
    abandonment_rate: f64,
    permanence_rate: f64,
}

#[derive(Debug, Clone, Copy)]
struct MarketPolicy {
    name: &'static str,
    cadence_bonus: i32,
    transparency_bonus: i32,
    ration_bonus: i32,
    rumor_control: i32,
    hoard_pressure: i32,
}

#[derive(Debug, Clone)]
struct MarketResult {
    run: SimulationRun,
    seasons: u32,
    served_households: i32,
    demanded_households: i32,
    hidden_shortages: i32,
    rumors: i32,
    hoarding: i32,
    trust: i32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct MarketSummary {
    runs: usize,
    service_rate: f64,
    hidden_shortage_rate: f64,
    average_rumors: f64,
    average_hoarding: f64,
    average_trust: f64,
}

#[derive(Debug, Clone, Copy)]
struct GranaryPolicy {
    name: &'static str,
    share_bonus: i32,
    audit_bonus: i32,
    reserve_bonus: i32,
    council_bonus: i32,
    free_ride_pressure: i32,
}

#[derive(Debug, Clone)]
struct GranaryResult {
    run: SimulationRun,
    seasons: u32,
    shared_store: i32,
    hamlet_trust: i32,
    contribution_rate: f64,
    withdrawal_pressure: i32,
    free_riding: i32,
    spoilage: i32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct GranarySummary {
    runs: usize,
    average_shared_store: f64,
    average_trust: f64,
    contribution_rate: f64,
    average_withdrawal_pressure: f64,
    average_free_riding: f64,
    average_spoilage: f64,
}

#[derive(Debug, Clone)]
struct LegibleLossResult {
    run: SimulationRun,
    packed: f64,
    shared: f64,
    revealed: f64,
    wasted: f64,
    remembered: f64,
    legibility_score: f64,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct LegibleLossSummary {
    runs: usize,
    packed: f64,
    shared: f64,
    revealed: f64,
    wasted: f64,
    remembered: f64,
    legibility_score: f64,
}

#[derive(Debug, Clone, Copy)]
struct PilgrimLossPolicy {
    name: &'static str,
    pilgrim_policy: &'static str,
    storm_policy: &'static str,
    movement_weight: f64,
    continuity_weight: f64,
    legibility_weight: f64,
}

#[derive(Debug, Clone)]
struct PilgrimLossResult {
    run: SimulationRun,
    movement_identity: f64,
    campaign_continuity: f64,
    loss_legibility: f64,
    abandonment_pressure: f64,
    spine_score: f64,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct PilgrimLossSummary {
    runs: usize,
    movement_identity: f64,
    campaign_continuity: f64,
    loss_legibility: f64,
    abandonment_pressure: f64,
    spine_score: f64,
}

#[derive(Debug, Clone)]
struct PlayableSliceDecision {
    phase: &'static str,
    verb: &'static str,
    decision: String,
    consequence: String,
}

#[derive(Debug, Clone)]
struct PlayableLossLedgerEntry {
    category: &'static str,
    label: &'static str,
    value: f64,
    explanation: String,
}

#[derive(Debug, Clone, Copy)]
struct PlayablePackChoice {
    name: &'static str,
    label: &'static str,
    pack_shift: i32,
    cargo_shift: i32,
    identity_shift: i32,
    strain_shift: i32,
    anchor_shift: i32,
    abandon_shift: i32,
    carryover_shift: i32,
    reputation_shift: i32,
    memory_shift: i32,
    readiness_shift: f64,
}

#[derive(Debug, Clone, Copy)]
struct PlayableRouteChoice {
    name: &'static str,
    label: &'static str,
    strain_shift: i32,
    abandon_shift: i32,
    anchor_shift: i32,
    carryover_shift: i32,
    reputation_shift: i32,
    memory_shift: i32,
    loss_severity_shift: f64,
    readiness_shift: f64,
}

#[derive(Debug, Clone, Copy)]
struct PlayableAnchorChoice {
    name: &'static str,
    label: &'static str,
    anchor_shift: i32,
    salvage_shift: i32,
    abandon_shift: i32,
    carryover_shift: i32,
    reputation_shift: i32,
    memory_shift: i32,
    loss_severity_shift: f64,
    readiness_shift: f64,
}

#[derive(Debug, Clone)]
struct PlayableSliceResult {
    run: SimulationRun,
    pack_choice: &'static str,
    route_choice: &'static str,
    anchor_choice: &'static str,
    decisions: Vec<PlayableSliceDecision>,
    loss_ledger: Vec<PlayableLossLedgerEntry>,
    packed_structures: i32,
    anchored_structures: i32,
    salvaged_structures: i32,
    abandoned_structures: i32,
    carryover: i32,
    reputation: i32,
    memory: i32,
    visible_loss_severity: f64,
    playable_readiness: f64,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone, Copy)]
struct PlayablePlan {
    name: &'static str,
    label: &'static str,
    pack: &'static str,
    route: &'static str,
    anchor: &'static str,
}

#[derive(Debug, Clone)]
struct PlayablePlanComparison {
    baseline: PlayableSliceResult,
    candidate: PlayableSliceResult,
    report: ComparisonReport,
}

#[derive(Debug, Clone)]
struct PlayablePlanRecommendation {
    goal: &'static str,
    plan: PlayablePlan,
    result: PlayableSliceResult,
    score: f64,
    reason: String,
    prompt: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignHandoff {
    goal: &'static str,
    plan: PlayablePlan,
    first_run: PlayableSliceResult,
    next_run: PlayableSliceResult,
    inherited_memory: i32,
    inherited_carryover: i32,
    inherited_reputation: i32,
    next_memory: i32,
    next_carryover: i32,
    next_reputation: i32,
    continuity_score: f64,
}

#[derive(Debug, Clone)]
struct PlayableCampaignSummary {
    handoff: PlayableCampaignHandoff,
    arc_lines: Vec<String>,
    inherited_total: i32,
    next_base_total: i32,
    next_inherited_total: i32,
    total_gain: i32,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLog {
    preset: Option<PlayableCampaignPreset>,
    goals: Vec<&'static str>,
    entries: Vec<PlayableCampaignSummary>,
    total_continuity_gain: i32,
    average_continuity_score: f64,
    final_seed: String,
    best_goal: &'static str,
    best_plan: PlayablePlan,
}

#[derive(Debug, Clone, Copy)]
struct PlayableCampaignPreset {
    name: &'static str,
    label: &'static str,
    goals: &'static [&'static str],
}

#[derive(Debug, Clone)]
struct PlayableCampaignReplayContract {
    version: &'static str,
    input_seed: String,
    input_preset: Option<PlayableCampaignPreset>,
    input_goals: Vec<&'static str>,
    policy_name: &'static str,
    log: PlayableCampaignLog,
    replay_command: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignPresetResult {
    preset: PlayableCampaignPreset,
    log: PlayableCampaignLog,
}

#[derive(Debug, Clone)]
struct PlayableCampaignPresetComparison {
    results: Vec<PlayableCampaignPresetResult>,
    best_preset: PlayableCampaignPreset,
    best_total_gain: i32,
    best_average_score: f64,
}

#[derive(Debug, Clone)]
struct PlayableCampaignPresetRecommendation {
    priority: &'static str,
    preset: PlayableCampaignPreset,
    log: PlayableCampaignLog,
    score: f64,
    reason: String,
    replay_command: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignReplayPreview {
    recommendation: PlayableCampaignPresetRecommendation,
    contract: PlayableCampaignReplayContract,
    first_goal: &'static str,
    first_plan: PlayablePlan,
    first_playable_command: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignPreviewChecklist {
    preview: PlayableCampaignReplayPreview,
    steps: Vec<String>,
}

#[derive(Debug, Clone)]
struct PlayableCampaignChecklistExport {
    version: &'static str,
    checklist: PlayableCampaignPreviewChecklist,
    inspect_targets: Vec<&'static str>,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherAction {
    export: PlayableCampaignChecklistExport,
    run_command: String,
    after_targets: Vec<&'static str>,
    next_seed: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherConfirmation {
    action: PlayableCampaignLauncherAction,
    replay_command: String,
    confirmed: bool,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherSession {
    confirmation: PlayableCampaignLauncherConfirmation,
    session_id: String,
    status: &'static str,
    started_seed: String,
    current_seed: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherResume {
    session: PlayableCampaignLauncherSession,
    status: &'static str,
    resume_seed: String,
    resume_command: String,
    inspect_targets: Vec<&'static str>,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherReport {
    resume: PlayableCampaignLauncherResume,
    status: &'static str,
    start_seed: String,
    resume_seed: String,
    seed_advanced: bool,
    unchanged_plan: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherTelemetry {
    version: &'static str,
    report: PlayableCampaignLauncherReport,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherManifest {
    version: &'static str,
    telemetry: PlayableCampaignLauncherTelemetry,
    manifest_id: String,
    save_status: &'static str,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherRestoreChecklist {
    version: &'static str,
    manifest: PlayableCampaignLauncherManifest,
    checks: Vec<String>,
    ready: bool,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherRestoreReceipt {
    version: &'static str,
    checklist: PlayableCampaignLauncherRestoreChecklist,
    receipt_id: String,
    resumed: bool,
    resumed_seed: String,
    resumed_command: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherCloseout {
    version: &'static str,
    receipt: PlayableCampaignLauncherRestoreReceipt,
    closeout_id: String,
    status: &'static str,
    completed: Vec<&'static str>,
    remaining_inspect: Vec<&'static str>,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherHandoffPacket {
    version: &'static str,
    closeout: PlayableCampaignLauncherCloseout,
    packet_id: String,
    target: &'static str,
    handoff_ready: bool,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherUiSummary {
    version: &'static str,
    packet: PlayableCampaignLauncherHandoffPacket,
    card_id: String,
    title: String,
    subtitle: String,
    cta: &'static str,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherStartCard {
    version: &'static str,
    confirmation: PlayableCampaignLauncherConfirmation,
    card_id: String,
    title: String,
    subtitle: String,
    cta: &'static str,
    target: &'static str,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherCardComparison {
    version: &'static str,
    start: PlayableCampaignLauncherStartCard,
    resume: PlayableCampaignLauncherUiSummary,
    comparison_id: String,
    seed_change: String,
    target: &'static str,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherCardExport {
    version: &'static str,
    comparison: PlayableCampaignLauncherCardComparison,
    export_id: String,
    target: &'static str,
    fields: Vec<(String, String)>,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherCardExportReceipt {
    version: &'static str,
    export: PlayableCampaignLauncherCardExport,
    receipt_id: String,
    accepted: bool,
    required_fields: Vec<&'static str>,
    adoption_target: &'static str,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherAdoptionPacket {
    version: &'static str,
    receipt: PlayableCampaignLauncherCardExportReceipt,
    packet_id: String,
    handoff_target: &'static str,
    adoption_ready: bool,
    ui_cards: Vec<String>,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherRenderCardSlot {
    slot: &'static str,
    card_id: String,
    title: String,
    cta: String,
    command: String,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherUiRenderPacket {
    version: &'static str,
    adoption: PlayableCampaignLauncherAdoptionPacket,
    packet_id: String,
    target: &'static str,
    layout: &'static str,
    render_ready: bool,
    slots: Vec<PlayableCampaignLauncherRenderCardSlot>,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherUiScreenSummary {
    version: &'static str,
    render: PlayableCampaignLauncherUiRenderPacket,
    screen_id: String,
    title: String,
    subtitle: String,
    primary_slot: &'static str,
    secondary_slot: &'static str,
    status: &'static str,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherPlayerChoicePacket {
    version: &'static str,
    screen: PlayableCampaignLauncherUiScreenSummary,
    choice_id: String,
    selected_slot: &'static str,
    selected_card_id: String,
    selected_command: String,
    selected_seed: String,
    status: &'static str,
}

#[derive(Debug, Clone)]
struct PlayableCampaignLauncherCommandReceipt {
    version: &'static str,
    choice: PlayableCampaignLauncherPlayerChoicePacket,
    receipt_id: String,
    command_ready: bool,
    command_kind: &'static str,
    checks: Vec<&'static str>,
    next_boundary: &'static str,
}

#[derive(Debug, Clone, Copy)]
struct LanternPolicy {
    name: &'static str,
    oil_bonus: i32,
    census_bonus: i32,
    service_bonus: i32,
    trust_bonus: i32,
    upkeep_burden: i32,
}

#[derive(Debug, Clone)]
struct LanternResult {
    run: SimulationRun,
    nights: u32,
    visible_households: i32,
    total_households: i32,
    missed_services: i32,
    lantern_uptime: f64,
    census_accuracy: f64,
    trust: i32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct LanternSummary {
    runs: usize,
    visibility_rate: f64,
    missed_service_rate: f64,
    lantern_uptime: f64,
    census_accuracy: f64,
    average_trust: f64,
}

#[derive(Debug, Clone, Copy)]
struct OrchardPolicy {
    name: &'static str,
    maturity_bonus: i32,
    legitimacy_bonus: i32,
    food_bonus: i32,
    memory_bonus: i32,
    blight_risk: i32,
}

#[derive(Debug, Clone)]
struct OrchardResult {
    run: SimulationRun,
    years: u32,
    orchard_maturity: i32,
    law_legitimacy: i32,
    food_yield: i32,
    repeal_cost: i32,
    civic_memory: i32,
    blight_events: u32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct OrchardSummary {
    runs: usize,
    average_maturity: f64,
    average_legitimacy: f64,
    average_food_yield: f64,
    average_repeal_cost: f64,
    average_memory: f64,
    blight_rate: f64,
}

#[derive(Debug, Clone, Copy)]
struct BlacksoilPolicy {
    name: &'static str,
    extraction_bonus: i32,
    remediation_bonus: i32,
    vote_bonus: i32,
    ledger_bonus: i32,
    delay_risk: i32,
}

#[derive(Debug, Clone)]
struct BlacksoilResult {
    run: SimulationRun,
    years: u32,
    ore_surplus: i32,
    soil_toxicity: i32,
    farm_yield: i32,
    remediation_labor: i32,
    compact_trust: i32,
    food_debt: i32,
    crisis_years: u32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct BlacksoilSummary {
    runs: usize,
    average_ore_surplus: f64,
    average_soil_toxicity: f64,
    average_farm_yield: f64,
    average_remediation_labor: f64,
    average_compact_trust: f64,
    average_food_debt: f64,
    crisis_rate: f64,
}

#[derive(Debug, Clone, Copy)]
struct SaltPolicy {
    name: &'static str,
    storm_harvest_bonus: i32,
    drainage_bonus: i32,
    rotation_bonus: i32,
    seed_reserve_bonus: i32,
    exposure_risk: i32,
}

#[derive(Debug, Clone)]
struct SaltResult {
    run: SimulationRun,
    years: u32,
    storm_yield: i32,
    salt_exposure: i32,
    field_fertility: i32,
    drainage_labor: i32,
    seed_reserve: i32,
    recovery_memory: i32,
    ruined_fields: u32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct SaltSummary {
    runs: usize,
    average_storm_yield: f64,
    average_salt_exposure: f64,
    average_field_fertility: f64,
    average_drainage_labor: f64,
    average_seed_reserve: f64,
    average_recovery_memory: f64,
    ruined_field_rate: f64,
}

#[derive(Debug, Clone, Copy)]
struct LowlandPolicy {
    name: &'static str,
    bell_lead_bonus: i32,
    evacuation_bonus: i32,
    stockpile_bonus: i32,
    recovery_bonus: i32,
    wall_bias: i32,
}

#[derive(Debug, Clone)]
struct LowlandResult {
    run: SimulationRun,
    years: u32,
    warning_lead: i32,
    evacuation_capacity: i32,
    mobile_stockpiles: i32,
    goods_saved: i32,
    flood_loss: i32,
    recovery_memory: i32,
    stranded_events: u32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct LowlandSummary {
    runs: usize,
    average_warning_lead: f64,
    average_evacuation_capacity: f64,
    average_mobile_stockpiles: f64,
    average_goods_saved: f64,
    average_flood_loss: f64,
    average_recovery_memory: f64,
    stranded_rate: f64,
}

#[derive(Debug, Clone, Copy)]
struct HearthlinePolicy {
    name: &'static str,
    connector_bonus: i32,
    public_room_bonus: i32,
    fuel_share_bonus: i32,
    maintenance_bonus: i32,
    sprawl_risk: i32,
}

#[derive(Debug, Clone)]
struct HearthlineResult {
    run: SimulationRun,
    winters: u32,
    connected_homes: i32,
    heated_rooms: i32,
    fuel_buffer: i32,
    travel_exposure: i32,
    civic_warmth: i32,
    cold_breaks: u32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct HearthlineSummary {
    runs: usize,
    connection_rate: f64,
    average_heated_rooms: f64,
    average_fuel_buffer: f64,
    average_travel_exposure: f64,
    average_civic_warmth: f64,
    cold_break_rate: f64,
}

#[derive(Debug, Clone, Copy)]
struct RootwaterPolicy {
    name: &'static str,
    water_root_bonus: i32,
    farm_root_bonus: i32,
    road_root_bonus: i32,
    housing_root_bonus: i32,
    overgrowth_risk: i32,
}

#[derive(Debug, Clone)]
struct RootwaterResult {
    run: SimulationRun,
    seasons: u32,
    water_flow: i32,
    farm_yield: i32,
    route_capacity: i32,
    housing_canopy: i32,
    terrain_health: i32,
    overgrowth: i32,
    drought_breaks: u32,
    trace: ActorTrace,
    metrics: Vec<SimulationMetric>,
    report: ValidationReport,
}

#[derive(Debug, Clone)]
struct RootwaterSummary {
    runs: usize,
    average_water_flow: f64,
    average_farm_yield: f64,
    average_route_capacity: f64,
    average_housing_canopy: f64,
    average_terrain_health: f64,
    average_overgrowth: f64,
    drought_break_rate: f64,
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

const HOUSEHOLD_BASELINE: HouseholdPolicy = HouseholdPolicy {
    name: "baseline",
    food_share: 0,
    labor_burden: 0,
    trust_bonus: 0,
    class_bias: 0,
    festival_cadence: 0,
};

const HOUSEHOLD_POLICIES: &[HouseholdPolicy] = &[
    HOUSEHOLD_BASELINE,
    HouseholdPolicy {
        name: "equal-rations",
        food_share: 8,
        labor_burden: 1,
        trust_bonus: 8,
        class_bias: -8,
        festival_cadence: 0,
    },
    HouseholdPolicy {
        name: "work-crews",
        food_share: 0,
        labor_burden: 4,
        trust_bonus: -4,
        class_bias: 2,
        festival_cadence: 0,
    },
    HouseholdPolicy {
        name: "winter-festival",
        food_share: -3,
        labor_burden: -1,
        trust_bonus: 5,
        class_bias: 0,
        festival_cadence: 2,
    },
    HouseholdPolicy {
        name: "strict-law",
        food_share: -2,
        labor_burden: 5,
        trust_bonus: -10,
        class_bias: 8,
        festival_cadence: 0,
    },
    HouseholdPolicy {
        name: "common-granary",
        food_share: 10,
        labor_burden: 2,
        trust_bonus: 12,
        class_bias: -4,
        festival_cadence: 3,
    },
];

const LOGISTICS_BASELINE: LogisticsPolicy = LogisticsPolicy {
    name: "baseline",
    storage_bonus: 0,
    path_bonus: 0,
    carrier_bonus: 0,
    maintenance_bonus: 0,
    service_bonus: 0,
};

const LOGISTICS_POLICIES: &[LogisticsPolicy] = &[
    LOGISTICS_BASELINE,
    LogisticsPolicy {
        name: "granary-grid",
        storage_bonus: 24,
        path_bonus: 4,
        carrier_bonus: 0,
        maintenance_bonus: 0,
        service_bonus: 3,
    },
    LogisticsPolicy {
        name: "road-crews",
        storage_bonus: 0,
        path_bonus: 16,
        carrier_bonus: 8,
        maintenance_bonus: 2,
        service_bonus: 0,
    },
    LogisticsPolicy {
        name: "warehouse-first",
        storage_bonus: 36,
        path_bonus: -2,
        carrier_bonus: 4,
        maintenance_bonus: -1,
        service_bonus: 2,
    },
    LogisticsPolicy {
        name: "maintenance-first",
        storage_bonus: 8,
        path_bonus: 8,
        carrier_bonus: 2,
        maintenance_bonus: 14,
        service_bonus: 5,
    },
];

const STORM_BASELINE: StormPolicy = StormPolicy {
    name: "baseline",
    carryover_bonus: 0,
    reputation_bonus: 0,
    salvage_bonus: 0,
    impatience_shift: 0,
    abandonment_cost: 0,
};

const STORM_POLICIES: &[StormPolicy] = &[
    STORM_BASELINE,
    StormPolicy {
        name: "fast-charter",
        carryover_bonus: -4,
        reputation_bonus: 10,
        salvage_bonus: 0,
        impatience_shift: -5,
        abandonment_cost: 4,
    },
    StormPolicy {
        name: "salvage-law",
        carryover_bonus: 4,
        reputation_bonus: -2,
        salvage_bonus: 16,
        impatience_shift: 3,
        abandonment_cost: -8,
    },
    StormPolicy {
        name: "reputation-first",
        carryover_bonus: 0,
        reputation_bonus: 18,
        salvage_bonus: 2,
        impatience_shift: -2,
        abandonment_cost: 6,
    },
    StormPolicy {
        name: "pilgrim-engine",
        carryover_bonus: 14,
        reputation_bonus: 8,
        salvage_bonus: 10,
        impatience_shift: -8,
        abandonment_cost: -10,
    },
];

const STORY_BASELINE: StoryPolicy = StoryPolicy {
    name: "baseline",
    event_buffer: 0,
    bond_bonus: 0,
    scar_recovery: 0,
    memory_bonus: 0,
    spotlight_risk: 0,
};

const STORY_POLICIES: &[StoryPolicy] = &[
    STORY_BASELINE,
    StoryPolicy {
        name: "incident-board",
        event_buffer: 10,
        bond_bonus: 2,
        scar_recovery: 3,
        memory_bonus: 4,
        spotlight_risk: -3,
    },
    StoryPolicy {
        name: "kinship-council",
        event_buffer: 4,
        bond_bonus: 12,
        scar_recovery: 5,
        memory_bonus: 2,
        spotlight_risk: 0,
    },
    StoryPolicy {
        name: "hero-spotlight",
        event_buffer: -4,
        bond_bonus: 3,
        scar_recovery: -2,
        memory_bonus: 12,
        spotlight_risk: 10,
    },
    StoryPolicy {
        name: "chronicle-keepers",
        event_buffer: -8,
        bond_bonus: 10,
        scar_recovery: 8,
        memory_bonus: 10,
        spotlight_risk: -6,
    },
];

const STREAM_NAMES: [&str; 5] = [
    "first-winter",
    "household",
    "logistics",
    "storm-cycle",
    "story-colony",
];

const PROTOTYPE_CANDIDATES: &[PrototypeCandidate] = &[
    PrototypeCandidate {
        name: "Hearthline",
        stream_weights: [0.45, 0.25, 0.25, 0.00, 0.05],
        readiness_bonus: 8.0,
        risk_penalty: 4.0,
        signal_policy: "storehouse-first",
    },
    PrototypeCandidate {
        name: "Lowland Bell",
        stream_weights: [0.35, 0.05, 0.35, 0.15, 0.10],
        readiness_bonus: 5.0,
        risk_penalty: 7.0,
        signal_policy: "maintenance-first",
    },
    PrototypeCandidate {
        name: "The Common Granary",
        stream_weights: [0.20, 0.50, 0.25, 0.00, 0.05],
        readiness_bonus: 12.0,
        risk_penalty: 2.0,
        signal_policy: "common-granary",
    },
    PrototypeCandidate {
        name: "Rootwater",
        stream_weights: [0.10, 0.05, 0.65, 0.05, 0.15],
        readiness_bonus: 6.0,
        risk_penalty: 8.0,
        signal_policy: "maintenance-first",
    },
    PrototypeCandidate {
        name: "Salt Year",
        stream_weights: [0.35, 0.15, 0.20, 0.20, 0.10],
        readiness_bonus: 5.0,
        risk_penalty: 8.0,
        signal_policy: "salvage-law",
    },
    PrototypeCandidate {
        name: "Lantern Census",
        stream_weights: [0.10, 0.25, 0.20, 0.05, 0.40],
        readiness_bonus: 10.0,
        risk_penalty: 3.0,
        signal_policy: "chronicle-keepers",
    },
    PrototypeCandidate {
        name: "Pilgrim Engine",
        stream_weights: [0.10, 0.05, 0.15, 0.65, 0.05],
        readiness_bonus: 11.0,
        risk_penalty: 3.0,
        signal_policy: "pilgrim-engine",
    },
    PrototypeCandidate {
        name: "Orchard Law",
        stream_weights: [0.15, 0.45, 0.15, 0.00, 0.25],
        readiness_bonus: 7.0,
        risk_penalty: 5.0,
        signal_policy: "common-granary",
    },
    PrototypeCandidate {
        name: "Blacksoil Compact",
        stream_weights: [0.20, 0.35, 0.25, 0.05, 0.15],
        readiness_bonus: 6.0,
        risk_penalty: 7.0,
        signal_policy: "common-granary",
    },
    PrototypeCandidate {
        name: "The Last Market Day",
        stream_weights: [0.05, 0.25, 0.55, 0.00, 0.15],
        readiness_bonus: 9.0,
        risk_penalty: 3.0,
        signal_policy: "maintenance-first",
    },
];

const PILGRIM_BASELINE: PilgrimPolicy = PilgrimPolicy {
    name: "baseline",
    pack_bonus: 0,
    anchor_bonus: 0,
    salvage_bonus: 0,
    pace_bonus: 0,
    strain_shift: 0,
};

const PILGRIM_POLICIES: &[PilgrimPolicy] = &[
    PILGRIM_BASELINE,
    PilgrimPolicy {
        name: "pack-light",
        pack_bonus: 14,
        anchor_bonus: -6,
        salvage_bonus: 2,
        pace_bonus: 8,
        strain_shift: -4,
    },
    PilgrimPolicy {
        name: "anchor-shrines",
        pack_bonus: -3,
        anchor_bonus: 18,
        salvage_bonus: 0,
        pace_bonus: -4,
        strain_shift: 2,
    },
    PilgrimPolicy {
        name: "salvage-caravan",
        pack_bonus: 6,
        anchor_bonus: 2,
        salvage_bonus: 18,
        pace_bonus: 0,
        strain_shift: 3,
    },
    PilgrimPolicy {
        name: "balanced-pilgrim",
        pack_bonus: 12,
        anchor_bonus: 12,
        salvage_bonus: 10,
        pace_bonus: 6,
        strain_shift: -8,
    },
];

const MARKET_BASELINE: MarketPolicy = MarketPolicy {
    name: "baseline",
    cadence_bonus: 0,
    transparency_bonus: 0,
    ration_bonus: 0,
    rumor_control: 0,
    hoard_pressure: 0,
};

const MARKET_POLICIES: &[MarketPolicy] = &[
    MARKET_BASELINE,
    MarketPolicy {
        name: "weekly-stalls",
        cadence_bonus: 14,
        transparency_bonus: 2,
        ration_bonus: 0,
        rumor_control: 4,
        hoard_pressure: -2,
    },
    MarketPolicy {
        name: "public-ledger",
        cadence_bonus: 4,
        transparency_bonus: 16,
        ration_bonus: 2,
        rumor_control: 10,
        hoard_pressure: -6,
    },
    MarketPolicy {
        name: "ration-tokens",
        cadence_bonus: 2,
        transparency_bonus: 4,
        ration_bonus: 16,
        rumor_control: 2,
        hoard_pressure: -8,
    },
    MarketPolicy {
        name: "market-commons",
        cadence_bonus: 12,
        transparency_bonus: 12,
        ration_bonus: 10,
        rumor_control: 12,
        hoard_pressure: -12,
    },
];

const GRANARY_BASELINE: GranaryPolicy = GranaryPolicy {
    name: "baseline",
    share_bonus: 0,
    audit_bonus: 0,
    reserve_bonus: 0,
    council_bonus: 0,
    free_ride_pressure: 0,
};

const GRANARY_POLICIES: &[GranaryPolicy] = &[
    GRANARY_BASELINE,
    GranaryPolicy {
        name: "local-bins",
        share_bonus: -4,
        audit_bonus: 2,
        reserve_bonus: 10,
        council_bonus: 0,
        free_ride_pressure: -4,
    },
    GranaryPolicy {
        name: "open-ledger",
        share_bonus: 4,
        audit_bonus: 16,
        reserve_bonus: 2,
        council_bonus: 6,
        free_ride_pressure: -8,
    },
    GranaryPolicy {
        name: "labor-tithe",
        share_bonus: 12,
        audit_bonus: 4,
        reserve_bonus: 4,
        council_bonus: -2,
        free_ride_pressure: 6,
    },
    GranaryPolicy {
        name: "common-covenant",
        share_bonus: 12,
        audit_bonus: 12,
        reserve_bonus: 10,
        council_bonus: 12,
        free_ride_pressure: -10,
    },
];

const LANTERN_BASELINE: LanternPolicy = LanternPolicy {
    name: "baseline",
    oil_bonus: 0,
    census_bonus: 0,
    service_bonus: 0,
    trust_bonus: 0,
    upkeep_burden: 0,
};

const LANTERN_POLICIES: &[LanternPolicy] = &[
    LANTERN_BASELINE,
    LanternPolicy {
        name: "oil-ration",
        oil_bonus: 16,
        census_bonus: 0,
        service_bonus: 2,
        trust_bonus: -2,
        upkeep_burden: 2,
    },
    LanternPolicy {
        name: "census-walkers",
        oil_bonus: 4,
        census_bonus: 18,
        service_bonus: 8,
        trust_bonus: 6,
        upkeep_burden: 4,
    },
    LanternPolicy {
        name: "signal-windows",
        oil_bonus: 8,
        census_bonus: 8,
        service_bonus: 14,
        trust_bonus: 4,
        upkeep_burden: 0,
    },
    LanternPolicy {
        name: "night-watch",
        oil_bonus: 14,
        census_bonus: 16,
        service_bonus: 14,
        trust_bonus: 10,
        upkeep_burden: -6,
    },
];

const ORCHARD_BASELINE: OrchardPolicy = OrchardPolicy {
    name: "baseline",
    maturity_bonus: 0,
    legitimacy_bonus: 0,
    food_bonus: 0,
    memory_bonus: 0,
    blight_risk: 0,
};

const ORCHARD_POLICIES: &[OrchardPolicy] = &[
    ORCHARD_BASELINE,
    OrchardPolicy {
        name: "quick-decrees",
        maturity_bonus: -6,
        legitimacy_bonus: 12,
        food_bonus: -2,
        memory_bonus: 2,
        blight_risk: 4,
    },
    OrchardPolicy {
        name: "deep-roots",
        maturity_bonus: 16,
        legitimacy_bonus: 4,
        food_bonus: 10,
        memory_bonus: 8,
        blight_risk: 2,
    },
    OrchardPolicy {
        name: "harvest-charter",
        maturity_bonus: 8,
        legitimacy_bonus: 8,
        food_bonus: 18,
        memory_bonus: 4,
        blight_risk: 8,
    },
    OrchardPolicy {
        name: "living-law",
        maturity_bonus: 14,
        legitimacy_bonus: 14,
        food_bonus: 12,
        memory_bonus: 16,
        blight_risk: -4,
    },
];

const BLACKSOIL_BASELINE: BlacksoilPolicy = BlacksoilPolicy {
    name: "baseline",
    extraction_bonus: 0,
    remediation_bonus: 0,
    vote_bonus: 0,
    ledger_bonus: 0,
    delay_risk: 0,
};

const BLACKSOIL_POLICIES: &[BlacksoilPolicy] = &[
    BLACKSOIL_BASELINE,
    BlacksoilPolicy {
        name: "deep-shafts",
        extraction_bonus: 18,
        remediation_bonus: -4,
        vote_bonus: -3,
        ledger_bonus: 0,
        delay_risk: 8,
    },
    BlacksoilPolicy {
        name: "rotation-vote",
        extraction_bonus: 4,
        remediation_bonus: 12,
        vote_bonus: 12,
        ledger_bonus: 2,
        delay_risk: -3,
    },
    BlacksoilPolicy {
        name: "slag-ledger",
        extraction_bonus: 8,
        remediation_bonus: 6,
        vote_bonus: 4,
        ledger_bonus: 14,
        delay_risk: -5,
    },
    BlacksoilPolicy {
        name: "blacksoil-compact",
        extraction_bonus: 10,
        remediation_bonus: 14,
        vote_bonus: 12,
        ledger_bonus: 12,
        delay_risk: -8,
    },
];

const SALT_BASELINE: SaltPolicy = SaltPolicy {
    name: "baseline",
    storm_harvest_bonus: 0,
    drainage_bonus: 0,
    rotation_bonus: 0,
    seed_reserve_bonus: 0,
    exposure_risk: 0,
};

const SALT_POLICIES: &[SaltPolicy] = &[
    SALT_BASELINE,
    SaltPolicy {
        name: "storm-harvest",
        storm_harvest_bonus: 18,
        drainage_bonus: -2,
        rotation_bonus: -2,
        seed_reserve_bonus: 0,
        exposure_risk: 9,
    },
    SaltPolicy {
        name: "dike-wall",
        storm_harvest_bonus: -5,
        drainage_bonus: 14,
        rotation_bonus: 2,
        seed_reserve_bonus: 3,
        exposure_risk: -9,
    },
    SaltPolicy {
        name: "marsh-rotation",
        storm_harvest_bonus: 7,
        drainage_bonus: 8,
        rotation_bonus: 15,
        seed_reserve_bonus: 7,
        exposure_risk: -6,
    },
    SaltPolicy {
        name: "salt-year",
        storm_harvest_bonus: 11,
        drainage_bonus: 12,
        rotation_bonus: 13,
        seed_reserve_bonus: 12,
        exposure_risk: -8,
    },
];

const LOWLAND_BASELINE: LowlandPolicy = LowlandPolicy {
    name: "baseline",
    bell_lead_bonus: 0,
    evacuation_bonus: 0,
    stockpile_bonus: 0,
    recovery_bonus: 0,
    wall_bias: 0,
};

const LOWLAND_POLICIES: &[LowlandPolicy] = &[
    LOWLAND_BASELINE,
    LowlandPolicy {
        name: "high-walls",
        bell_lead_bonus: -3,
        evacuation_bonus: -2,
        stockpile_bonus: -2,
        recovery_bonus: 1,
        wall_bias: 16,
    },
    LowlandPolicy {
        name: "early-bells",
        bell_lead_bonus: 16,
        evacuation_bonus: 5,
        stockpile_bonus: 3,
        recovery_bonus: 5,
        wall_bias: -2,
    },
    LowlandPolicy {
        name: "raft-muster",
        bell_lead_bonus: 6,
        evacuation_bonus: 15,
        stockpile_bonus: 10,
        recovery_bonus: 7,
        wall_bias: -5,
    },
    LowlandPolicy {
        name: "lowland-bell",
        bell_lead_bonus: 14,
        evacuation_bonus: 14,
        stockpile_bonus: 12,
        recovery_bonus: 12,
        wall_bias: -8,
    },
];

const HEARTHLINE_BASELINE: HearthlinePolicy = HearthlinePolicy {
    name: "baseline",
    connector_bonus: 0,
    public_room_bonus: 0,
    fuel_share_bonus: 0,
    maintenance_bonus: 0,
    sprawl_risk: 0,
};

const HEARTHLINE_POLICIES: &[HearthlinePolicy] = &[
    HEARTHLINE_BASELINE,
    HearthlinePolicy {
        name: "isolated-stoves",
        connector_bonus: -6,
        public_room_bonus: -4,
        fuel_share_bonus: 5,
        maintenance_bonus: -2,
        sprawl_risk: 10,
    },
    HearthlinePolicy {
        name: "heated-halls",
        connector_bonus: 7,
        public_room_bonus: 15,
        fuel_share_bonus: 4,
        maintenance_bonus: 5,
        sprawl_risk: 2,
    },
    HearthlinePolicy {
        name: "covered-ways",
        connector_bonus: 16,
        public_room_bonus: 6,
        fuel_share_bonus: 6,
        maintenance_bonus: 10,
        sprawl_risk: -5,
    },
    HearthlinePolicy {
        name: "hearthline",
        connector_bonus: 15,
        public_room_bonus: 14,
        fuel_share_bonus: 12,
        maintenance_bonus: 12,
        sprawl_risk: -8,
    },
];

const ROOTWATER_BASELINE: RootwaterPolicy = RootwaterPolicy {
    name: "baseline",
    water_root_bonus: 0,
    farm_root_bonus: 0,
    road_root_bonus: 0,
    housing_root_bonus: 0,
    overgrowth_risk: 0,
};

const ROOTWATER_POLICIES: &[RootwaterPolicy] = &[
    ROOTWATER_BASELINE,
    RootwaterPolicy {
        name: "deep-wells",
        water_root_bonus: 16,
        farm_root_bonus: -2,
        road_root_bonus: -4,
        housing_root_bonus: 0,
        overgrowth_risk: 8,
    },
    RootwaterPolicy {
        name: "terrace-roots",
        water_root_bonus: 5,
        farm_root_bonus: 16,
        road_root_bonus: 2,
        housing_root_bonus: 4,
        overgrowth_risk: 5,
    },
    RootwaterPolicy {
        name: "living-causeways",
        water_root_bonus: 4,
        farm_root_bonus: 5,
        road_root_bonus: 16,
        housing_root_bonus: 6,
        overgrowth_risk: -3,
    },
    RootwaterPolicy {
        name: "rootwater",
        water_root_bonus: 13,
        farm_root_bonus: 12,
        road_root_bonus: 12,
        housing_root_bonus: 10,
        overgrowth_risk: -6,
    },
];

const PILGRIM_LOSS_BASELINE: PilgrimLossPolicy = PilgrimLossPolicy {
    name: "baseline",
    pilgrim_policy: "baseline",
    storm_policy: "baseline",
    movement_weight: 1.0,
    continuity_weight: 1.0,
    legibility_weight: 1.0,
};

const PILGRIM_LOSS_POLICIES: &[PilgrimLossPolicy] = &[
    PILGRIM_LOSS_BASELINE,
    PilgrimLossPolicy {
        name: "migration-only",
        pilgrim_policy: "balanced-pilgrim",
        storm_policy: "baseline",
        movement_weight: 1.2,
        continuity_weight: 0.8,
        legibility_weight: 1.0,
    },
    PilgrimLossPolicy {
        name: "campaign-only",
        pilgrim_policy: "baseline",
        storm_policy: "pilgrim-engine",
        movement_weight: 0.8,
        continuity_weight: 1.2,
        legibility_weight: 1.0,
    },
    PilgrimLossPolicy {
        name: "pilgrim-loss",
        pilgrim_policy: "balanced-pilgrim",
        storm_policy: "pilgrim-engine",
        movement_weight: 1.1,
        continuity_weight: 1.1,
        legibility_weight: 1.2,
    },
];

const BALANCED_PACK_CHOICE: PlayablePackChoice = PlayablePackChoice {
    name: "balanced",
    label: "Balanced caravan",
    pack_shift: 0,
    cargo_shift: 0,
    identity_shift: 0,
    strain_shift: 0,
    anchor_shift: 0,
    abandon_shift: 0,
    carryover_shift: 0,
    reputation_shift: 0,
    memory_shift: 0,
    readiness_shift: 0.0,
};

const PLAYABLE_PACK_CHOICES: &[PlayablePackChoice] = &[
    BALANCED_PACK_CHOICE,
    PlayablePackChoice {
        name: "light-carts",
        label: "Light carts",
        pack_shift: -8,
        cargo_shift: -12,
        identity_shift: -4,
        strain_shift: -10,
        anchor_shift: -3,
        abandon_shift: -1,
        carryover_shift: -2,
        reputation_shift: 2,
        memory_shift: -6,
        readiness_shift: -1.0,
    },
    PlayablePackChoice {
        name: "hearth-kit",
        label: "Hearth kit",
        pack_shift: 4,
        cargo_shift: 3,
        identity_shift: 8,
        strain_shift: 5,
        anchor_shift: 5,
        abandon_shift: 0,
        carryover_shift: 4,
        reputation_shift: 4,
        memory_shift: 10,
        readiness_shift: 2.0,
    },
    PlayablePackChoice {
        name: "memory-chest",
        label: "Memory chest",
        pack_shift: -2,
        cargo_shift: -4,
        identity_shift: 4,
        strain_shift: 2,
        anchor_shift: 0,
        abandon_shift: 0,
        carryover_shift: 0,
        reputation_shift: 6,
        memory_shift: 18,
        readiness_shift: 2.0,
    },
    PlayablePackChoice {
        name: "heavy-wagons",
        label: "Heavy wagons",
        pack_shift: 12,
        cargo_shift: 16,
        identity_shift: 2,
        strain_shift: 14,
        anchor_shift: 2,
        abandon_shift: 1,
        carryover_shift: 8,
        reputation_shift: -2,
        memory_shift: 2,
        readiness_shift: -3.0,
    },
];

const OLD_ROAD_ROUTE: PlayableRouteChoice = PlayableRouteChoice {
    name: "old-road",
    label: "Old road",
    strain_shift: 0,
    abandon_shift: 0,
    anchor_shift: 0,
    carryover_shift: 0,
    reputation_shift: 0,
    memory_shift: 0,
    loss_severity_shift: 0.0,
    readiness_shift: 0.0,
};

const PLAYABLE_ROUTE_CHOICES: &[PlayableRouteChoice] = &[
    OLD_ROAD_ROUTE,
    PlayableRouteChoice {
        name: "river-road",
        label: "River road",
        strain_shift: -8,
        abandon_shift: -1,
        anchor_shift: -2,
        carryover_shift: 5,
        reputation_shift: 1,
        memory_shift: -4,
        loss_severity_shift: -6.0,
        readiness_shift: 1.0,
    },
    PlayableRouteChoice {
        name: "ridge-pass",
        label: "Ridge pass",
        strain_shift: 10,
        abandon_shift: 1,
        anchor_shift: 3,
        carryover_shift: -3,
        reputation_shift: 5,
        memory_shift: 8,
        loss_severity_shift: 8.0,
        readiness_shift: -1.0,
    },
    PlayableRouteChoice {
        name: "marsh-cut",
        label: "Marsh cut",
        strain_shift: 14,
        abandon_shift: 1,
        anchor_shift: -4,
        carryover_shift: 10,
        reputation_shift: -5,
        memory_shift: 5,
        loss_severity_shift: 14.0,
        readiness_shift: -4.0,
    },
    PlayableRouteChoice {
        name: "sheltered-valley",
        label: "Sheltered valley",
        strain_shift: -3,
        abandon_shift: 0,
        anchor_shift: 6,
        carryover_shift: 2,
        reputation_shift: 3,
        memory_shift: 7,
        loss_severity_shift: -2.0,
        readiness_shift: 2.0,
    },
];

const HEARTH_CIRCLE_ANCHOR: PlayableAnchorChoice = PlayableAnchorChoice {
    name: "hearth-circle",
    label: "Hearth circle",
    anchor_shift: 0,
    salvage_shift: 0,
    abandon_shift: 0,
    carryover_shift: 0,
    reputation_shift: 0,
    memory_shift: 0,
    loss_severity_shift: 0.0,
    readiness_shift: 0.0,
};

const PLAYABLE_ANCHOR_CHOICES: &[PlayableAnchorChoice] = &[
    HEARTH_CIRCLE_ANCHOR,
    PlayableAnchorChoice {
        name: "storehouse-yard",
        label: "Storehouse yard",
        anchor_shift: 3,
        salvage_shift: 4,
        abandon_shift: -1,
        carryover_shift: 12,
        reputation_shift: 1,
        memory_shift: -3,
        loss_severity_shift: -4.0,
        readiness_shift: 1.0,
    },
    PlayableAnchorChoice {
        name: "memory-stone",
        label: "Memory stone",
        anchor_shift: 1,
        salvage_shift: -1,
        abandon_shift: 0,
        carryover_shift: -2,
        reputation_shift: 6,
        memory_shift: 18,
        loss_severity_shift: 2.0,
        readiness_shift: 2.0,
    },
    PlayableAnchorChoice {
        name: "workshop-row",
        label: "Workshop row",
        anchor_shift: 5,
        salvage_shift: 2,
        abandon_shift: 0,
        carryover_shift: 7,
        reputation_shift: 4,
        memory_shift: 5,
        loss_severity_shift: 0.0,
        readiness_shift: 1.0,
    },
    PlayableAnchorChoice {
        name: "open-common",
        label: "Open common",
        anchor_shift: -2,
        salvage_shift: 1,
        abandon_shift: 1,
        carryover_shift: 0,
        reputation_shift: 9,
        memory_shift: 9,
        loss_severity_shift: 6.0,
        readiness_shift: -1.0,
    },
];

const BALANCED_PLAYABLE_PLAN: PlayablePlan = PlayablePlan {
    name: "balanced",
    label: "Balanced pilgrimage",
    pack: "balanced",
    route: "old-road",
    anchor: "hearth-circle",
};

const PLAYABLE_PLANS: &[PlayablePlan] = &[
    BALANCED_PLAYABLE_PLAN,
    PlayablePlan {
        name: "memory-pilgrimage",
        label: "Memory pilgrimage",
        pack: "hearth-kit",
        route: "sheltered-valley",
        anchor: "memory-stone",
    },
    PlayablePlan {
        name: "material-salvage",
        label: "Material salvage",
        pack: "heavy-wagons",
        route: "marsh-cut",
        anchor: "storehouse-yard",
    },
    PlayablePlan {
        name: "safe-caravan",
        label: "Safe caravan",
        pack: "light-carts",
        route: "river-road",
        anchor: "storehouse-yard",
    },
    PlayablePlan {
        name: "public-legacy",
        label: "Public legacy",
        pack: "memory-chest",
        route: "ridge-pass",
        anchor: "open-common",
    },
];

const PLAYABLE_CAMPAIGN_PRESETS: &[PlayableCampaignPreset] = &[
    PlayableCampaignPreset {
        name: "memory-road",
        label: "Memory road",
        goals: &["memory", "salvage", "safety"],
    },
    PlayableCampaignPreset {
        name: "safe-legacy",
        label: "Safe legacy",
        goals: &["safety", "memory", "reputation"],
    },
    PlayableCampaignPreset {
        name: "public-chronicle",
        label: "Public chronicle",
        goals: &["reputation", "memory", "readiness"],
    },
    PlayableCampaignPreset {
        name: "hard-salvage",
        label: "Hard salvage",
        goals: &["salvage", "safety", "readiness"],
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

fn find_household_policy(name: &str) -> Option<HouseholdPolicy> {
    HOUSEHOLD_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_logistics_policy(name: &str) -> Option<LogisticsPolicy> {
    LOGISTICS_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_storm_policy(name: &str) -> Option<StormPolicy> {
    STORM_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_story_policy(name: &str) -> Option<StoryPolicy> {
    STORY_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_pilgrim_policy(name: &str) -> Option<PilgrimPolicy> {
    PILGRIM_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_market_policy(name: &str) -> Option<MarketPolicy> {
    MARKET_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_granary_policy(name: &str) -> Option<GranaryPolicy> {
    GRANARY_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_lantern_policy(name: &str) -> Option<LanternPolicy> {
    LANTERN_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_orchard_policy(name: &str) -> Option<OrchardPolicy> {
    ORCHARD_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_blacksoil_policy(name: &str) -> Option<BlacksoilPolicy> {
    BLACKSOIL_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_salt_policy(name: &str) -> Option<SaltPolicy> {
    SALT_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_lowland_policy(name: &str) -> Option<LowlandPolicy> {
    LOWLAND_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_hearthline_policy(name: &str) -> Option<HearthlinePolicy> {
    HEARTHLINE_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_rootwater_policy(name: &str) -> Option<RootwaterPolicy> {
    ROOTWATER_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_pilgrim_loss_policy(name: &str) -> Option<PilgrimLossPolicy> {
    PILGRIM_LOSS_POLICIES
        .iter()
        .copied()
        .find(|policy| policy.name == name)
}

fn find_playable_pack_choice(name: &str) -> Option<PlayablePackChoice> {
    PLAYABLE_PACK_CHOICES
        .iter()
        .copied()
        .find(|choice| choice.name == name)
}

fn find_playable_route_choice(name: &str) -> Option<PlayableRouteChoice> {
    PLAYABLE_ROUTE_CHOICES
        .iter()
        .copied()
        .find(|choice| choice.name == name)
}

fn find_playable_anchor_choice(name: &str) -> Option<PlayableAnchorChoice> {
    PLAYABLE_ANCHOR_CHOICES
        .iter()
        .copied()
        .find(|choice| choice.name == name)
}

fn find_playable_plan(name: &str) -> Option<PlayablePlan> {
    PLAYABLE_PLANS
        .iter()
        .copied()
        .find(|plan| plan.name == name)
}

fn find_playable_campaign_preset(name: &str) -> Option<PlayableCampaignPreset> {
    PLAYABLE_CAMPAIGN_PRESETS
        .iter()
        .copied()
        .find(|preset| preset.name == name)
}

fn run_household_cli(seed: &str, runs: usize) {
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

fn run_logistics_cli(seed: &str, runs: usize) {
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

fn run_storm_cli(seed: &str, runs: usize) {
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

fn run_story_cli(seed: &str, runs: usize) {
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

fn run_prototype_cli(seed: &str, runs: usize) {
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

fn run_pilgrim_cli(seed: &str, runs: usize) {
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

fn run_market_cli(seed: &str, runs: usize) {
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

fn run_granary_cli(seed: &str, runs: usize) {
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

fn run_legible_loss_cli(seed: &str, runs: usize) {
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

fn run_pilgrim_loss_cli(seed: &str, runs: usize) {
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

fn run_playable_slice_cli(seed: &str) {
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

fn run_lantern_cli(seed: &str, runs: usize) {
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

fn run_orchard_cli(seed: &str, runs: usize) {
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

fn run_blacksoil_cli(seed: &str, runs: usize) {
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

fn run_salt_cli(seed: &str, runs: usize) {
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

fn run_lowland_cli(seed: &str, runs: usize) {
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

fn run_hearthline_cli(seed: &str, runs: usize) {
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

fn run_rootwater_cli(seed: &str, runs: usize) {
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

fn simulate_household(seed: &str, seasons: u32, policy: HouseholdPolicy) -> HouseholdResult {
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

fn simulate_household_batch(
    seed: &str,
    runs: usize,
    seasons: u32,
    policy: HouseholdPolicy,
) -> Vec<HouseholdResult> {
    (0..runs)
        .map(|idx| simulate_household(&format!("{seed}-{idx}"), seasons, policy))
        .collect()
}

fn summarize_household_batch(results: &[HouseholdResult]) -> HouseholdSummary {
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

fn compare_household_to_baseline(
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

fn simulate_logistics(seed: &str, days: u32, policy: LogisticsPolicy) -> LogisticsResult {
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

fn simulate_logistics_batch(
    seed: &str,
    runs: usize,
    days: u32,
    policy: LogisticsPolicy,
) -> Vec<LogisticsResult> {
    (0..runs)
        .map(|idx| simulate_logistics(&format!("{seed}-{idx}"), days, policy))
        .collect()
}

fn summarize_logistics_batch(results: &[LogisticsResult]) -> LogisticsSummary {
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

fn compare_logistics_to_baseline(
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

fn simulate_storm(seed: &str, cycles: u32, policy: StormPolicy) -> StormResult {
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

fn simulate_storm_batch(
    seed: &str,
    runs: usize,
    cycles: u32,
    policy: StormPolicy,
) -> Vec<StormResult> {
    (0..runs)
        .map(|idx| simulate_storm(&format!("{seed}-{idx}"), cycles, policy))
        .collect()
}

fn summarize_storm_batch(results: &[StormResult]) -> StormSummary {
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

fn compare_storm_to_baseline(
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

fn simulate_story(seed: &str, chapters: u32, policy: StoryPolicy) -> StoryResult {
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

fn simulate_story_batch(
    seed: &str,
    runs: usize,
    chapters: u32,
    policy: StoryPolicy,
) -> Vec<StoryResult> {
    (0..runs)
        .map(|idx| simulate_story(&format!("{seed}-{idx}"), chapters, policy))
        .collect()
}

fn summarize_story_batch(results: &[StoryResult]) -> StorySummary {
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

fn compare_story_to_baseline(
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

fn score_prototypes(seed: &str, runs: usize) -> Vec<PrototypeScore> {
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

fn stream_signal_strengths(seed: &str, runs: usize) -> [f64; 5] {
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

fn comparison_strength(report: &ComparisonReport) -> f64 {
    if report.deltas.is_empty() {
        0.0
    } else {
        percent_of(report.improved_count() as u32, report.deltas.len() as u32)
    }
}

fn simulate_pilgrim(seed: &str, migrations: u32, policy: PilgrimPolicy) -> PilgrimResult {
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

fn simulate_pilgrim_batch(
    seed: &str,
    runs: usize,
    migrations: u32,
    policy: PilgrimPolicy,
) -> Vec<PilgrimResult> {
    (0..runs)
        .map(|idx| simulate_pilgrim(&format!("{seed}-{idx}"), migrations, policy))
        .collect()
}

fn summarize_pilgrim_batch(results: &[PilgrimResult]) -> PilgrimSummary {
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

fn compare_pilgrim_to_baseline(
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

fn simulate_market(seed: &str, seasons: u32, policy: MarketPolicy) -> MarketResult {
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

fn simulate_market_batch(
    seed: &str,
    runs: usize,
    seasons: u32,
    policy: MarketPolicy,
) -> Vec<MarketResult> {
    (0..runs)
        .map(|idx| simulate_market(&format!("{seed}-{idx}"), seasons, policy))
        .collect()
}

fn summarize_market_batch(results: &[MarketResult]) -> MarketSummary {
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

fn compare_market_to_baseline(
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

fn simulate_granary(seed: &str, seasons: u32, policy: GranaryPolicy) -> GranaryResult {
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

fn simulate_granary_batch(
    seed: &str,
    runs: usize,
    seasons: u32,
    policy: GranaryPolicy,
) -> Vec<GranaryResult> {
    (0..runs)
        .map(|idx| simulate_granary(&format!("{seed}-{idx}"), seasons, policy))
        .collect()
}

fn summarize_granary_batch(results: &[GranaryResult]) -> GranarySummary {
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

fn compare_granary_to_baseline(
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

fn simulate_lantern(seed: &str, nights: u32, policy: LanternPolicy) -> LanternResult {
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

fn simulate_lantern_batch(
    seed: &str,
    runs: usize,
    nights: u32,
    policy: LanternPolicy,
) -> Vec<LanternResult> {
    (0..runs)
        .map(|idx| simulate_lantern(&format!("{seed}-{idx}"), nights, policy))
        .collect()
}

fn summarize_lantern_batch(results: &[LanternResult]) -> LanternSummary {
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

fn compare_lantern_to_baseline(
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

fn simulate_orchard(seed: &str, years: u32, policy: OrchardPolicy) -> OrchardResult {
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

fn simulate_orchard_batch(
    seed: &str,
    runs: usize,
    years: u32,
    policy: OrchardPolicy,
) -> Vec<OrchardResult> {
    (0..runs)
        .map(|idx| simulate_orchard(&format!("{seed}-{idx}"), years, policy))
        .collect()
}

fn summarize_orchard_batch(results: &[OrchardResult]) -> OrchardSummary {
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

fn compare_orchard_to_baseline(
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

fn simulate_blacksoil(seed: &str, years: u32, policy: BlacksoilPolicy) -> BlacksoilResult {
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

fn simulate_blacksoil_batch(
    seed: &str,
    runs: usize,
    years: u32,
    policy: BlacksoilPolicy,
) -> Vec<BlacksoilResult> {
    (0..runs)
        .map(|idx| simulate_blacksoil(&format!("{seed}-{idx}"), years, policy))
        .collect()
}

fn summarize_blacksoil_batch(results: &[BlacksoilResult]) -> BlacksoilSummary {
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

fn compare_blacksoil_to_baseline(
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

fn simulate_salt(seed: &str, years: u32, policy: SaltPolicy) -> SaltResult {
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

fn simulate_salt_batch(seed: &str, runs: usize, years: u32, policy: SaltPolicy) -> Vec<SaltResult> {
    (0..runs)
        .map(|idx| simulate_salt(&format!("{seed}-{idx}"), years, policy))
        .collect()
}

fn summarize_salt_batch(results: &[SaltResult]) -> SaltSummary {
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

fn compare_salt_to_baseline(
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

fn simulate_lowland(seed: &str, years: u32, policy: LowlandPolicy) -> LowlandResult {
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

fn simulate_lowland_batch(
    seed: &str,
    runs: usize,
    years: u32,
    policy: LowlandPolicy,
) -> Vec<LowlandResult> {
    (0..runs)
        .map(|idx| simulate_lowland(&format!("{seed}-{idx}"), years, policy))
        .collect()
}

fn summarize_lowland_batch(results: &[LowlandResult]) -> LowlandSummary {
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

fn compare_lowland_to_baseline(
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

fn simulate_hearthline(seed: &str, winters: u32, policy: HearthlinePolicy) -> HearthlineResult {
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

fn simulate_hearthline_batch(
    seed: &str,
    runs: usize,
    winters: u32,
    policy: HearthlinePolicy,
) -> Vec<HearthlineResult> {
    (0..runs)
        .map(|idx| simulate_hearthline(&format!("{seed}-{idx}"), winters, policy))
        .collect()
}

fn summarize_hearthline_batch(results: &[HearthlineResult]) -> HearthlineSummary {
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

fn compare_hearthline_to_baseline(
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

fn simulate_rootwater(seed: &str, seasons: u32, policy: RootwaterPolicy) -> RootwaterResult {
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

fn simulate_rootwater_batch(
    seed: &str,
    runs: usize,
    seasons: u32,
    policy: RootwaterPolicy,
) -> Vec<RootwaterResult> {
    (0..runs)
        .map(|idx| simulate_rootwater(&format!("{seed}-{idx}"), seasons, policy))
        .collect()
}

fn summarize_rootwater_batch(results: &[RootwaterResult]) -> RootwaterSummary {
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

fn compare_rootwater_to_baseline(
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

fn simulate_legible_loss(seed: &str) -> LegibleLossResult {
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

fn simulate_legible_loss_batch(seed: &str, runs: usize) -> Vec<LegibleLossResult> {
    (0..runs)
        .map(|idx| simulate_legible_loss(&format!("{seed}-{idx}")))
        .collect()
}

fn summarize_legible_loss_batch(results: &[LegibleLossResult]) -> LegibleLossSummary {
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

fn simulate_pilgrim_loss(seed: &str, policy: PilgrimLossPolicy) -> PilgrimLossResult {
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

fn simulate_pilgrim_loss_batch(
    seed: &str,
    runs: usize,
    policy: PilgrimLossPolicy,
) -> Vec<PilgrimLossResult> {
    (0..runs)
        .map(|idx| simulate_pilgrim_loss(&format!("{seed}-{idx}"), policy))
        .collect()
}

fn summarize_pilgrim_loss_batch(results: &[PilgrimLossResult]) -> PilgrimLossSummary {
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

fn compare_pilgrim_loss_to_baseline(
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

fn simulate_playable_slice(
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

fn simulate_playable_plan(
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

fn compare_playable_plans(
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

fn recommend_playable_plan(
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

fn simulate_campaign_handoff(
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

fn simulate_campaign_summary(
    seed: &str,
    policy: PilgrimLossPolicy,
    goal: &str,
) -> PlayableCampaignSummary {
    let handoff = simulate_campaign_handoff(seed, policy, goal);
    summarize_campaign_handoff(seed, handoff)
}

fn summarize_campaign_handoff(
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

fn simulate_campaign_log(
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

fn resolve_campaign_log_goals(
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

fn parse_campaign_log_goals(goals: &str) -> Vec<&'static str> {
    let mut normalized = goals
        .split(',')
        .map(str::trim)
        .filter(|goal| !goal.is_empty())
        .map(normalize_playable_goal)
        .collect::<Vec<_>>();
    if normalized.is_empty() {
        normalized.push("readiness");
    }
    normalized
}

fn summarize_campaign_log(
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

fn simulate_campaign_replay_contract(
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

fn campaign_replay_command(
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

fn compare_campaign_presets(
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

fn recommend_campaign_preset(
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

fn normalize_campaign_priority(priority: &str) -> &'static str {
    match priority {
        "score" | "average" | "readiness" => "score",
        "memory" | "remembered" => "memory",
        "salvage" | "carryover" | "material" => "salvage",
        "safety" | "safe" | "low-loss" => "safety",
        "reputation" | "public" | "trust" => "reputation",
        _ => "continuity",
    }
}

fn score_campaign_preset(log: &PlayableCampaignLog, priority: &str) -> f64 {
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

fn campaign_preset_reason(priority: &str, log: &PlayableCampaignLog) -> String {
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

fn preview_campaign_replay(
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

fn build_campaign_preview_checklist(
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

fn export_campaign_preview_checklist(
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

fn build_campaign_launcher_action(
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

fn confirm_campaign_launcher_action(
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

fn summarize_campaign_launcher_session(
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

fn resume_campaign_launcher_session(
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

fn report_campaign_launcher_session(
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

fn export_campaign_launcher_telemetry(
    seed: &str,
    policy: PilgrimLossPolicy,
    priority: &str,
) -> PlayableCampaignLauncherTelemetry {
    PlayableCampaignLauncherTelemetry {
        version: "pilgrim-loss-launcher-telemetry-v1",
        report: report_campaign_launcher_session(seed, policy, priority),
    }
}

fn build_campaign_launcher_manifest(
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
    }
}

fn build_campaign_launcher_restore_checklist(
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

fn build_campaign_launcher_restore_receipt(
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

fn build_campaign_launcher_closeout(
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

fn build_campaign_launcher_handoff_packet(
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
    }
}

fn build_campaign_launcher_ui_summary(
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

fn build_campaign_launcher_start_card(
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
    }
}

fn compare_campaign_launcher_cards(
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

fn export_campaign_launcher_cards(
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

fn receipt_campaign_launcher_card_export(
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
    }
}

fn build_campaign_launcher_adoption_packet(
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
    }
}

fn required_launcher_card_export_field(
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

fn build_campaign_launcher_ui_render_packet(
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
    }
}

fn build_campaign_launcher_ui_screen_summary(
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
    }
}

fn normalize_launcher_choice(choice: &str) -> &'static str {
    match choice {
        "resume" | "continue" | "load" => "resume",
        _ => "start",
    }
}

fn build_campaign_launcher_player_choice_packet(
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

fn receipt_campaign_launcher_command(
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
    }
}

fn normalize_playable_goal(goal: &str) -> &'static str {
    match goal {
        "memory" | "remembered" => "memory",
        "salvage" | "carryover" | "material" => "salvage",
        "safety" | "safe" | "low-loss" => "safety",
        "reputation" | "public" | "trust" => "reputation",
        _ => "readiness",
    }
}

fn score_playable_plan(result: &PlayableSliceResult, goal: &str) -> f64 {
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

fn playable_goal_reason(goal: &str, result: &PlayableSliceResult) -> String {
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

fn playable_plan_prompt(goal: &str, plan: PlayablePlan, result: &PlayableSliceResult) -> String {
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

fn playable_plan_command(seed: &str, plan: PlayablePlan) -> String {
    format!(
        "cargo run --quiet -- --stream playable --seed {seed} --pack {} --route {} --anchor {}",
        plan.pack, plan.route, plan.anchor
    )
}

fn print_playable_plan_summary(label: &str, plan: PlayablePlan, result: &PlayableSliceResult) {
    println!(
        "plan:{} name={} label=\"{}\" pack={} route={} anchor={} readiness={:.1} memory={} carryover={} reputation={} loss_severity={:.1} abandoned={} salvaged={} anchored={}",
        label,
        plan.name,
        plan.label,
        result.pack_choice,
        result.route_choice,
        result.anchor_choice,
        result.playable_readiness,
        result.memory,
        result.carryover,
        result.reputation,
        result.visible_loss_severity,
        result.abandoned_structures,
        result.salvaged_structures,
        result.anchored_structures
    );
}

fn print_playable_recommendation(seed: &str, recommendation: &PlayablePlanRecommendation) {
    println!(
        "recommendation goal={} plan={} label=\"{}\" pack={} route={} anchor={} score={:.1} readiness={:.1} memory={} carryover={} reputation={} loss_severity={:.1} abandoned={} reason={}",
        recommendation.goal,
        recommendation.plan.name,
        recommendation.plan.label,
        recommendation.result.pack_choice,
        recommendation.result.route_choice,
        recommendation.result.anchor_choice,
        recommendation.score,
        recommendation.result.playable_readiness,
        recommendation.result.memory,
        recommendation.result.carryover,
        recommendation.result.reputation,
        recommendation.result.visible_loss_severity,
        recommendation.result.abandoned_structures,
        recommendation.reason
    );
    println!("prompt:{}", recommendation.prompt);
    println!(
        "try_command:{}",
        playable_plan_command(seed, recommendation.plan)
    );
}

fn print_campaign_handoff(seed: &str, handoff: &PlayableCampaignHandoff) {
    let next_seed = format!("{seed}-next");
    println!(
        "handoff goal={} plan={} label=\"{}\" pack={} route={} anchor={}",
        handoff.goal,
        handoff.plan.name,
        handoff.plan.label,
        handoff.plan.pack,
        handoff.plan.route,
        handoff.plan.anchor
    );
    println!(
        "first_run memory={} carryover={} reputation={} readiness={:.1} loss_severity={:.1}",
        handoff.first_run.memory,
        handoff.first_run.carryover,
        handoff.first_run.reputation,
        handoff.first_run.playable_readiness,
        handoff.first_run.visible_loss_severity
    );
    println!(
        "inherited memory={} carryover={} reputation={}",
        handoff.inherited_memory, handoff.inherited_carryover, handoff.inherited_reputation
    );
    println!(
        "next_run seed={} base_memory={} base_carryover={} base_reputation={} inherited_memory={} inherited_carryover={} inherited_reputation={} continuity_score={:.1}",
        next_seed,
        handoff.next_run.memory,
        handoff.next_run.carryover,
        handoff.next_run.reputation,
        handoff.next_memory,
        handoff.next_carryover,
        handoff.next_reputation,
        handoff.continuity_score
    );
    println!(
        "next_prompt:Run {} again with inherited memory {} and carryover {}.",
        handoff.plan.label, handoff.next_memory, handoff.next_carryover
    );
    println!(
        "next_command:{}",
        playable_plan_command(&next_seed, handoff.plan)
    );
}

fn print_campaign_summary(seed: &str, summary: &PlayableCampaignSummary) {
    print_campaign_handoff(seed, &summary.handoff);
    println!(
        "summary inherited_total={} next_base_total={} next_inherited_total={} total_gain={}",
        summary.inherited_total,
        summary.next_base_total,
        summary.next_inherited_total,
        summary.total_gain
    );
    for line in &summary.arc_lines {
        println!("arc:{line}");
    }
    println!(
        "summary_prompt:Carry {} forward as the remembered opening state for {}.",
        summary.handoff.plan.label,
        format!("{seed}-next")
    );
}

fn print_campaign_log(seed: &str, log: &PlayableCampaignLog) {
    if let Some(preset) = log.preset {
        println!(
            "preset name={} label=\"{}\" goals={}",
            preset.name,
            preset.label,
            preset.goals.join(",")
        );
    }
    println!(
        "log entries={} goals={} total_gain={} average_continuity_score={:.1} final_seed={}",
        log.entries.len(),
        log.goals.join(","),
        log.total_continuity_gain,
        log.average_continuity_score,
        log.final_seed
    );
    let mut current_seed = seed.to_string();
    for (index, entry) in log.entries.iter().enumerate() {
        let next_seed = format!("{current_seed}-next");
        println!(
            "log_entry:{} seed={} goal={} plan={} inherited_total={} total_gain={} continuity_score={:.1} next_seed={}",
            index + 1,
            current_seed,
            entry.handoff.goal,
            entry.handoff.plan.name,
            entry.inherited_total,
            entry.total_gain,
            entry.handoff.continuity_score,
            next_seed
        );
        current_seed = next_seed;
    }
    println!(
        "log_best goal={} plan={} label=\"{}\"",
        log.best_goal, log.best_plan.name, log.best_plan.label
    );
    println!(
        "log_prompt:Continue from {} with {} remembered continuity gained across {} handoffs.",
        log.final_seed,
        log.total_continuity_gain,
        log.entries.len()
    );
}

fn print_campaign_replay_contract(contract: &PlayableCampaignReplayContract) {
    println!("contract_version:{}", contract.version);
    println!("input:seed={}", contract.input_seed);
    println!("input:policy={}", contract.policy_name);
    if let Some(preset) = contract.input_preset {
        println!("input:preset={}", preset.name);
    }
    println!("input:goals={}", contract.input_goals.join(","));
    println!(
        "output:entries={} final_seed={} total_gain={} average_continuity_score={:.1}",
        contract.log.entries.len(),
        contract.log.final_seed,
        contract.log.total_continuity_gain,
        contract.log.average_continuity_score
    );
    for (index, entry) in contract.log.entries.iter().enumerate() {
        println!(
            "entry:{} goal={} plan={} next_memory={} next_carryover={} next_reputation={} total_gain={} continuity_score={:.1}",
            index + 1,
            entry.handoff.goal,
            entry.handoff.plan.name,
            entry.handoff.next_memory,
            entry.handoff.next_carryover,
            entry.handoff.next_reputation,
            entry.total_gain,
            entry.handoff.continuity_score
        );
    }
    println!(
        "output:best_goal={} best_plan={}",
        contract.log.best_goal, contract.log.best_plan.name
    );
    println!("replay_command:{}", contract.replay_command);
}

fn print_campaign_preset_comparison(comparison: &PlayableCampaignPresetComparison) {
    println!(
        "best_preset name={} label=\"{}\" total_gain={} average_continuity_score={:.1}",
        comparison.best_preset.name,
        comparison.best_preset.label,
        comparison.best_total_gain,
        comparison.best_average_score
    );
    for (index, result) in comparison.results.iter().enumerate() {
        println!(
            "preset_rank:{} name={} label=\"{}\" goals={} total_gain={} average_continuity_score={:.1} best_goal={} best_plan={} final_seed={}",
            index + 1,
            result.preset.name,
            result.preset.label,
            result.preset.goals.join(","),
            result.log.total_continuity_gain,
            result.log.average_continuity_score,
            result.log.best_goal,
            result.log.best_plan.name,
            result.log.final_seed
        );
    }
}

fn print_campaign_preset_recommendation(recommendation: &PlayableCampaignPresetRecommendation) {
    println!(
        "recommendation priority={} preset={} label=\"{}\" score={:.1} goals={} total_gain={} average_continuity_score={:.1} reason={}",
        recommendation.priority,
        recommendation.preset.name,
        recommendation.preset.label,
        recommendation.score,
        recommendation.preset.goals.join(","),
        recommendation.log.total_continuity_gain,
        recommendation.log.average_continuity_score,
        recommendation.reason
    );
    println!(
        "prompt:Replay {} for {}: {}.",
        recommendation.preset.label, recommendation.priority, recommendation.reason
    );
    println!("replay_command:{}", recommendation.replay_command);
}

fn print_campaign_replay_preview(preview: &PlayableCampaignReplayPreview) {
    print_campaign_preset_recommendation(&preview.recommendation);
    println!("contract_version:{}", preview.contract.version);
    println!(
        "contract_input seed={} policy={} preset={} goals={}",
        preview.contract.input_seed,
        preview.contract.policy_name,
        preview.recommendation.preset.name,
        preview.contract.input_goals.join(",")
    );
    println!(
        "contract_output entries={} final_seed={} total_gain={} average_continuity_score={:.1}",
        preview.contract.log.entries.len(),
        preview.contract.log.final_seed,
        preview.contract.log.total_continuity_gain,
        preview.contract.log.average_continuity_score
    );
    println!(
        "first_playable goal={} plan={} label=\"{}\" command={}",
        preview.first_goal,
        preview.first_plan.name,
        preview.first_plan.label,
        preview.first_playable_command
    );
}

fn print_campaign_preview_checklist(checklist: &PlayableCampaignPreviewChecklist) {
    println!(
        "checklist priority={} preset={} label=\"{}\" first_goal={} first_plan={} final_seed={}",
        checklist.preview.recommendation.priority,
        checklist.preview.recommendation.preset.name,
        checklist.preview.recommendation.preset.label,
        checklist.preview.first_goal,
        checklist.preview.first_plan.name,
        checklist.preview.contract.log.final_seed
    );
    for (index, step) in checklist.steps.iter().enumerate() {
        println!("checklist_step:{} {}", index + 1, step);
    }
}

fn print_campaign_checklist_export(export: &PlayableCampaignChecklistExport) {
    let preview = &export.checklist.preview;
    println!("export:version={}", export.version);
    println!("export:priority={}", preview.recommendation.priority);
    println!("export:preset={}", preview.recommendation.preset.name);
    println!(
        "export:preset_label=\"{}\"",
        preview.recommendation.preset.label
    );
    println!("export:goals={}", preview.contract.input_goals.join(","));
    println!("export:first_goal={}", preview.first_goal);
    println!("export:first_plan={}", preview.first_plan.name);
    println!(
        "export:first_playable_command={}",
        preview.first_playable_command
    );
    println!(
        "export:replay_command={}",
        preview.recommendation.replay_command
    );
    println!(
        "export:inspect_targets={}",
        export.inspect_targets.join(",")
    );
    println!("export:final_seed={}", preview.contract.log.final_seed);
    println!(
        "export:total_gain={}",
        preview.contract.log.total_continuity_gain
    );
    println!(
        "export:average_continuity_score={:.1}",
        preview.contract.log.average_continuity_score
    );
}

fn print_campaign_launcher_action(action: &PlayableCampaignLauncherAction) {
    let preview = &action.export.checklist.preview;
    println!(
        "launcher_action preset={} priority={} first_goal={} first_plan={}",
        preview.recommendation.preset.name,
        preview.recommendation.priority,
        preview.first_goal,
        preview.first_plan.name
    );
    println!("run={}", action.run_command);
    println!("after=inspect {}", action.after_targets.join(","));
    println!(
        "next={} total_gain={} average_continuity_score={:.1}",
        action.next_seed,
        preview.contract.log.total_continuity_gain,
        preview.contract.log.average_continuity_score
    );
}

fn print_campaign_launcher_confirmation(confirmation: &PlayableCampaignLauncherConfirmation) {
    let preview = &confirmation.action.export.checklist.preview;
    println!(
        "launcher_confirm preset={} priority={} confirmed={}",
        preview.recommendation.preset.name, preview.recommendation.priority, confirmation.confirmed
    );
    println!("selected_run={}", confirmation.action.run_command);
    println!("selected_replay={}", confirmation.replay_command);
    println!(
        "contract version={} final_seed={} total_gain={} average_continuity_score={:.1}",
        confirmation.action.export.version,
        confirmation.action.next_seed,
        preview.contract.log.total_continuity_gain,
        preview.contract.log.average_continuity_score
    );
    println!(
        "after=inspect {}",
        confirmation.action.after_targets.join(",")
    );
}

fn print_campaign_launcher_session(session: &PlayableCampaignLauncherSession) {
    let confirmation = &session.confirmation;
    let preview = &confirmation.action.export.checklist.preview;
    println!(
        "launcher_session id={} status={} confirmed={}",
        session.session_id, session.status, confirmation.confirmed
    );
    println!(
        "started preset={} priority={} seed={} first_goal={} first_plan={}",
        preview.recommendation.preset.name,
        preview.recommendation.priority,
        session.started_seed,
        preview.first_goal,
        preview.first_plan.name
    );
    println!("started_run={}", confirmation.action.run_command);
    println!("replay_contract={}", confirmation.replay_command);
    println!(
        "current_seed={} total_gain={} average_continuity_score={:.1}",
        session.current_seed,
        preview.contract.log.total_continuity_gain,
        preview.contract.log.average_continuity_score
    );
    println!("tracking={}", confirmation.action.after_targets.join(","));
}

fn print_campaign_launcher_resume(resume: &PlayableCampaignLauncherResume) {
    let session = &resume.session;
    let confirmation = &session.confirmation;
    let preview = &confirmation.action.export.checklist.preview;
    println!(
        "launcher_resume id={} status={} from_status={}",
        session.session_id, resume.status, session.status
    );
    println!(
        "resume preset={} priority={} seed={} first_goal={} first_plan={}",
        preview.recommendation.preset.name,
        preview.recommendation.priority,
        resume.resume_seed,
        preview.first_goal,
        preview.first_plan.name
    );
    println!("resume_run={}", resume.resume_command);
    println!("source_run={}", confirmation.action.run_command);
    println!("replay_contract={}", confirmation.replay_command);
    println!(
        "continuity total_gain={} average_continuity_score={:.1}",
        preview.contract.log.total_continuity_gain, preview.contract.log.average_continuity_score
    );
    println!("inspect={}", resume.inspect_targets.join(","));
}

fn print_campaign_launcher_report(report: &PlayableCampaignLauncherReport) {
    let resume = &report.resume;
    let session = &resume.session;
    let confirmation = &session.confirmation;
    let preview = &confirmation.action.export.checklist.preview;
    println!(
        "launcher_report id={} status={} resume_status={}",
        session.session_id, report.status, resume.status
    );
    println!(
        "compare preset={} priority={} seed_advanced={} start_seed={} resume_seed={}",
        preview.recommendation.preset.name,
        preview.recommendation.priority,
        report.seed_advanced,
        report.start_seed,
        report.resume_seed
    );
    println!("start_run={}", confirmation.action.run_command);
    println!("resume_run={}", resume.resume_command);
    println!("unchanged_plan={}", report.unchanged_plan);
    println!("changed_seed={}=>{}", report.start_seed, report.resume_seed);
    println!(
        "continuity total_gain={} average_continuity_score={:.1}",
        preview.contract.log.total_continuity_gain, preview.contract.log.average_continuity_score
    );
    println!("inspect={}", resume.inspect_targets.join(","));
}

fn print_campaign_launcher_telemetry(telemetry: &PlayableCampaignLauncherTelemetry) {
    let report = &telemetry.report;
    let resume = &report.resume;
    let session = &resume.session;
    let confirmation = &session.confirmation;
    let preview = &confirmation.action.export.checklist.preview;
    let plan = preview.first_plan;
    println!("telemetry:version={}", telemetry.version);
    println!("telemetry:session_id={}", session.session_id);
    println!("telemetry:session_status={}", session.status);
    println!("telemetry:resume_status={}", resume.status);
    println!("telemetry:report_status={}", report.status);
    println!("telemetry:preset={}", preview.recommendation.preset.name);
    println!("telemetry:priority={}", preview.recommendation.priority);
    println!("telemetry:first_goal={}", preview.first_goal);
    println!("telemetry:first_plan={}", plan.name);
    println!("telemetry:pack={}", plan.pack);
    println!("telemetry:route={}", plan.route);
    println!("telemetry:anchor={}", plan.anchor);
    println!("telemetry:start_seed={}", report.start_seed);
    println!("telemetry:resume_seed={}", report.resume_seed);
    println!("telemetry:seed_advanced={}", report.seed_advanced);
    println!("telemetry:start_run={}", confirmation.action.run_command);
    println!("telemetry:resume_run={}", resume.resume_command);
    println!("telemetry:replay_contract={}", confirmation.replay_command);
    println!(
        "telemetry:total_gain={}",
        preview.contract.log.total_continuity_gain
    );
    println!(
        "telemetry:average_continuity_score={:.1}",
        preview.contract.log.average_continuity_score
    );
    println!(
        "telemetry:inspect_targets={}",
        resume.inspect_targets.join(",")
    );
}

fn print_campaign_launcher_manifest(manifest: &PlayableCampaignLauncherManifest) {
    let telemetry = &manifest.telemetry;
    let report = &telemetry.report;
    let resume = &report.resume;
    let session = &resume.session;
    let confirmation = &session.confirmation;
    let preview = &confirmation.action.export.checklist.preview;
    let plan = preview.first_plan;
    println!("manifest:version={}", manifest.version);
    println!("manifest:id={}", manifest.manifest_id);
    println!("manifest:save_status={}", manifest.save_status);
    println!("manifest:telemetry_version={}", telemetry.version);
    println!("manifest:session_id={}", session.session_id);
    println!(
        "manifest:statuses=session:{} resume:{} report:{}",
        session.status, resume.status, report.status
    );
    println!(
        "manifest:preset={} priority={} first_goal={} first_plan={}",
        preview.recommendation.preset.name,
        preview.recommendation.priority,
        preview.first_goal,
        plan.name
    );
    println!(
        "manifest:plan=pack:{} route:{} anchor:{}",
        plan.pack, plan.route, plan.anchor
    );
    println!(
        "manifest:seeds=start:{} resume:{} advanced:{}",
        report.start_seed, report.resume_seed, report.seed_advanced
    );
    println!("manifest:start_run={}", confirmation.action.run_command);
    println!("manifest:resume_run={}", resume.resume_command);
    println!("manifest:replay_contract={}", confirmation.replay_command);
    println!(
        "manifest:continuity=total_gain:{} average_score:{:.1}",
        preview.contract.log.total_continuity_gain, preview.contract.log.average_continuity_score
    );
    println!(
        "manifest:inspect_targets={}",
        resume.inspect_targets.join(",")
    );
    println!("manifest:boundary=save-ready");
}

fn print_campaign_launcher_restore_checklist(checklist: &PlayableCampaignLauncherRestoreChecklist) {
    let manifest = &checklist.manifest;
    let report = &manifest.telemetry.report;
    let resume = &report.resume;
    println!(
        "restore_checklist version={} manifest={} ready={}",
        checklist.version, manifest.manifest_id, checklist.ready
    );
    println!(
        "restore_status save={} resume={} report={}",
        manifest.save_status, resume.status, report.status
    );
    for (index, check) in checklist.checks.iter().enumerate() {
        println!("restore_check:{}={}", index + 1, check);
    }
    println!("restore_resume={}", resume.resume_command);
    println!("restore_inspect={}", resume.inspect_targets.join(","));
}

fn print_campaign_launcher_restore_receipt(receipt: &PlayableCampaignLauncherRestoreReceipt) {
    let checklist = &receipt.checklist;
    let manifest = &checklist.manifest;
    let report = &manifest.telemetry.report;
    let resume = &report.resume;
    println!(
        "restore_receipt version={} id={} resumed={}",
        receipt.version, receipt.receipt_id, receipt.resumed
    );
    println!(
        "receipt_manifest id={} ready={} save_status={}",
        manifest.manifest_id, checklist.ready, manifest.save_status
    );
    println!(
        "receipt_resume seed={} command={}",
        receipt.resumed_seed, receipt.resumed_command
    );
    println!(
        "receipt_status session={} resume={} report={}",
        resume.session.status, resume.status, report.status
    );
    println!(
        "receipt_checks count={} verified={}",
        checklist.checks.len(),
        checklist.ready
    );
    println!("receipt_inspect={}", resume.inspect_targets.join(","));
}

fn print_campaign_launcher_closeout(closeout: &PlayableCampaignLauncherCloseout) {
    let receipt = &closeout.receipt;
    let checklist = &receipt.checklist;
    let report = &checklist.manifest.telemetry.report;
    let resume = &report.resume;
    let preview = &resume.session.confirmation.action.export.checklist.preview;
    println!(
        "launcher_closeout version={} id={} status={}",
        closeout.version, closeout.closeout_id, closeout.status
    );
    println!(
        "closeout_receipt id={} resumed={} seed={}",
        receipt.receipt_id, receipt.resumed, receipt.resumed_seed
    );
    println!("completed={}", closeout.completed.join(","));
    println!("resumed_run={}", receipt.resumed_command);
    println!(
        "continuity total_gain={} average_continuity_score={:.1}",
        preview.contract.log.total_continuity_gain, preview.contract.log.average_continuity_score
    );
    println!("remaining_inspect={}", closeout.remaining_inspect.join(","));
}

fn print_campaign_launcher_handoff_packet(packet: &PlayableCampaignLauncherHandoffPacket) {
    let closeout = &packet.closeout;
    let receipt = &closeout.receipt;
    let report = &receipt.checklist.manifest.telemetry.report;
    let resume = &report.resume;
    let preview = &resume.session.confirmation.action.export.checklist.preview;
    println!(
        "launcher_handoff version={} id={} target={} ready={}",
        packet.version, packet.packet_id, packet.target, packet.handoff_ready
    );
    println!(
        "handoff_closeout id={} status={} receipt={}",
        closeout.closeout_id, closeout.status, receipt.receipt_id
    );
    println!(
        "handoff_resume seed={} command={}",
        receipt.resumed_seed, receipt.resumed_command
    );
    println!("handoff_completed={}", closeout.completed.join(","));
    println!(
        "handoff_continuity total_gain={} average_continuity_score={:.1}",
        preview.contract.log.total_continuity_gain, preview.contract.log.average_continuity_score
    );
    println!(
        "handoff_inspect_targets={}",
        closeout.remaining_inspect.join(",")
    );
}

fn print_campaign_launcher_ui_summary(summary: &PlayableCampaignLauncherUiSummary) {
    let packet = &summary.packet;
    let closeout = &packet.closeout;
    let receipt = &closeout.receipt;
    let report = &receipt.checklist.manifest.telemetry.report;
    let preview = &report
        .resume
        .session
        .confirmation
        .action
        .export
        .checklist
        .preview;
    println!(
        "launcher_ui version={} card={} ready={} target={}",
        summary.version, summary.card_id, packet.handoff_ready, packet.target
    );
    println!("ui_title={}", summary.title);
    println!("ui_subtitle={}", summary.subtitle);
    println!(
        "ui_meta preset={} priority={} plan={}",
        preview.recommendation.preset.name,
        preview.recommendation.priority,
        preview.first_plan.name
    );
    println!("ui_cta={}", summary.cta);
    println!("ui_resume={}", receipt.resumed_command);
    println!(
        "ui_progress total_gain={} average_continuity_score={:.1}",
        preview.contract.log.total_continuity_gain, preview.contract.log.average_continuity_score
    );
    println!("ui_inspect={}", closeout.remaining_inspect.join(","));
}

fn print_campaign_launcher_start_card(card: &PlayableCampaignLauncherStartCard) {
    let confirmation = &card.confirmation;
    let preview = &confirmation.action.export.checklist.preview;
    println!(
        "launcher_start_card version={} card={} confirmed={} target={}",
        card.version, card.card_id, confirmation.confirmed, card.target
    );
    println!("start_title={}", card.title);
    println!("start_subtitle={}", card.subtitle);
    println!(
        "start_meta preset={} priority={} plan={}",
        preview.recommendation.preset.name,
        preview.recommendation.priority,
        preview.first_plan.name
    );
    println!("start_cta={}", card.cta);
    println!("start_run={}", confirmation.action.run_command);
    println!("start_replay={}", confirmation.replay_command);
    println!(
        "start_progress next_seed={} total_gain={} average_continuity_score={:.1}",
        confirmation.action.next_seed,
        preview.contract.log.total_continuity_gain,
        preview.contract.log.average_continuity_score
    );
    println!(
        "start_inspect={}",
        confirmation.action.after_targets.join(",")
    );
}

fn print_campaign_launcher_card_comparison(comparison: &PlayableCampaignLauncherCardComparison) {
    let start_preview = &comparison
        .start
        .confirmation
        .action
        .export
        .checklist
        .preview;
    let resume_receipt = &comparison.resume.packet.closeout.receipt;
    println!(
        "launcher_card_compare version={} id={} target={}",
        comparison.version, comparison.comparison_id, comparison.target
    );
    println!(
        "card_pair start={} resume={}",
        comparison.start.card_id, comparison.resume.card_id
    );
    println!("start_title={}", comparison.start.title);
    println!("resume_title={}", comparison.resume.title);
    println!("start_cta={}", comparison.start.cta);
    println!("resume_cta={}", comparison.resume.cta);
    println!(
        "start_run={}",
        comparison.start.confirmation.action.run_command
    );
    println!("resume_run={}", resume_receipt.resumed_command);
    println!("seed_change={}", comparison.seed_change);
    println!(
        "continuity total_gain={} average_continuity_score={:.1}",
        start_preview.contract.log.total_continuity_gain,
        start_preview.contract.log.average_continuity_score
    );
    println!(
        "inspect_targets={}",
        comparison
            .resume
            .packet
            .closeout
            .remaining_inspect
            .join(",")
    );
}

fn print_campaign_launcher_card_export(export: &PlayableCampaignLauncherCardExport) {
    println!("export:version={}", export.version);
    println!("export:id={}", export.export_id);
    println!("export:target={}", export.target);
    println!("export:comparison_id={}", export.comparison.comparison_id);
    for (field, value) in &export.fields {
        println!("export:{field}={value}");
    }
}

fn print_campaign_launcher_card_export_receipt(
    receipt: &PlayableCampaignLauncherCardExportReceipt,
) {
    println!("receipt:version={}", receipt.version);
    println!("receipt:id={}", receipt.receipt_id);
    println!("receipt:accepted={}", receipt.accepted);
    println!("receipt:adoption_target={}", receipt.adoption_target);
    println!("receipt:export_id={}", receipt.export.export_id);
    println!("receipt:export_target={}", receipt.export.target);
    println!(
        "receipt:comparison_id={}",
        receipt.export.comparison.comparison_id
    );
    println!("receipt:field_count={}", receipt.export.fields.len());
    println!(
        "receipt:required_fields={}",
        receipt.required_fields.join(",")
    );
    println!("receipt:ready_boundary=ui-adoption");
}

fn print_campaign_launcher_adoption_packet(packet: &PlayableCampaignLauncherAdoptionPacket) {
    println!("adoption:version={}", packet.version);
    println!("adoption:id={}", packet.packet_id);
    println!("adoption:ready={}", packet.adoption_ready);
    println!("adoption:target={}", packet.receipt.adoption_target);
    println!("adoption:handoff_target={}", packet.handoff_target);
    println!("adoption:receipt_id={}", packet.receipt.receipt_id);
    println!("adoption:export_id={}", packet.receipt.export.export_id);
    println!(
        "adoption:comparison_id={}",
        packet.receipt.export.comparison.comparison_id
    );
    println!("adoption:ui_cards={}", packet.ui_cards.join(","));
    println!(
        "adoption:required_fields={}",
        packet.receipt.required_fields.join(",")
    );
    println!("adoption:next_boundary=launcher-ui-render");
}

fn print_campaign_launcher_ui_render_packet(packet: &PlayableCampaignLauncherUiRenderPacket) {
    println!("render:version={}", packet.version);
    println!("render:id={}", packet.packet_id);
    println!("render:ready={}", packet.render_ready);
    println!("render:target={}", packet.target);
    println!("render:layout={}", packet.layout);
    println!("render:adoption_id={}", packet.adoption.packet_id);
    println!("render:handoff_target={}", packet.adoption.handoff_target);
    for slot in &packet.slots {
        println!(
            "render_slot:{} card={} title={} cta={} command={}",
            slot.slot, slot.card_id, slot.title, slot.cta, slot.command
        );
    }
    println!("render:next_boundary=launcher-ui-screen");
}

fn print_campaign_launcher_ui_screen_summary(screen: &PlayableCampaignLauncherUiScreenSummary) {
    let comparison = &screen.render.adoption.receipt.export.comparison;
    let preview = &comparison
        .start
        .confirmation
        .action
        .export
        .checklist
        .preview;
    println!("screen:version={}", screen.version);
    println!("screen:id={}", screen.screen_id);
    println!("screen:status={}", screen.status);
    println!("screen:render_id={}", screen.render.packet_id);
    println!("screen:title={}", screen.title);
    println!("screen:subtitle={}", screen.subtitle);
    println!(
        "screen:slots primary={} secondary={}",
        screen.primary_slot, screen.secondary_slot
    );
    println!(
        "screen:progress total_gain={} average_continuity_score={:.1}",
        preview.contract.log.total_continuity_gain, preview.contract.log.average_continuity_score
    );
    for slot in &screen.render.slots {
        println!(
            "screen_slot:{} card={} cta={} command={}",
            slot.slot, slot.card_id, slot.cta, slot.command
        );
    }
    println!("screen:next_boundary=player-choice");
}

fn print_campaign_launcher_player_choice_packet(
    packet: &PlayableCampaignLauncherPlayerChoicePacket,
) {
    println!("choice:version={}", packet.version);
    println!("choice:id={}", packet.choice_id);
    println!("choice:status={}", packet.status);
    println!("choice:screen_id={}", packet.screen.screen_id);
    println!("choice:selected_slot={}", packet.selected_slot);
    println!("choice:selected_card={}", packet.selected_card_id);
    println!("choice:selected_seed={}", packet.selected_seed);
    println!("choice:selected_command={}", packet.selected_command);
    println!(
        "choice:available_slots={}",
        packet
            .screen
            .render
            .slots
            .iter()
            .map(|slot| slot.slot)
            .collect::<Vec<_>>()
            .join(",")
    );
    println!("choice:next_boundary=launch-command");
}

fn print_campaign_launcher_command_receipt(receipt: &PlayableCampaignLauncherCommandReceipt) {
    println!("command_receipt:version={}", receipt.version);
    println!("command_receipt:id={}", receipt.receipt_id);
    println!("command_receipt:ready={}", receipt.command_ready);
    println!("command_receipt:kind={}", receipt.command_kind);
    println!("command_receipt:choice_id={}", receipt.choice.choice_id);
    println!(
        "command_receipt:selected_slot={}",
        receipt.choice.selected_slot
    );
    println!(
        "command_receipt:selected_card={}",
        receipt.choice.selected_card_id
    );
    println!(
        "command_receipt:selected_seed={}",
        receipt.choice.selected_seed
    );
    println!(
        "command_receipt:command={}",
        receipt.choice.selected_command
    );
    println!("command_receipt:checks={}", receipt.checks.join(","));
    println!("command_receipt:next_boundary={}", receipt.next_boundary);
}

fn print_plan_delta(metric: &str, baseline: f64, candidate: f64) {
    println!(
        "delta:{metric} baseline={baseline:.1} candidate={candidate:.1} change={:.1}",
        candidate - baseline
    );
}

fn average_household_value(
    households: &[HouseholdState],
    value: impl Fn(&HouseholdState) -> i32,
) -> f64 {
    households.iter().map(value).sum::<i32>() as f64 / households.len().max(1) as f64
}

fn average_colonist_value(
    colonists: &[ColonistState],
    value: impl Fn(&ColonistState) -> i32,
) -> f64 {
    colonists.iter().map(value).sum::<i32>() as f64 / colonists.len().max(1) as f64
}

fn metric_value(metrics: &[SimulationMetric], name: &str) -> f64 {
    metrics
        .iter()
        .find(|metric| metric.name == name)
        .map(|metric| metric.value)
        .unwrap_or(0.0)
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

    #[test]
    fn common_granary_improves_household_stability() {
        let baseline = summarize_household_batch(&simulate_household_batch(
            "household-variant",
            24,
            8,
            HOUSEHOLD_BASELINE,
        ));
        let common = summarize_household_batch(&simulate_household_batch(
            "household-variant",
            24,
            8,
            find_household_policy("common-granary").unwrap(),
        ));

        assert!(common.average_trust >= baseline.average_trust);
        assert!(common.fracture_rate <= baseline.fracture_rate);
    }

    #[test]
    fn maintenance_first_improves_logistics_flow() {
        let baseline = summarize_logistics_batch(&simulate_logistics_batch(
            "logistics-variant",
            24,
            30,
            LOGISTICS_BASELINE,
        ));
        let maintenance = summarize_logistics_batch(&simulate_logistics_batch(
            "logistics-variant",
            24,
            30,
            find_logistics_policy("maintenance-first").unwrap(),
        ));

        assert!(maintenance.delivery_rate >= baseline.delivery_rate);
        assert!(maintenance.service_failure_rate <= baseline.service_failure_rate);
    }

    #[test]
    fn pilgrim_engine_improves_storm_cycle_carryover() {
        let baseline = summarize_storm_batch(&simulate_storm_batch(
            "storm-variant",
            24,
            5,
            STORM_BASELINE,
        ));
        let pilgrim = summarize_storm_batch(&simulate_storm_batch(
            "storm-variant",
            24,
            5,
            find_storm_policy("pilgrim-engine").unwrap(),
        ));

        assert!(pilgrim.completion_rate >= baseline.completion_rate);
        assert!(pilgrim.average_carryover >= baseline.average_carryover);
    }

    #[test]
    fn chronicle_keepers_improve_story_colony_continuity() {
        let baseline = summarize_story_batch(&simulate_story_batch(
            "story-variant",
            24,
            8,
            STORY_BASELINE,
        ));
        let chronicle = summarize_story_batch(&simulate_story_batch(
            "story-variant",
            24,
            8,
            find_story_policy("chronicle-keepers").unwrap(),
        ));

        assert!(chronicle.average_continuity >= baseline.average_continuity);
        assert!(chronicle.average_bond >= baseline.average_bond);
    }

    #[test]
    fn prototype_selector_ranks_all_original_designs() {
        let scores = score_prototypes("prototype-variant", 24);

        assert_eq!(scores.len(), PROTOTYPE_CANDIDATES.len());
        assert!(scores.first().unwrap().score >= scores.last().unwrap().score);
        assert!(scores.iter().any(|score| score.name == "Pilgrim Engine"));
    }

    #[test]
    fn balanced_pilgrim_improves_moving_settlement_identity() {
        let baseline = summarize_pilgrim_batch(&simulate_pilgrim_batch(
            "pilgrim-variant",
            24,
            6,
            PILGRIM_BASELINE,
        ));
        let balanced = summarize_pilgrim_batch(&simulate_pilgrim_batch(
            "pilgrim-variant",
            24,
            6,
            find_pilgrim_policy("balanced-pilgrim").unwrap(),
        ));

        assert!(balanced.average_identity >= baseline.average_identity);
        assert!(balanced.average_strain <= baseline.average_strain);
    }

    #[test]
    fn market_commons_improves_distribution_trust() {
        let baseline = summarize_market_batch(&simulate_market_batch(
            "market-variant",
            24,
            8,
            MARKET_BASELINE,
        ));
        let commons = summarize_market_batch(&simulate_market_batch(
            "market-variant",
            24,
            8,
            find_market_policy("market-commons").unwrap(),
        ));

        assert!(commons.service_rate >= baseline.service_rate);
        assert!(commons.average_trust >= baseline.average_trust);
    }

    #[test]
    fn common_covenant_improves_granary_legitimacy() {
        let baseline = summarize_granary_batch(&simulate_granary_batch(
            "granary-variant",
            24,
            8,
            GRANARY_BASELINE,
        ));
        let covenant = summarize_granary_batch(&simulate_granary_batch(
            "granary-variant",
            24,
            8,
            find_granary_policy("common-covenant").unwrap(),
        ));

        assert!(covenant.average_trust >= baseline.average_trust);
        assert!(covenant.average_free_riding <= baseline.average_free_riding);
    }

    #[test]
    fn legible_loss_summarizes_active_prototypes() {
        let summary = summarize_legible_loss_batch(&simulate_legible_loss_batch("loss-variant", 4));

        assert_eq!(summary.runs, 4);
        assert!(summary.packed > 0.0);
        assert!(summary.shared > 0.0);
        assert!(summary.legibility_score > 0.0);
    }

    #[test]
    fn pilgrim_loss_improves_playable_spine() {
        let baseline = summarize_pilgrim_loss_batch(&simulate_pilgrim_loss_batch(
            "spine-variant",
            4,
            PILGRIM_LOSS_BASELINE,
        ));
        let spine = summarize_pilgrim_loss_batch(&simulate_pilgrim_loss_batch(
            "spine-variant",
            4,
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
        ));

        assert!(spine.movement_identity >= baseline.movement_identity);
        assert!(spine.campaign_continuity >= baseline.campaign_continuity);
        assert!(spine.spine_score >= baseline.spine_score);
    }

    #[test]
    fn playable_slice_runs_full_core_loop() {
        let slice = simulate_playable_slice(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            BALANCED_PACK_CHOICE,
            OLD_ROAD_ROUTE,
            HEARTH_CIRCLE_ANCHOR,
        );

        assert_eq!(slice.pack_choice, "balanced");
        assert_eq!(slice.route_choice, "old-road");
        assert_eq!(slice.anchor_choice, "hearth-circle");
        assert_eq!(slice.decisions.len(), 5);
        assert_eq!(slice.decisions[0].phase, "prepare");
        assert_eq!(slice.decisions[1].phase, "migrate");
        assert_eq!(slice.decisions[2].phase, "settle");
        assert_eq!(slice.decisions[3].phase, "lose-visibly");
        assert_eq!(slice.decisions[4].phase, "carry-forward");
        assert_eq!(slice.loss_ledger.len(), 6);
        assert!(slice
            .loss_ledger
            .iter()
            .any(|entry| entry.category == "packed"));
        assert!(slice
            .loss_ledger
            .iter()
            .any(|entry| entry.category == "remembered"));
        assert!(slice.packed_structures > 0);
        assert!(slice.anchored_structures > 0);
        assert!(slice.salvaged_structures > 0);
        assert!(slice.abandoned_structures > 0);
        assert!(slice.carryover > 0);
        assert!(slice.memory > 0);
        assert!(slice.visible_loss_severity > 0.0);
        assert!(slice.playable_readiness >= 85.0);
    }

    #[test]
    fn pack_choices_change_playable_outcomes() {
        let policy = find_pilgrim_loss_policy("pilgrim-loss").unwrap();
        let light = simulate_playable_slice(
            "slice-smoke",
            policy,
            find_playable_pack_choice("light-carts").unwrap(),
            OLD_ROAD_ROUTE,
            HEARTH_CIRCLE_ANCHOR,
        );
        let heavy = simulate_playable_slice(
            "slice-smoke",
            policy,
            find_playable_pack_choice("heavy-wagons").unwrap(),
            OLD_ROAD_ROUTE,
            HEARTH_CIRCLE_ANCHOR,
        );
        let memory = simulate_playable_slice(
            "slice-smoke",
            policy,
            find_playable_pack_choice("memory-chest").unwrap(),
            OLD_ROAD_ROUTE,
            HEARTH_CIRCLE_ANCHOR,
        );

        assert!(light.abandoned_structures <= heavy.abandoned_structures);
        assert!(heavy.carryover > light.carryover);
        assert!(memory.memory > light.memory);
        assert_ne!(light.decisions[0].decision, heavy.decisions[0].decision);
    }

    #[test]
    fn route_choices_change_migration_outcomes() {
        let policy = find_pilgrim_loss_policy("pilgrim-loss").unwrap();
        let river = simulate_playable_slice(
            "slice-smoke",
            policy,
            BALANCED_PACK_CHOICE,
            find_playable_route_choice("river-road").unwrap(),
            HEARTH_CIRCLE_ANCHOR,
        );
        let ridge = simulate_playable_slice(
            "slice-smoke",
            policy,
            BALANCED_PACK_CHOICE,
            find_playable_route_choice("ridge-pass").unwrap(),
            HEARTH_CIRCLE_ANCHOR,
        );
        let valley = simulate_playable_slice(
            "slice-smoke",
            policy,
            BALANCED_PACK_CHOICE,
            find_playable_route_choice("sheltered-valley").unwrap(),
            HEARTH_CIRCLE_ANCHOR,
        );

        assert!(ridge.abandoned_structures >= river.abandoned_structures);
        assert!(ridge.visible_loss_severity > river.visible_loss_severity);
        assert!(valley.anchored_structures > river.anchored_structures);
        assert_ne!(river.decisions[1].decision, ridge.decisions[1].decision);
    }

    #[test]
    fn anchor_choices_change_settlement_outcomes() {
        let policy = find_pilgrim_loss_policy("pilgrim-loss").unwrap();
        let storehouse = simulate_playable_slice(
            "slice-smoke",
            policy,
            BALANCED_PACK_CHOICE,
            OLD_ROAD_ROUTE,
            find_playable_anchor_choice("storehouse-yard").unwrap(),
        );
        let memory = simulate_playable_slice(
            "slice-smoke",
            policy,
            BALANCED_PACK_CHOICE,
            OLD_ROAD_ROUTE,
            find_playable_anchor_choice("memory-stone").unwrap(),
        );
        let workshop = simulate_playable_slice(
            "slice-smoke",
            policy,
            BALANCED_PACK_CHOICE,
            OLD_ROAD_ROUTE,
            find_playable_anchor_choice("workshop-row").unwrap(),
        );

        assert!(storehouse.carryover > memory.carryover);
        assert!(memory.memory > storehouse.memory);
        assert!(workshop.anchored_structures > memory.anchored_structures);
        assert_ne!(
            storehouse.decisions[2].decision,
            memory.decisions[2].decision
        );
    }

    #[test]
    fn loss_ledger_explains_carry_forward_memory() {
        let slice = simulate_playable_slice(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            find_playable_pack_choice("hearth-kit").unwrap(),
            find_playable_route_choice("sheltered-valley").unwrap(),
            find_playable_anchor_choice("memory-stone").unwrap(),
        );
        let remembered = slice
            .loss_ledger
            .iter()
            .find(|entry| entry.category == "remembered")
            .unwrap();
        let abandoned = slice
            .loss_ledger
            .iter()
            .find(|entry| entry.category == "abandoned")
            .unwrap();

        assert_eq!(remembered.value, slice.memory as f64);
        assert_eq!(abandoned.value, slice.abandoned_structures as f64);
        assert!(remembered.explanation.contains("reputation"));
        assert!(slice.decisions[3].decision.contains("salvaged"));
    }

    #[test]
    fn playable_plan_comparison_scores_complete_choices() {
        let comparison = compare_playable_plans(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            BALANCED_PLAYABLE_PLAN,
            find_playable_plan("memory-pilgrimage").unwrap(),
        );

        assert_eq!(comparison.baseline.pack_choice, "balanced");
        assert_eq!(comparison.candidate.pack_choice, "hearth-kit");
        assert!(comparison.candidate.memory > comparison.baseline.memory);
        assert!(comparison.candidate.playable_readiness > comparison.baseline.playable_readiness);
        assert_eq!(comparison.report.deltas.len(), 5);
    }

    #[test]
    fn playable_plan_recommendations_match_goals() {
        let policy = find_pilgrim_loss_policy("pilgrim-loss").unwrap();
        let memory = recommend_playable_plan("slice-smoke", policy, "memory");
        let safety = recommend_playable_plan("slice-smoke", policy, "safety");
        let salvage = recommend_playable_plan("slice-smoke", policy, "salvage");

        assert_eq!(memory.plan.name, "memory-pilgrimage");
        assert_eq!(safety.plan.name, "safe-caravan");
        assert_eq!(salvage.plan.name, "material-salvage");
        assert!(memory.reason.contains("memory"));
        assert!(memory.prompt.contains("--pack hearth-kit"));
        assert!(playable_plan_command("slice-smoke", memory.plan).contains("--anchor memory-stone"));
    }

    #[test]
    fn campaign_handoff_feeds_next_settlement() {
        let handoff = simulate_campaign_handoff(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "memory",
        );

        assert_eq!(handoff.plan.name, "memory-pilgrimage");
        assert!(handoff.inherited_memory > 0);
        assert!(handoff.inherited_carryover > 0);
        assert!(handoff.next_memory > handoff.next_run.memory);
        assert!(handoff.next_carryover > handoff.next_run.carryover);
        assert!(handoff.continuity_score > handoff.next_run.playable_readiness);
    }

    #[test]
    fn campaign_summary_reads_as_two_settlement_arc() {
        let summary = simulate_campaign_summary(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "memory",
        );

        assert_eq!(summary.handoff.plan.name, "memory-pilgrimage");
        assert!(summary.inherited_total > 0);
        assert!(summary.next_inherited_total > summary.next_base_total);
        assert!(summary.total_gain > 0);
        assert!(summary.total_gain <= summary.inherited_total);
        assert!(summary
            .arc_lines
            .iter()
            .any(|line| line.contains("first_settlement")));
        assert!(summary
            .arc_lines
            .iter()
            .any(|line| line.contains("second_settlement=slice-smoke-next")));
        assert!(summary
            .arc_lines
            .iter()
            .any(|line| line.contains("campaign_meaning")));
    }

    #[test]
    fn campaign_log_collects_multiple_handoffs() {
        let log = simulate_campaign_log(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            Some("memory,safety,reputation"),
            None,
        );

        assert_eq!(log.goals, vec!["memory", "safety", "reputation"]);
        assert_eq!(log.entries.len(), 3);
        assert_eq!(log.final_seed, "slice-smoke-next-next-next");
        assert!(log.total_continuity_gain > 0);
        assert!(log.average_continuity_score > 0.0);
        assert!(log
            .entries
            .iter()
            .all(|entry| entry.next_inherited_total > entry.next_base_total));
        assert!(log
            .entries
            .iter()
            .any(|entry| entry.handoff.goal == log.best_goal));
    }

    #[test]
    fn campaign_replay_contract_has_stable_inputs_and_outputs() {
        let contract = simulate_campaign_replay_contract(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            Some("memory,safety,reputation"),
            None,
        );

        assert_eq!(contract.version, "pilgrim-loss-replay-v1");
        assert_eq!(contract.input_seed, "slice-smoke");
        assert_eq!(contract.input_goals, vec!["memory", "safety", "reputation"]);
        assert_eq!(contract.policy_name, "pilgrim-loss");
        assert_eq!(contract.log.entries.len(), 3);
        assert_eq!(contract.log.final_seed, "slice-smoke-next-next-next");
        assert!(contract.log.total_continuity_gain > 0);
        assert!(contract.replay_command.contains("--campaign-replay"));
        assert!(contract
            .replay_command
            .contains("--goals memory,safety,reputation"));
    }

    #[test]
    fn campaign_presets_drive_log_and_replay_goals() {
        let policy = find_pilgrim_loss_policy("pilgrim-loss").unwrap();
        let log = simulate_campaign_log("slice-smoke", policy, None, Some("safe-legacy"));
        let contract =
            simulate_campaign_replay_contract("slice-smoke", policy, None, Some("safe-legacy"));

        assert_eq!(log.preset.unwrap().name, "safe-legacy");
        assert_eq!(log.goals, vec!["safety", "memory", "reputation"]);
        assert_eq!(contract.input_preset.unwrap().name, "safe-legacy");
        assert_eq!(contract.input_goals, log.goals);
        assert!(contract
            .replay_command
            .contains("--campaign-preset safe-legacy"));
    }

    #[test]
    fn campaign_preset_comparison_ranks_named_arcs() {
        let comparison = compare_campaign_presets(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
        );

        assert_eq!(comparison.results.len(), PLAYABLE_CAMPAIGN_PRESETS.len());
        assert!(comparison.best_total_gain > 0);
        assert!(comparison.best_average_score > 0.0);
        assert_eq!(
            comparison.best_total_gain,
            comparison.results[0].log.total_continuity_gain
        );
        assert!(comparison
            .results
            .windows(2)
            .all(|pair| pair[0].log.total_continuity_gain >= pair[1].log.total_continuity_gain));
    }

    #[test]
    fn campaign_preset_recommendation_matches_priority() {
        let policy = find_pilgrim_loss_policy("pilgrim-loss").unwrap();
        let continuity = recommend_campaign_preset("slice-smoke", policy, "continuity");
        let safety = recommend_campaign_preset("slice-smoke", policy, "safety");

        assert_eq!(continuity.priority, "continuity");
        assert_eq!(continuity.preset.name, "public-chronicle");
        assert!(continuity.score > 0.0);
        assert!(continuity.reason.contains("continuity"));
        assert!(continuity
            .replay_command
            .contains("--campaign-preset public-chronicle"));
        assert_eq!(safety.priority, "safety");
        assert!(safety.reason.contains("visible-loss"));
    }

    #[test]
    fn campaign_replay_preview_links_recommendation_contract_and_first_command() {
        let preview = preview_campaign_replay(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(preview.recommendation.preset.name, "public-chronicle");
        assert_eq!(
            preview.contract.input_preset.unwrap().name,
            "public-chronicle"
        );
        assert_eq!(preview.first_goal, "reputation");
        assert_eq!(preview.first_plan.name, "public-legacy");
        assert!(preview
            .first_playable_command
            .contains("--pack memory-chest"));
        assert!(preview
            .recommendation
            .replay_command
            .contains("--campaign-preset public-chronicle"));
    }

    #[test]
    fn campaign_preview_checklist_links_steps_to_preview() {
        let checklist = build_campaign_preview_checklist(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(
            checklist.preview.recommendation.preset.name,
            "public-chronicle"
        );
        assert_eq!(checklist.steps.len(), 6);
        assert!(checklist.steps[0].contains("choose_priority=continuity"));
        assert!(checklist.steps[1].contains("use_preset=public-chronicle"));
        assert!(checklist.steps[2].contains("--stream playable"));
        assert!(checklist.steps[3].contains("--campaign-replay"));
        assert!(checklist.steps[4].contains("loss_ledger"));
        assert!(checklist.steps[5].contains("slice-smoke-next-next-next"));
    }

    #[test]
    fn campaign_checklist_export_has_stable_fields() {
        let export = export_campaign_preview_checklist(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(export.version, "pilgrim-loss-checklist-export-v1");
        assert_eq!(
            export.checklist.preview.recommendation.preset.name,
            "public-chronicle"
        );
        assert_eq!(export.checklist.preview.first_goal, "reputation");
        assert!(export
            .checklist
            .preview
            .first_playable_command
            .contains("--route ridge-pass"));
        assert!(export
            .checklist
            .preview
            .recommendation
            .replay_command
            .contains("--campaign-preset public-chronicle"));
        assert_eq!(
            export.inspect_targets,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
    }

    #[test]
    fn campaign_launcher_action_uses_export_first_command() {
        let action = build_campaign_launcher_action(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(
            action.export.checklist.preview.recommendation.preset.name,
            "public-chronicle"
        );
        assert_eq!(
            action.export.checklist.preview.first_plan.name,
            "public-legacy"
        );
        assert_eq!(
            action.run_command,
            action.export.checklist.preview.first_playable_command
        );
        assert!(action.run_command.contains("--anchor open-common"));
        assert_eq!(action.after_targets, action.export.inspect_targets);
        assert_eq!(action.next_seed, "slice-smoke-next-next-next");
    }

    #[test]
    fn campaign_launcher_confirmation_echoes_action_and_replay() {
        let confirmation = confirm_campaign_launcher_action(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert!(confirmation.confirmed);
        assert!(confirmation
            .action
            .run_command
            .contains("--stream playable"));
        assert!(confirmation
            .replay_command
            .contains("--campaign-replay --campaign-preset public-chronicle"));
        assert_eq!(
            confirmation
                .action
                .export
                .checklist
                .preview
                .recommendation
                .preset
                .name,
            "public-chronicle"
        );
        assert_eq!(confirmation.action.next_seed, "slice-smoke-next-next-next");
    }

    #[test]
    fn campaign_launcher_session_records_confirmed_start() {
        let session = summarize_campaign_launcher_session(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(
            session.session_id,
            "pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(session.status, "started");
        assert!(session.confirmation.confirmed);
        assert_eq!(session.started_seed, "slice-smoke");
        assert_eq!(session.current_seed, "slice-smoke-next-next-next");
        assert_eq!(
            session.confirmation.action.run_command,
            session
                .confirmation
                .action
                .export
                .checklist
                .preview
                .first_playable_command
        );
        assert!(session
            .confirmation
            .replay_command
            .contains("--campaign-preset public-chronicle"));
    }

    #[test]
    fn campaign_launcher_resume_uses_current_seed_and_tracking() {
        let resume = resume_campaign_launcher_session(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(resume.status, "ready");
        assert_eq!(
            resume.session.session_id,
            "pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(resume.resume_seed, "slice-smoke-next-next-next");
        assert!(resume
            .resume_command
            .contains("--seed slice-smoke-next-next-next"));
        assert!(resume.resume_command.contains("--pack memory-chest"));
        assert_eq!(
            resume.inspect_targets,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
        assert!(resume
            .session
            .confirmation
            .replay_command
            .contains("--campaign-preset public-chronicle"));
    }

    #[test]
    fn campaign_launcher_report_compares_start_and_resume() {
        let report = report_campaign_launcher_session(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(report.status, "compared");
        assert!(report.seed_advanced);
        assert_eq!(report.start_seed, "slice-smoke");
        assert_eq!(report.resume_seed, "slice-smoke-next-next-next");
        assert!(report
            .resume
            .session
            .confirmation
            .action
            .run_command
            .contains("--seed slice-smoke "));
        assert!(report
            .resume
            .resume_command
            .contains("--seed slice-smoke-next-next-next"));
        assert_eq!(
            report.unchanged_plan,
            "pack=memory-chest route=ridge-pass anchor=open-common"
        );
        assert_eq!(
            report.resume.inspect_targets,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
    }

    #[test]
    fn campaign_launcher_telemetry_exports_stable_fields() {
        let telemetry = export_campaign_launcher_telemetry(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );
        let report = &telemetry.report;
        let preview = &report
            .resume
            .session
            .confirmation
            .action
            .export
            .checklist
            .preview;

        assert_eq!(telemetry.version, "pilgrim-loss-launcher-telemetry-v1");
        assert_eq!(
            report.resume.session.session_id,
            "pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(report.resume.session.status, "started");
        assert_eq!(report.resume.status, "ready");
        assert_eq!(report.status, "compared");
        assert_eq!(preview.recommendation.preset.name, "public-chronicle");
        assert_eq!(preview.recommendation.priority, "continuity");
        assert_eq!(preview.first_plan.pack, "memory-chest");
        assert_eq!(preview.first_plan.route, "ridge-pass");
        assert_eq!(preview.first_plan.anchor, "open-common");
        assert_eq!(report.start_seed, "slice-smoke");
        assert_eq!(report.resume_seed, "slice-smoke-next-next-next");
        assert!(report.seed_advanced);
        assert_eq!(preview.contract.log.total_continuity_gain, 228);
        assert_eq!(
            report.resume.inspect_targets,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
    }

    #[test]
    fn campaign_launcher_manifest_groups_telemetry_boundary() {
        let manifest = build_campaign_launcher_manifest(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );
        let telemetry = &manifest.telemetry;
        let report = &telemetry.report;

        assert_eq!(manifest.version, "pilgrim-loss-launcher-manifest-v1");
        assert_eq!(
            manifest.manifest_id,
            "save-pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(manifest.save_status, "ready");
        assert_eq!(telemetry.version, "pilgrim-loss-launcher-telemetry-v1");
        assert_eq!(
            report.resume.session.session_id,
            "pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(report.resume.session.status, "started");
        assert_eq!(report.resume.status, "ready");
        assert_eq!(report.status, "compared");
        assert_eq!(report.start_seed, "slice-smoke");
        assert_eq!(report.resume_seed, "slice-smoke-next-next-next");
        assert!(report.seed_advanced);
        assert!(report
            .resume
            .resume_command
            .contains("--seed slice-smoke-next-next-next"));
        assert!(report
            .resume
            .session
            .confirmation
            .replay_command
            .contains("--campaign-preset public-chronicle"));
    }

    #[test]
    fn campaign_launcher_restore_checklist_verifies_manifest() {
        let checklist = build_campaign_launcher_restore_checklist(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(checklist.version, "pilgrim-loss-launcher-restore-v1");
        assert!(checklist.ready);
        assert_eq!(checklist.manifest.save_status, "ready");
        assert_eq!(
            checklist.manifest.manifest_id,
            "save-pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(checklist.checks.len(), 8);
        assert!(checklist.checks[0].contains("manifest_version="));
        assert!(checklist.checks[1].contains("manifest_id=save-pilgrim-loss"));
        assert!(checklist.checks[2].contains("save_status=ready"));
        assert!(checklist
            .checks
            .iter()
            .any(|check| check.contains("resume_seed=slice-smoke-next-next-next")));
        assert!(checklist
            .checks
            .iter()
            .any(|check| check.contains("--seed slice-smoke-next-next-next")));
        assert!(checklist
            .checks
            .iter()
            .any(|check| check.contains("inspect_targets=memory,carryover")));
    }

    #[test]
    fn campaign_launcher_restore_receipt_marks_resume() {
        let receipt = build_campaign_launcher_restore_receipt(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(receipt.version, "pilgrim-loss-launcher-receipt-v1");
        assert_eq!(
            receipt.receipt_id,
            "resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert!(receipt.resumed);
        assert_eq!(receipt.resumed_seed, "slice-smoke-next-next-next");
        assert!(receipt
            .resumed_command
            .contains("--seed slice-smoke-next-next-next"));
        assert!(receipt.checklist.ready);
        assert_eq!(receipt.checklist.checks.len(), 8);
        assert_eq!(receipt.checklist.manifest.save_status, "ready");
        assert_eq!(
            receipt.checklist.manifest.manifest_id,
            "save-pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
    }

    #[test]
    fn campaign_launcher_closeout_records_completed_and_inspectable() {
        let closeout = build_campaign_launcher_closeout(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(closeout.version, "pilgrim-loss-launcher-closeout-v1");
        assert_eq!(
            closeout.closeout_id,
            "closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(closeout.status, "closed");
        assert_eq!(
            closeout.completed,
            vec!["manifest_verified", "restore_resumed", "receipt_recorded"]
        );
        assert!(closeout.receipt.resumed);
        assert_eq!(closeout.receipt.resumed_seed, "slice-smoke-next-next-next");
        assert!(closeout
            .receipt
            .resumed_command
            .contains("--seed slice-smoke-next-next-next"));
        assert_eq!(
            closeout.remaining_inspect,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
    }

    #[test]
    fn campaign_launcher_handoff_packet_bundles_closeout_for_ui() {
        let packet = build_campaign_launcher_handoff_packet(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(packet.version, "pilgrim-loss-launcher-handoff-v1");
        assert_eq!(
            packet.packet_id,
            "handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(packet.target, "future-ui");
        assert!(packet.handoff_ready);
        assert_eq!(packet.closeout.status, "closed");
        assert_eq!(
            packet.closeout.completed,
            vec!["manifest_verified", "restore_resumed", "receipt_recorded"]
        );
        assert!(packet
            .closeout
            .receipt
            .resumed_command
            .contains("--seed slice-smoke-next-next-next"));
        assert_eq!(
            packet.closeout.remaining_inspect,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
    }

    #[test]
    fn campaign_launcher_ui_summary_builds_ready_card() {
        let summary = build_campaign_launcher_ui_summary(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(summary.version, "pilgrim-loss-launcher-ui-v1");
        assert_eq!(
            summary.card_id,
            "card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke"
        );
        assert!(summary.packet.handoff_ready);
        assert_eq!(summary.packet.target, "future-ui");
        assert_eq!(summary.cta, "Resume pilgrimage");
        assert!(summary.title.contains("Public chronicle"));
        assert!(summary.title.contains("Public legacy"));
        assert!(summary.subtitle.contains("slice-smoke-next-next-next"));
        assert!(summary
            .packet
            .closeout
            .receipt
            .resumed_command
            .contains("--seed slice-smoke-next-next-next"));
        assert_eq!(
            summary.packet.closeout.remaining_inspect,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
    }

    #[test]
    fn campaign_launcher_start_card_presents_confirmed_run() {
        let card = build_campaign_launcher_start_card(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(card.version, "pilgrim-loss-launcher-start-card-v1");
        assert_eq!(
            card.card_id,
            "start-card-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(card.target, "future-ui");
        assert_eq!(card.cta, "Start pilgrimage");
        assert!(card.confirmation.confirmed);
        assert!(card.title.contains("Public chronicle"));
        assert!(card.title.contains("Public legacy"));
        assert!(card.subtitle.contains("slice-smoke-next-next-next"));
        assert!(card
            .confirmation
            .action
            .run_command
            .contains("--seed slice-smoke "));
        assert!(card
            .confirmation
            .replay_command
            .contains("--campaign-preset public-chronicle"));
        assert_eq!(
            card.confirmation.action.after_targets,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
    }

    #[test]
    fn campaign_launcher_card_comparison_shows_start_and_resume() {
        let comparison = compare_campaign_launcher_cards(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(
            comparison.version,
            "pilgrim-loss-launcher-card-comparison-v1"
        );
        assert!(comparison
            .comparison_id
            .contains("start-card-public-chronicle-continuity-slice-smoke"));
        assert!(comparison
            .comparison_id
            .contains("card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle"));
        assert_eq!(comparison.target, "future-ui");
        assert_eq!(
            comparison.seed_change,
            "slice-smoke=>slice-smoke-next-next-next"
        );
        assert_eq!(comparison.start.cta, "Start pilgrimage");
        assert_eq!(comparison.resume.cta, "Resume pilgrimage");
        assert!(comparison
            .start
            .confirmation
            .action
            .run_command
            .contains("--seed slice-smoke "));
        assert!(comparison
            .resume
            .packet
            .closeout
            .receipt
            .resumed_command
            .contains("--seed slice-smoke-next-next-next"));
        assert_eq!(
            comparison.resume.packet.closeout.remaining_inspect,
            vec![
                "memory",
                "carryover",
                "reputation",
                "loss_ledger",
                "continuity_score"
            ]
        );
    }

    #[test]
    fn campaign_launcher_card_export_has_stable_fields() {
        let export = export_campaign_launcher_cards(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(export.version, "pilgrim-loss-launcher-card-export-v1");
        assert!(export
            .export_id
            .contains("compare-start-card-public-chronicle-continuity-slice-smoke"));
        assert_eq!(export.target, "future-ui-save");
        assert_eq!(export.fields.len(), 12);
        assert_eq!(export.fields[0].0, "start_card_id");
        assert_eq!(
            export.fields[0].1,
            "start-card-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(export.fields[1].0, "resume_card_id");
        assert!(export.fields[1]
            .1
            .contains("card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle"));
        assert_eq!(
            export.fields[4],
            ("start_cta".to_string(), "Start pilgrimage".to_string())
        );
        assert_eq!(
            export.fields[5],
            ("resume_cta".to_string(), "Resume pilgrimage".to_string())
        );
        assert_eq!(
            export.fields[8],
            (
                "seed_change".to_string(),
                "slice-smoke=>slice-smoke-next-next-next".to_string()
            )
        );
        assert_eq!(
            export.fields[9],
            ("total_gain".to_string(), "228".to_string())
        );
        assert_eq!(
            export.fields[10],
            ("average_continuity_score".to_string(), "153.6".to_string())
        );
        assert_eq!(
            export.fields[11],
            (
                "inspect_targets".to_string(),
                "memory,carryover,reputation,loss_ledger,continuity_score".to_string()
            )
        );
    }

    #[test]
    fn campaign_launcher_card_export_receipt_confirms_ui_adoption_fields() {
        let receipt = receipt_campaign_launcher_card_export(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(
            receipt.version,
            "pilgrim-loss-launcher-card-export-receipt-v1"
        );
        assert!(receipt
            .receipt_id
            .contains("export-compare-start-card-public-chronicle-continuity-slice-smoke"));
        assert!(receipt.accepted);
        assert_eq!(receipt.adoption_target, "launcher-ui");
        assert_eq!(
            receipt.export.version,
            "pilgrim-loss-launcher-card-export-v1"
        );
        assert_eq!(receipt.export.fields.len(), receipt.required_fields.len());
        assert_eq!(
            receipt.required_fields,
            vec![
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
                "inspect_targets"
            ]
        );
        assert_eq!(
            receipt.export.fields[11],
            (
                "inspect_targets".to_string(),
                "memory,carryover,reputation,loss_ledger,continuity_score".to_string()
            )
        );
    }

    #[test]
    fn campaign_launcher_adoption_packet_bundles_receipt_and_handoff_target() {
        let packet = build_campaign_launcher_adoption_packet(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(packet.version, "pilgrim-loss-launcher-adoption-packet-v1");
        assert!(packet
            .packet_id
            .contains("receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke"));
        assert!(packet.adoption_ready);
        assert_eq!(packet.receipt.adoption_target, "launcher-ui");
        assert_eq!(packet.handoff_target, "future-ui");
        assert_eq!(
            packet.ui_cards,
            vec![
                "start-card-public-chronicle-continuity-slice-smoke".to_string(),
                "card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle-continuity-slice-smoke".to_string()
            ]
        );
        assert_eq!(packet.receipt.export.fields.len(), 12);
        assert_eq!(packet.receipt.required_fields.len(), 12);
    }

    #[test]
    fn campaign_launcher_ui_render_packet_creates_start_and_resume_slots() {
        let packet = build_campaign_launcher_ui_render_packet(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(packet.version, "pilgrim-loss-launcher-ui-render-packet-v1");
        assert!(packet.packet_id.contains(
            "adopt-receipt-export-compare-start-card-public-chronicle-continuity-slice-smoke"
        ));
        assert!(packet.render_ready);
        assert_eq!(packet.target, "launcher-ui-render");
        assert_eq!(packet.layout, "start-resume");
        assert_eq!(packet.adoption.handoff_target, "future-ui");
        assert_eq!(packet.slots.len(), 2);
        assert_eq!(packet.slots[0].slot, "start");
        assert_eq!(
            packet.slots[0].card_id,
            "start-card-public-chronicle-continuity-slice-smoke"
        );
        assert_eq!(packet.slots[0].cta, "Start pilgrimage");
        assert!(packet.slots[0].command.contains("--seed slice-smoke "));
        assert_eq!(packet.slots[1].slot, "resume");
        assert!(packet.slots[1]
            .card_id
            .contains("card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle"));
        assert_eq!(packet.slots[1].cta, "Resume pilgrimage");
        assert!(packet.slots[1]
            .command
            .contains("--seed slice-smoke-next-next-next"));
    }

    #[test]
    fn campaign_launcher_ui_screen_summary_frames_render_packet() {
        let screen = build_campaign_launcher_ui_screen_summary(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
        );

        assert_eq!(screen.version, "pilgrim-loss-launcher-ui-screen-v1");
        assert!(screen
            .screen_id
            .contains("render-adopt-receipt-export-compare-start-card-public-chronicle"));
        assert_eq!(screen.status, "render-ready");
        assert_eq!(screen.primary_slot, "start");
        assert_eq!(screen.secondary_slot, "resume");
        assert!(screen.title.contains("Public chronicle"));
        assert!(screen.subtitle.contains("Public legacy"));
        assert!(screen.subtitle.contains("228 continuity gain"));
        assert_eq!(screen.render.slots.len(), 2);
        assert_eq!(screen.render.slots[0].cta, "Start pilgrimage");
        assert_eq!(screen.render.slots[1].cta, "Resume pilgrimage");
    }

    #[test]
    fn campaign_launcher_player_choice_records_start_or_resume() {
        let start = build_campaign_launcher_player_choice_packet(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
            "start",
        );
        let resume = build_campaign_launcher_player_choice_packet(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
            "resume",
        );

        assert_eq!(start.version, "pilgrim-loss-launcher-player-choice-v1");
        assert!(start
            .choice_id
            .contains("screen-render-adopt-receipt-export-compare-start-card-public-chronicle"));
        assert_eq!(start.status, "choice-recorded");
        assert_eq!(start.selected_slot, "start");
        assert_eq!(start.selected_seed, "slice-smoke");
        assert_eq!(
            start.selected_card_id,
            "start-card-public-chronicle-continuity-slice-smoke"
        );
        assert!(start.selected_command.contains("--seed slice-smoke "));
        assert_eq!(resume.selected_slot, "resume");
        assert_eq!(resume.selected_seed, "slice-smoke-next-next-next");
        assert!(resume
            .selected_card_id
            .contains("card-handoff-closeout-resume-save-pilgrim-loss-public-chronicle"));
        assert!(resume
            .selected_command
            .contains("--seed slice-smoke-next-next-next"));
    }

    #[test]
    fn campaign_launcher_command_receipt_confirms_selected_command() {
        let start = receipt_campaign_launcher_command(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
            "start",
        );
        let resume = receipt_campaign_launcher_command(
            "slice-smoke",
            find_pilgrim_loss_policy("pilgrim-loss").unwrap(),
            "continuity",
            "resume",
        );

        assert_eq!(start.version, "pilgrim-loss-launcher-command-receipt-v1");
        assert!(start.receipt_id.contains(
            "choice-screen-render-adopt-receipt-export-compare-start-card-public-chronicle"
        ));
        assert!(start.command_ready);
        assert_eq!(start.command_kind, "start-command");
        assert_eq!(start.choice.selected_slot, "start");
        assert_eq!(start.choice.selected_seed, "slice-smoke");
        assert_eq!(
            start.checks,
            vec!["slot-selected", "seed-bound", "command-present"]
        );
        assert_eq!(start.next_boundary, "execute-launch-command");
        assert!(resume.command_ready);
        assert_eq!(resume.command_kind, "resume-command");
        assert_eq!(resume.choice.selected_slot, "resume");
        assert_eq!(resume.choice.selected_seed, "slice-smoke-next-next-next");
        assert!(resume
            .choice
            .selected_command
            .contains("--seed slice-smoke-next-next-next"));
    }

    #[test]
    fn night_watch_improves_lantern_visibility() {
        let baseline = summarize_lantern_batch(&simulate_lantern_batch(
            "lantern-variant",
            24,
            12,
            LANTERN_BASELINE,
        ));
        let watch = summarize_lantern_batch(&simulate_lantern_batch(
            "lantern-variant",
            24,
            12,
            find_lantern_policy("night-watch").unwrap(),
        ));

        assert!(watch.visibility_rate >= baseline.visibility_rate);
        assert!(watch.missed_service_rate <= baseline.missed_service_rate);
    }

    #[test]
    fn living_law_improves_civic_memory() {
        let baseline = summarize_orchard_batch(&simulate_orchard_batch(
            "orchard-variant",
            24,
            10,
            ORCHARD_BASELINE,
        ));
        let living = summarize_orchard_batch(&simulate_orchard_batch(
            "orchard-variant",
            24,
            10,
            find_orchard_policy("living-law").unwrap(),
        ));

        assert!(living.average_memory >= baseline.average_memory);
        assert!(living.average_legitimacy >= baseline.average_legitimacy);
    }

    #[test]
    fn blacksoil_compact_reduces_industrial_debt() {
        let baseline = summarize_blacksoil_batch(&simulate_blacksoil_batch(
            "blacksoil-variant",
            24,
            12,
            BLACKSOIL_BASELINE,
        ));
        let compact = summarize_blacksoil_batch(&simulate_blacksoil_batch(
            "blacksoil-variant",
            24,
            12,
            find_blacksoil_policy("blacksoil-compact").unwrap(),
        ));

        assert!(compact.average_soil_toxicity <= baseline.average_soil_toxicity);
        assert!(compact.average_food_debt <= baseline.average_food_debt);
        assert!(compact.average_compact_trust >= baseline.average_compact_trust);
    }

    #[test]
    fn salt_year_reduces_field_ruin() {
        let baseline =
            summarize_salt_batch(&simulate_salt_batch("salt-variant", 24, 9, SALT_BASELINE));
        let salt_year = summarize_salt_batch(&simulate_salt_batch(
            "salt-variant",
            24,
            9,
            find_salt_policy("salt-year").unwrap(),
        ));

        assert!(salt_year.average_salt_exposure <= baseline.average_salt_exposure);
        assert!(salt_year.ruined_field_rate <= baseline.ruined_field_rate);
        assert!(salt_year.average_recovery_memory >= baseline.average_recovery_memory);
    }

    #[test]
    fn lowland_bell_reduces_stranded_districts() {
        let baseline = summarize_lowland_batch(&simulate_lowland_batch(
            "lowland-variant",
            24,
            8,
            LOWLAND_BASELINE,
        ));
        let bell = summarize_lowland_batch(&simulate_lowland_batch(
            "lowland-variant",
            24,
            8,
            find_lowland_policy("lowland-bell").unwrap(),
        ));

        assert!(bell.average_warning_lead >= baseline.average_warning_lead);
        assert!(bell.average_flood_loss <= baseline.average_flood_loss);
        assert!(bell.stranded_rate <= baseline.stranded_rate);
    }

    #[test]
    fn hearthline_reduces_cold_breaks() {
        let baseline = summarize_hearthline_batch(&simulate_hearthline_batch(
            "hearthline-variant",
            24,
            7,
            HEARTHLINE_BASELINE,
        ));
        let hearthline = summarize_hearthline_batch(&simulate_hearthline_batch(
            "hearthline-variant",
            24,
            7,
            find_hearthline_policy("hearthline").unwrap(),
        ));

        assert!(hearthline.connection_rate >= baseline.connection_rate);
        assert!(hearthline.average_travel_exposure <= baseline.average_travel_exposure);
        assert!(hearthline.cold_break_rate <= baseline.cold_break_rate);
    }

    #[test]
    fn rootwater_balances_living_infrastructure() {
        let baseline = summarize_rootwater_batch(&simulate_rootwater_batch(
            "rootwater-variant",
            24,
            10,
            ROOTWATER_BASELINE,
        ));
        let rootwater = summarize_rootwater_batch(&simulate_rootwater_batch(
            "rootwater-variant",
            24,
            10,
            find_rootwater_policy("rootwater").unwrap(),
        ));

        assert!(rootwater.average_terrain_health >= baseline.average_terrain_health);
        assert!(rootwater.average_route_capacity >= baseline.average_route_capacity);
        assert!(rootwater.drought_break_rate <= baseline.drought_break_rate);
    }
}
