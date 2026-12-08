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

pub(crate) fn print_playable_plan_summary(
    label: &str,
    plan: PlayablePlan,
    result: &PlayableSliceResult,
) {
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

pub(crate) fn print_playable_recommendation(
    seed: &str,
    recommendation: &PlayablePlanRecommendation,
) {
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

pub(crate) fn print_campaign_handoff(seed: &str, handoff: &PlayableCampaignHandoff) {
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

pub(crate) fn print_campaign_summary(seed: &str, summary: &PlayableCampaignSummary) {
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
        "summary_prompt:Carry {} forward as the remembered opening state for {seed}-next.",
        summary.handoff.plan.label
    );
}

pub(crate) fn print_campaign_log(seed: &str, log: &PlayableCampaignLog) {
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

pub(crate) fn print_campaign_replay_contract(contract: &PlayableCampaignReplayContract) {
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

pub(crate) fn print_campaign_preset_comparison(comparison: &PlayableCampaignPresetComparison) {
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

pub(crate) fn print_campaign_preset_recommendation(
    recommendation: &PlayableCampaignPresetRecommendation,
) {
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

pub(crate) fn print_campaign_replay_preview(preview: &PlayableCampaignReplayPreview) {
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

pub(crate) fn print_campaign_preview_checklist(checklist: &PlayableCampaignPreviewChecklist) {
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

pub(crate) fn print_campaign_checklist_export(export: &PlayableCampaignChecklistExport) {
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

pub(crate) fn print_campaign_launcher_action(action: &PlayableCampaignLauncherAction) {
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

pub(crate) fn print_campaign_launcher_confirmation(
    confirmation: &PlayableCampaignLauncherConfirmation,
) {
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

pub(crate) fn print_campaign_launcher_session(session: &PlayableCampaignLauncherSession) {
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

pub(crate) fn print_campaign_launcher_resume(resume: &PlayableCampaignLauncherResume) {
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

pub(crate) fn print_campaign_launcher_report(report: &PlayableCampaignLauncherReport) {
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

pub(crate) fn print_campaign_launcher_telemetry(telemetry: &PlayableCampaignLauncherTelemetry) {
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

pub(crate) fn print_campaign_launcher_manifest(manifest: &PlayableCampaignLauncherManifest) {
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
    println!("manifest:readiness_scope={}", manifest.readiness_scope);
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

pub(crate) fn print_campaign_launcher_restore_checklist(
    checklist: &PlayableCampaignLauncherRestoreChecklist,
) {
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

pub(crate) fn print_campaign_launcher_restore_receipt(
    receipt: &PlayableCampaignLauncherRestoreReceipt,
) {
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

pub(crate) fn print_campaign_launcher_closeout(closeout: &PlayableCampaignLauncherCloseout) {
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

pub(crate) fn print_campaign_launcher_handoff_packet(
    packet: &PlayableCampaignLauncherHandoffPacket,
) {
    let closeout = &packet.closeout;
    let receipt = &closeout.receipt;
    let report = &receipt.checklist.manifest.telemetry.report;
    let resume = &report.resume;
    let preview = &resume.session.confirmation.action.export.checklist.preview;
    println!(
        "launcher_handoff version={} id={} target={} ready={}",
        packet.version, packet.packet_id, packet.target, packet.handoff_ready
    );
    println!("handoff_readiness_scope={}", packet.readiness_scope);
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

pub(crate) fn print_campaign_launcher_ui_summary(summary: &PlayableCampaignLauncherUiSummary) {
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
    println!("ui_readiness_scope={}", packet.readiness_scope);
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

pub(crate) fn print_campaign_launcher_start_card(card: &PlayableCampaignLauncherStartCard) {
    let confirmation = &card.confirmation;
    let preview = &confirmation.action.export.checklist.preview;
    println!(
        "launcher_start_card version={} card={} confirmed={} target={}",
        card.version, card.card_id, confirmation.confirmed, card.target
    );
    println!("start_readiness_scope={}", card.readiness_scope);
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

pub(crate) fn print_campaign_launcher_card_comparison(
    comparison: &PlayableCampaignLauncherCardComparison,
) {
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

pub(crate) fn print_campaign_launcher_card_export(export: &PlayableCampaignLauncherCardExport) {
    println!("export:version={}", export.version);
    println!("export:id={}", export.export_id);
    println!("export:target={}", export.target);
    println!("export:comparison_id={}", export.comparison.comparison_id);
    for (field, value) in &export.fields {
        println!("export:{field}={value}");
    }
}

pub(crate) fn print_campaign_launcher_card_export_receipt(
    receipt: &PlayableCampaignLauncherCardExportReceipt,
) {
    println!("receipt:version={}", receipt.version);
    println!("receipt:id={}", receipt.receipt_id);
    println!("receipt:accepted={}", receipt.accepted);
    println!("receipt:adoption_target={}", receipt.adoption_target);
    println!("receipt:readiness_scope={}", receipt.readiness_scope);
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

pub(crate) fn print_campaign_launcher_adoption_packet(
    packet: &PlayableCampaignLauncherAdoptionPacket,
) {
    println!("adoption:version={}", packet.version);
    println!("adoption:id={}", packet.packet_id);
    println!("adoption:ready={}", packet.adoption_ready);
    println!("adoption:target={}", packet.receipt.adoption_target);
    println!("adoption:readiness_scope={}", packet.readiness_scope);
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

pub(crate) fn print_campaign_launcher_ui_render_packet(
    packet: &PlayableCampaignLauncherUiRenderPacket,
) {
    println!("render:version={}", packet.version);
    println!("render:id={}", packet.packet_id);
    println!("render:ready={}", packet.render_ready);
    println!("render:target={}", packet.target);
    println!("render:readiness_scope={}", packet.readiness_scope);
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

pub(crate) fn print_campaign_launcher_ui_screen_summary(
    screen: &PlayableCampaignLauncherUiScreenSummary,
) {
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
    println!("screen:readiness_scope={}", screen.readiness_scope);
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

pub(crate) fn print_campaign_launcher_player_choice_packet(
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

pub(crate) fn print_campaign_launcher_command_receipt(
    receipt: &PlayableCampaignLauncherCommandReceipt,
) {
    println!("command_receipt:version={}", receipt.version);
    println!("command_receipt:id={}", receipt.receipt_id);
    println!("command_receipt:ready={}", receipt.command_ready);
    println!("command_receipt:kind={}", receipt.command_kind);
    println!(
        "command_receipt:readiness_scope={}",
        receipt.readiness_scope
    );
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

pub(crate) fn print_plan_delta(metric: &str, baseline: f64, candidate: f64) {
    println!(
        "delta:{metric} baseline={baseline:.1} candidate={candidate:.1} change={:.1}",
        candidate - baseline
    );
}
