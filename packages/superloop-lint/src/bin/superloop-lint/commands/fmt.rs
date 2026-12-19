// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use crate::{
    ExitCode, FINDINGS, FailureClass, PathBuf, checker_output, finish_judgment, format_paths,
    output, policy,
};

/// Format Markdown paths and emit the result.
pub fn run_fmt(
    paths: &[PathBuf],
    check: bool,
    output: &checker_output::CheckOutputArgs,
    debug: bool,
) -> ExitCode {
    let report = match format_paths(paths, check) {
        Ok(report) => report,
        Err(error) => {
            policy::mark_refusal(error.failure_class());
            tracing::error!(target: "superloop_lint", error = %error, check, "markdown formatting failed");
            return output::ExitClass::Failure.exit_code();
        }
    };

    for change in &report.changed {
        if check {
            tracing::info!(target: "superloop_lint",
                path = change.path,
                elapsed_micros = change.elapsed_micros,
                "markdown would change"
            );
        } else {
            tracing::info!(target: "superloop_lint",
                path = change.path,
                elapsed_micros = change.elapsed_micros,
                "markdown formatted"
            );
        }
    }

    for rejection in &report.rejected {
        if let (Some(event_index), Some(difference), Some(input_range)) = (
            rejection.event_index,
            rejection.difference.as_deref(),
            rejection.input_range.as_ref(),
        ) {
            tracing::error!(target: "superloop_lint",
                path = rejection.path,
                kind = rejection.kind,
                cause = rejection.cause,
                event_index,
                difference,
                input_start = input_range.start,
                input_end = input_range.end,
                elapsed_micros = rejection.elapsed_micros,
                "markdown rejected"
            );
        } else {
            tracing::error!(target: "superloop_lint",
                path = rejection.path,
                kind = rejection.kind,
                cause = rejection.cause,
                elapsed_micros = rejection.elapsed_micros,
                "markdown rejected"
            );
        }
    }

    tracing::info!(target: "superloop_lint",
        files_scanned = report.files_scanned,
        files_changed = report.files_changed,
        files_rejected = report.files_rejected,
        elapsed_micros = report.elapsed_micros,
        check,
        "markdown formatting complete"
    );

    if check {
        if output.report.is_some() {
            let value = match build_value(&report) {
                Ok(value) => value,
                Err(error) => {
                    policy::mark_refusal(FailureClass::Publication);
                    tracing::error!(target: "superloop_lint", error = %error, "failed to serialize formatter report");
                    return output::ExitClass::Failure.exit_code();
                }
            };
            return finish_judgment(
                &value,
                report.files_rejected == 0 && !report.has_changes(),
                output,
                debug,
            );
        }
        return finish_judgment(
            &report,
            report.files_rejected == 0 && !report.has_changes(),
            output,
            debug,
        );
    }
    if let Err(error) = policy::emit(&report) {
        policy::mark_refusal(error.class);
        tracing::error!(target: "superloop_lint", error = %error, "failed to write JSON to stdout");
        return output::ExitClass::Failure.exit_code();
    }

    if report.files_rejected != 0 || (check && report.has_changes()) {
        ExitCode::from(FINDINGS)
    } else {
        output::ExitClass::Success.exit_code()
    }
}

fn build_value(report: &superloop_lint::FormatReport) -> serde_json::Result<serde_json::Value> {
    let mut value = serde_json::to_value(report)?;
    for key in ["changed", "rejected"] {
        if let Some(rows) = value.get_mut(key).and_then(serde_json::Value::as_array_mut) {
            for row in rows {
                if let Some(object) = row.as_object_mut() {
                    object.remove("elapsed_micros");
                }
            }
        }
    }
    Ok(value)
}
