// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use crate::{
    ExitCode, FINDINGS, FixWritePlan, Profile, fix_todo_with_write_plan, fix_with_write_plan,
    is_tree_dirty, output, policy,
};

/// Sweep an inventory profile's labels and emit the report.
pub fn run_fix(
    plan: FixWritePlan<'_>,
    profile: Profile,
    write: bool,
    allow_dirty: bool,
) -> ExitCode {
    let dry_run = !write;

    if write && !allow_dirty {
        let admission = superloop_lint::observation_span!("fix.dirty-admission");
        let _stage = admission.enter();
        match is_tree_dirty(plan.root()) {
            Ok(true) => {
                superloop_lint::observation::refuse(
                    &admission,
                    superloop_lint::observation::FailureClass::Admission,
                );
                superloop_lint::output_policy::mark_refusal(
                    superloop_lint::observation::FailureClass::Admission,
                );
                tracing::error!(target: "superloop_lint",
                    "the working tree has uncommitted changes; pass --allow-dirty to sweep anyway"
                );
                return output::ExitClass::Failure.exit_code();
            }
            Ok(false) => {}
            Err(error) => {
                superloop_lint::observation::refuse(
                    &admission,
                    superloop_lint::observation::FailureClass::Admission,
                );
                superloop_lint::output_policy::mark_refusal(
                    superloop_lint::observation::FailureClass::Admission,
                );
                tracing::error!(target: "superloop_lint", error = %error, "could not establish whether the working tree is clean");
                return output::ExitClass::Failure.exit_code();
            }
        }
    }

    let report = match profile {
        Profile::Test => fix_with_write_plan(plan, dry_run),
        Profile::Todo => fix_todo_with_write_plan(plan, dry_run),
    };

    tracing::info!(target: "superloop_lint",
        profile = report.profile,
        covered = report.outcome.covered,
        inserted = report.outcome.inserted,
        repaired = report.outcome.repaired,
        unchanged = report.outcome.unchanged,
        refused = report.outcome.refused,
        files_changed = report.outcome.files_changed,
        dry_run,
        "label sweep complete"
    );

    if let Err(error) = policy::emit(&report) {
        superloop_lint::output_policy::mark_refusal(error.class);
        tracing::error!(target: "superloop_lint", error = %error, "failed to write JSON to stdout");
        return output::ExitClass::Failure.exit_code();
    }

    if report.failures == 0 {
        output::ExitClass::Success.exit_code()
    } else {
        ExitCode::from(FINDINGS)
    }
}
