// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use crate::{
    BurnWritePlan, Control, ControlWritePlan, ExecutionPlan, ExitCode, FINDINGS, Instant,
    Operation, PathBuf, TimedReport, burn_with_write_plan, lower_lists_with_plan,
    maintain_with_plan, output, policy, refuse_incoherent_write,
};
use superloop_lint::observation::{FailureClass, refuse};

/// Dispatch the burn command to whichever of its four readings was asked for.
///
/// The three maintenance modes are mutually exclusive. Audit and append read one
/// request from standard input and require a response path, so a mode named
/// without its durable receipt is a usage failure rather than a run with a
/// default. Bare verification and the lowering write are the fourth reading, and
/// the write lowers the declared lists beside the Markdown registers it has
/// always rewritten.
pub fn run_burn_command(
    plan: &ExecutionPlan,
    write: bool,
    maintenance: Option<(Operation, Option<PathBuf>)>,
    command_started: Instant,
) -> ExitCode {
    if let Some((operation, output)) = maintenance {
        let Some(output) = output else {
            policy::mark_refusal(FailureClass::Usage);
            return output::ExitClass::Usage.exit_code();
        };

        return run_maintenance(plan.control_write(), operation, &output);
    }

    let writer = plan.burn_write();

    if let Err(code) = refuse_incoherent_write(writer.guard(), write) {
        return code;
    }

    let lowering = if write {
        let stage = superloop_lint::observation_span!("burn.lower").entered();
        let result = lower_declared_lists(writer, true);
        if result.is_err() {
            refuse(&stage, FailureClass::Mutation);
        }
        result
    } else {
        Ok(false)
    };
    let lowered = match lowering {
        Ok(lowered) => lowered,
        Err(error) => {
            policy::mark_refusal(FailureClass::Mutation);
            tracing::error!(target: "superloop_lint", error = %error, "could not lower the declared lists");

            return output::ExitClass::Failure.exit_code();
        }
    };

    run_burn(writer, write, lowered, command_started)
}

/// Lower the declared lists to the census, where a lowering write asked for it.
///
/// The Markdown registers keep their own writer; what this adds is that a wave
/// which has earned a lower ceiling records it in the declaration as well. A run
/// that is not writing, and a tree with no declaration, both have nothing to
/// lower.
pub fn lower_declared_lists(plan: BurnWritePlan<'_>, write: bool) -> std::io::Result<bool> {
    if write {
        lower_lists_with_plan(plan.control())
    } else {
        Ok(false)
    }
}

/// Run one controlled maintenance mode and emit its response.
///
/// The response file and the stdout object are the same bytes: the file is made
/// durable first and copied to stdout afterwards, so the receipt travelling with
/// a change and the object a caller reads cannot tell different stories
/// (´rule:lintcontracts:maintenance´). A refusal can occur after a list write;
/// the control result reports it without writing stdout. The
/// request arrives through standard input and is handed to the control plan as
/// bytes rather than as a path (´rule:lintcontracts:maintenance´).
pub fn run_maintenance(
    plan: ControlWritePlan<'_>,
    operation: Operation,
    output: &std::path::Path,
) -> ExitCode {
    use std::io::Read as _;

    let mut request = Vec::new();
    let read = {
        let stage = superloop_lint::observation_span!("burn.maintenance.request").entered();
        let result = std::io::stdin().lock().read_to_end(&mut request);
        if result.is_err() {
            refuse(&stage, FailureClass::Reader);
        }
        result
    };

    if let Err(error) = read {
        policy::mark_refusal(FailureClass::Reader);
        tracing::error!(target: "superloop_lint", error = %error, "failed to read the maintenance request from stdin");

        return output::ExitClass::Failure.exit_code();
    }

    let result = {
        let stage = match operation {
            Operation::Audit => superloop_lint::observation_span!("burn.maintenance.audit"),
            Operation::Append => superloop_lint::observation_span!("burn.maintenance.append"),
        }
        .entered();
        let result = maintain_with_plan(plan, operation, &request, output);
        if let Control::Refused { class, .. } = &result {
            refuse(&stage, *class);
        }
        result
    };
    match result {
        Control::Refused { message, class } => {
            policy::mark_refusal(class);
            tracing::error!(target: "superloop_lint", operation = operation.as_str(), message = %message, "the maintenance mode refused to run");

            output::ExitClass::Failure.exit_code()
        }
        Control::Completed { bytes, failures } => {
            use std::io::Write as _;

            tracing::info!(target: "superloop_lint",
                operation = operation.as_str(),
                failures,
                "maintenance complete"
            );

            let published = {
                let stage = superloop_lint::observation_span!("publication.result").entered();
                let result = std::io::stdout().write_all(&bytes);
                if result.is_err() {
                    refuse(&stage, FailureClass::Publication);
                }
                result
            };
            if let Err(error) = published {
                policy::mark_refusal(FailureClass::Publication);
                policy::mark_publication_attempt(false);
                tracing::error!(target: "superloop_lint", error = %error, "failed to write JSON to stdout");

                return output::ExitClass::Failure.exit_code();
            }
            policy::mark_publication_attempt(true);

            if failures == 0 {
                output::ExitClass::Success.exit_code()
            } else {
                ExitCode::from(FINDINGS)
            }
        }
    }
}

/// Census every burn list and emit the report.
pub fn run_burn(
    plan: BurnWritePlan<'_>,
    write: bool,
    lowered: bool,
    command_started: Instant,
) -> ExitCode {
    let mut report = burn_with_write_plan(plan, write);
    report.lowered = lowered;
    let elapsed_micros = command_started.elapsed().as_micros();

    for family in &report.families {
        tracing::info!(target: "superloop_lint",
            family = family.family,
            files_scanned = family.files_scanned,
            occurrences = family.occurrences,
            files_holding = family.files_holding,
            registered = family.registered,
            owed = family.owed,
            excluded = family.excluded.join(", "),
            "burn list censused"
        );
    }

    tracing::info!(target: "superloop_lint",
        declared = report.families.len(),
        occurrences = report
            .families
            .iter()
            .map(|family| family.occurrences)
            .sum::<usize>(),
        failures = report.failures,
        elapsed_micros,
        write,
        lowered,
        "burn census complete"
    );

    let timed_report = TimedReport {
        report: &report,
        elapsed_micros,
    };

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
