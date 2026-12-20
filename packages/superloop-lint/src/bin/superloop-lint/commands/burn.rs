// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use crate::{
    BurnWritePlan, Control, ControlWritePlan, ExecutionPlan, ExitCode, FINDINGS, Instant,
    MaintenanceMode, TimedReport, burn_with_write_plan, maintain_generated_with_plan, output,
    policy,
};
use superloop_lint::observation::{FailureClass, refuse};

/// Dispatch the burn command to whichever of its four readings was asked for.
///
/// The three maintenance modes are mutually exclusive and derive their result
/// from current observations. Bare verification is the fourth reading.
pub fn run_burn_command(
    plan: &ExecutionPlan,
    maintenance: Option<MaintenanceMode>,
    owners: &[String],
    policies: &[String],
    command_started: Instant,
) -> ExitCode {
    if let Some(mode) = maintenance {
        return run_maintenance(plan.control_write(), mode, owners, policies);
    }
    if !owners.is_empty() || !policies.is_empty() {
        policy::mark_refusal(FailureClass::Usage);
        tracing::error!(target: "superloop_lint", "burn selectors require --audit, --append, or --write");
        return output::ExitClass::Usage.exit_code();
    }
    run_burn(plan.burn_write(), false, false, command_started)
}

/// Run one controlled maintenance mode and emit its response.
///
/// Audit previews both directions; append raises and write lowers complete
/// selected pairs. Each publishes one JSON result on stdout. A refusal after a
/// list write is reported on stderr (´rule:lintcontracts:maintenance´).
pub fn run_maintenance(
    plan: ControlWritePlan<'_>,
    mode: MaintenanceMode,
    owners: &[String],
    policies: &[String],
) -> ExitCode {
    let result = {
        let stage = match mode {
            MaintenanceMode::Audit => superloop_lint::observation_span!("burn.maintenance.audit"),
            MaintenanceMode::Append => superloop_lint::observation_span!("burn.maintenance.append"),
            MaintenanceMode::Write => superloop_lint::observation_span!("burn.maintenance.write"),
        }
        .entered();
        let result = maintain_generated_with_plan(plan, mode, owners, policies);
        if let Control::Refused { class, .. } = &result {
            refuse(&stage, *class);
        }
        result
    };
    match result {
        Control::Refused { message, class } => {
            policy::mark_refusal(class);
            tracing::error!(target: "superloop_lint", message = %message, "the maintenance mode refused to run");

            if class == FailureClass::Usage {
                output::ExitClass::Usage.exit_code()
            } else {
                output::ExitClass::Failure.exit_code()
            }
        }
        Control::Completed { bytes, failures } => {
            use std::io::Write as _;

            tracing::info!(target: "superloop_lint",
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
                tracing::error!(target: "superloop_lint", error = %error, "failed to write JSON to stdout; the list file may already have changed");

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
