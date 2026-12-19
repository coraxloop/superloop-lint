// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use crate::{
    ExitCode, FINDINGS, Instant, ProjectionWritePlan, TimedReport, checker_output, finish_judgment,
    output, policy, project_with_write_plan,
};

/// Verify or regenerate three generated surfaces — both projections of ADR-T-017 and
/// the constant pins of ADR-T-018 — and emit the report.
pub fn run_project(
    plan: &ProjectionWritePlan<'_>,
    write: bool,
    output: &checker_output::CheckOutputArgs,
    debug: bool,
    command_started: Instant,
) -> ExitCode {
    let report = project_with_write_plan(plan, write);
    let elapsed_micros = command_started.elapsed().as_micros();

    tracing::info!(target: "superloop_lint",
        index_considered = report.index.considered,
        index_unchanged = report.index.unchanged,
        index_rewritten = report.index.rewritten,
        index_bootstrapped = report.index.bootstrapped,
        matrix_considered = report.matrix.considered,
        matrix_unchanged = report.matrix.unchanged,
        matrix_rewritten = report.matrix.rewritten,
        matrix_bootstrapped = report.matrix.bootstrapped,
        failures = report.failures,
        elapsed_micros,
        write,
        "projection complete"
    );

    let timed_report = TimedReport {
        report: &report,
        elapsed_micros,
    };

    if !write {
        return finish_judgment(&timed_report, report.failures == 0, output, debug);
    }
    if let Err(error) = policy::emit(&timed_report) {
        policy::mark_refusal(error.class);
        tracing::error!(target: "superloop_lint", error = %error, "failed to write JSON to stdout");
        return output::ExitClass::Failure.exit_code();
    }

    if report.failures == 0 {
        output::ExitClass::Success.exit_code()
    } else {
        ExitCode::from(FINDINGS)
    }
}
