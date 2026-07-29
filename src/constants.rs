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

pub(crate) const BASELINE: SettlementVariant = SettlementVariant {
    name: "baseline",
    food_bonus: 0,
    wood_bonus: 0,
    housing_bonus: 0,
    winter_penalty: 0,
};

pub(crate) const VARIANTS: &[SettlementVariant] = &[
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

pub(crate) const EXILE_VILLAGE: DesignProfile = DesignProfile {
    name: "exile-village",
    label: "local survival town",
    food_volatility: 8,
    fuel_volatility: 6,
    logistics_drag: 2,
    event_pressure: 14,
    social_pressure: 4,
    growth_pressure: 2,
};

pub(crate) const PROFILES: &[DesignProfile] = &[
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

pub(crate) const HOUSEHOLD_BASELINE: HouseholdPolicy = HouseholdPolicy {
    name: "baseline",
    food_share: 0,
    labor_burden: 0,
    trust_bonus: 0,
    class_bias: 0,
    festival_cadence: 0,
};

pub(crate) const HOUSEHOLD_POLICIES: &[HouseholdPolicy] = &[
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

pub(crate) const LOGISTICS_BASELINE: LogisticsPolicy = LogisticsPolicy {
    name: "baseline",
    storage_bonus: 0,
    path_bonus: 0,
    carrier_bonus: 0,
    maintenance_bonus: 0,
    service_bonus: 0,
};

pub(crate) const LOGISTICS_POLICIES: &[LogisticsPolicy] = &[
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

pub(crate) const STORM_BASELINE: StormPolicy = StormPolicy {
    name: "baseline",
    carryover_bonus: 0,
    reputation_bonus: 0,
    salvage_bonus: 0,
    impatience_shift: 0,
    abandonment_cost: 0,
};

pub(crate) const STORM_POLICIES: &[StormPolicy] = &[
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

pub(crate) const STORY_BASELINE: StoryPolicy = StoryPolicy {
    name: "baseline",
    event_buffer: 0,
    bond_bonus: 0,
    scar_recovery: 0,
    memory_bonus: 0,
    spotlight_risk: 0,
};

pub(crate) const STORY_POLICIES: &[StoryPolicy] = &[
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

pub(crate) const STREAM_NAMES: [&str; 5] = [
    "first-winter",
    "household",
    "logistics",
    "storm-cycle",
    "story-colony",
];

pub(crate) const PROTOTYPE_CANDIDATES: &[PrototypeCandidate] = &[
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

pub(crate) const PILGRIM_BASELINE: PilgrimPolicy = PilgrimPolicy {
    name: "baseline",
    pack_bonus: 0,
    anchor_bonus: 0,
    salvage_bonus: 0,
    pace_bonus: 0,
    strain_shift: 0,
};

pub(crate) const PILGRIM_POLICIES: &[PilgrimPolicy] = &[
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

pub(crate) const MARKET_BASELINE: MarketPolicy = MarketPolicy {
    name: "baseline",
    cadence_bonus: 0,
    transparency_bonus: 0,
    ration_bonus: 0,
    rumor_control: 0,
    hoard_pressure: 0,
};

pub(crate) const MARKET_POLICIES: &[MarketPolicy] = &[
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

pub(crate) const GRANARY_BASELINE: GranaryPolicy = GranaryPolicy {
    name: "baseline",
    share_bonus: 0,
    audit_bonus: 0,
    reserve_bonus: 0,
    council_bonus: 0,
    free_ride_pressure: 0,
};

pub(crate) const GRANARY_POLICIES: &[GranaryPolicy] = &[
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

pub(crate) const LANTERN_BASELINE: LanternPolicy = LanternPolicy {
    name: "baseline",
    oil_bonus: 0,
    census_bonus: 0,
    service_bonus: 0,
    trust_bonus: 0,
    upkeep_burden: 0,
};

pub(crate) const LANTERN_POLICIES: &[LanternPolicy] = &[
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

pub(crate) const ORCHARD_BASELINE: OrchardPolicy = OrchardPolicy {
    name: "baseline",
    maturity_bonus: 0,
    legitimacy_bonus: 0,
    food_bonus: 0,
    memory_bonus: 0,
    blight_risk: 0,
};

pub(crate) const ORCHARD_POLICIES: &[OrchardPolicy] = &[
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

pub(crate) const BLACKSOIL_BASELINE: BlacksoilPolicy = BlacksoilPolicy {
    name: "baseline",
    extraction_bonus: 0,
    remediation_bonus: 0,
    vote_bonus: 0,
    ledger_bonus: 0,
    delay_risk: 0,
};

pub(crate) const BLACKSOIL_POLICIES: &[BlacksoilPolicy] = &[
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

pub(crate) const SALT_BASELINE: SaltPolicy = SaltPolicy {
    name: "baseline",
    storm_harvest_bonus: 0,
    drainage_bonus: 0,
    rotation_bonus: 0,
    seed_reserve_bonus: 0,
    exposure_risk: 0,
};

pub(crate) const SALT_POLICIES: &[SaltPolicy] = &[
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

pub(crate) const LOWLAND_BASELINE: LowlandPolicy = LowlandPolicy {
    name: "baseline",
    bell_lead_bonus: 0,
    evacuation_bonus: 0,
    stockpile_bonus: 0,
    recovery_bonus: 0,
    wall_bias: 0,
};

pub(crate) const LOWLAND_POLICIES: &[LowlandPolicy] = &[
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

pub(crate) const HEARTHLINE_BASELINE: HearthlinePolicy = HearthlinePolicy {
    name: "baseline",
    connector_bonus: 0,
    public_room_bonus: 0,
    fuel_share_bonus: 0,
    maintenance_bonus: 0,
    sprawl_risk: 0,
};

pub(crate) const HEARTHLINE_POLICIES: &[HearthlinePolicy] = &[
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

pub(crate) const ROOTWATER_BASELINE: RootwaterPolicy = RootwaterPolicy {
    name: "baseline",
    water_root_bonus: 0,
    farm_root_bonus: 0,
    road_root_bonus: 0,
    housing_root_bonus: 0,
    overgrowth_risk: 0,
};

pub(crate) const ROOTWATER_POLICIES: &[RootwaterPolicy] = &[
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

pub(crate) const PILGRIM_LOSS_BASELINE: PilgrimLossPolicy = PilgrimLossPolicy {
    name: "baseline",
    pilgrim_policy: "baseline",
    storm_policy: "baseline",
    movement_weight: 1.0,
    continuity_weight: 1.0,
    legibility_weight: 1.0,
};

pub(crate) const PILGRIM_LOSS_POLICIES: &[PilgrimLossPolicy] = &[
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

pub(crate) const BALANCED_PACK_CHOICE: PlayablePackChoice = PlayablePackChoice {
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

pub(crate) const PLAYABLE_PACK_CHOICES: &[PlayablePackChoice] = &[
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

pub(crate) const OLD_ROAD_ROUTE: PlayableRouteChoice = PlayableRouteChoice {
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

pub(crate) const PLAYABLE_ROUTE_CHOICES: &[PlayableRouteChoice] = &[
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

pub(crate) const HEARTH_CIRCLE_ANCHOR: PlayableAnchorChoice = PlayableAnchorChoice {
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

pub(crate) const PLAYABLE_ANCHOR_CHOICES: &[PlayableAnchorChoice] = &[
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

pub(crate) const BALANCED_PLAYABLE_PLAN: PlayablePlan = PlayablePlan {
    name: "balanced",
    label: "Balanced pilgrimage",
    pack: "balanced",
    route: "old-road",
    anchor: "hearth-circle",
};

pub(crate) const PLAYABLE_PLANS: &[PlayablePlan] = &[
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

pub(crate) const PLAYABLE_CAMPAIGN_PRESETS: &[PlayableCampaignPreset] = &[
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

