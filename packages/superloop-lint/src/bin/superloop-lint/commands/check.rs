// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use crate::{
    ExecutionPlan, ExitCode, Instant, TimedReport, check_with_plan, checker_output, finish_judgment,
};

/// Check every carrier source and emit the report.
pub fn run_check(
    plan: &ExecutionPlan,
    output: &checker_output::CheckOutputArgs,
    debug: bool,
    command_started: Instant,
) -> ExitCode {
    let report = check_with_plan(plan);
    let elapsed_micros = command_started.elapsed().as_micros();
    let clean = report.clean;

    if report.deferred != 0 {
        tracing::info!(target: "superloop_lint",
            "deferred to the repository's own programme: {} rows",
            report.deferred
        );
    }
    tracing::info!(target: "superloop_lint",
        sources_scanned = report.sources_scanned,
        mints = report.mints,
        citations_resolved = report.citations_resolved,
        covered = report.profile.covered,
        missing = report.profile.missing,
        collision_groups = report.profile.collision_groups,
        failures = report.failures,
        warnings = report.warnings,
        tolerated = report.tolerated,
        deferred = report.deferred,
        elapsed_micros,
        "label check complete"
    );

    let timed_report = TimedReport {
        report: &report,
        elapsed_micros,
    };

    // Keep the observation outside the build value and stamp decision
    // (´[TOOLS-inv:output:observation-stays-out-of-build-artifacts]´).
    finish_judgment(&timed_report, clean, output, debug)
}
