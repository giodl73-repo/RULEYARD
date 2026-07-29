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

pub(crate) fn parse_campaign_log_goals(goals: &str) -> Vec<&'static str> {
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

