// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use crate::{
    AssemblyWritePlan, ExitCode, FINDINGS, Instant, TimedReport, assemble_with_write_plan,
    checker_output, finish_judgment, output, policy,
};

/// Verify or regenerate every assembled publication and emit the report.
pub fn run_assemble(
    plan: AssemblyWritePlan<'_>,
    write: bool,
    output: &checker_output::CheckOutputArgs,
    debug: bool,
    command_started: Instant,
) -> ExitCode {
    let report = assemble_with_write_plan(plan, write);
    let elapsed_micros = command_started.elapsed().as_micros();

    tracing::info!(target: "superloop_lint",
        declared = report.assemblies.len(),
        dormant = report
            .assemblies
            .iter()
            .filter(|assembly| assembly.dormant)
            .count(),
        written = report
            .assemblies
            .iter()
            .filter(|assembly| assembly.written)
            .count(),
        failures = report.failures,
        elapsed_micros,
        write,
        "assembly complete"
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
