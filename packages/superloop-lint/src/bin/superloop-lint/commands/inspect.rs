// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use crate::{
    COMMAND, ExecutionPlan, ExitCode, ExportReport, ExportReportV2, Label,
    VersionedRegistryDocument, checker_output, coverage_with_plan, export_versioned_with_plan,
    finalizer_error_exit, finish_judgment, output, policy, report_with_plan, shape_with_plan,
    write_versioned_export,
};
use superloop_lint::observation::{FailureClass, refuse};

const fn finalizer_class(error: &checker_output::CheckResultError) -> FailureClass {
    match error {
        checker_output::CheckResultError::InconsistentRuntime(_) => FailureClass::Reader,
        checker_output::CheckResultError::InvalidMode
        | checker_output::CheckResultError::AliasedOutputs(_) => FailureClass::Usage,
        checker_output::CheckResultError::TtyRefusal => FailureClass::Terminal,
        checker_output::CheckResultError::Io(_) => FailureClass::Publication,
    }
}

/// Audit the declared Meson census and publish its result.
pub fn run_census(
    plan: &ExecutionPlan,
    declared: &std::path::Path,
    excluded: &std::path::Path,
    pattern: &str,
    required: Option<&std::path::Path>,
    output: &checker_output::CheckOutputArgs,
    debug: bool,
) -> ExitCode {
    let report = match superloop_lint::audit_meson_census_classified(
        plan, declared, excluded, pattern, required,
    ) {
        Ok(report) => report,
        Err((error, class)) => {
            policy::mark_refusal(class);
            tracing::error!(target: "superloop_lint", error = %error, "census could not run");
            return output::ExitClass::Failure.exit_code();
        }
    };
    for refusal in &report.refusals {
        tracing::error!(target: "superloop_lint", refusal = %refusal, "census refusal");
    }
    let clean = report.clean;
    finish_judgment(&report, clean, output, debug)
}

/// Publish the resolved citation sites for the selected plan.
pub fn run_citation_sites(
    plan: &ExecutionPlan,
    output: &checker_output::CheckOutputArgs,
) -> ExitCode {
    let report = superloop_lint::citation_sites_with_plan(plan);
    let publication = superloop_lint::observation_span!("publication.result");
    let _guard = publication.clone().entered();
    if let Err(error) = checker_output::finish_check_command(COMMAND, output, &report) {
        let class = finalizer_class(&error);
        superloop_lint::observation::refuse(&publication, class);
        policy::mark_refusal(class);
        tracing::error!(target: "superloop_lint", error = %error, "failed to publish citation sites");
        return finalizer_error_exit(&error);
    }
    output::ExitClass::Success.exit_code()
}

/// Write the selected local owners' portable registry and report its size.
pub fn run_export(
    plan: &ExecutionPlan,
    owner: Option<&str>,
    out: &std::path::Path,
    output: &checker_output::CheckOutputArgs,
) -> ExitCode {
    let document = match export_versioned_with_plan(plan, owner) {
        Ok(document) => document,
        Err(refusal) => {
            let class = if owner.is_none() && plan.snapshot().export_prefix().is_none()
                || owner.is_some_and(|name| {
                    !plan.snapshot().owners().iter().any(|known| known == name)
                        || plan.snapshot().normalized_imports().contains_key(name)
                }) {
                FailureClass::Usage
            } else {
                FailureClass::Verification
            };
            policy::mark_refusal(class);
            tracing::error!(target: "superloop_lint", refusal, "label export refused");
            return output::ExitClass::Failure.exit_code();
        }
    };
    if let Err(refusal) = policy::require_consistent_runtime() {
        policy::mark_refusal(FailureClass::Reader);
        tracing::error!(target: "superloop_lint", %refusal, "label export refused");
        return output::ExitClass::Failure.exit_code();
    }
    let span = superloop_lint::observation_span!("export.write");
    let write = {
        let _stage = span.enter();
        let result = write_versioned_export(&document, out);
        if result.is_err() {
            refuse(&span, FailureClass::Mutation);
        }
        result
    };
    if let Err(refusal) = write {
        policy::mark_refusal(FailureClass::Mutation);
        tracing::error!(target: "superloop_lint", refusal, "label export refused");
        return output::ExitClass::Failure.exit_code();
    }
    let publication = superloop_lint::observation_span!("publication.result");
    let _guard = publication.clone().entered();
    let result = match &document {
        VersionedRegistryDocument::V1(document) => checker_output::finish_check_command(
            COMMAND,
            output,
            &ExportReport {
                owner: owner.unwrap_or_default().to_owned(),
                out: out.to_string_lossy().into_owned(),
                labels: document.labels.len(),
            },
        ),
        VersionedRegistryDocument::V2(document) => checker_output::finish_check_command(
            COMMAND,
            output,
            &ExportReportV2 {
                owners: document
                    .source
                    .owners
                    .iter()
                    .map(|name| format!("{}-{name}", document.source.export_prefix))
                    .collect(),
                export_prefix: document.source.export_prefix.clone(),
                out: out.to_string_lossy().into_owned(),
                labels: document.labels.len(),
            },
        ),
    };
    if let Err(error) = result {
        let class = finalizer_class(&error);
        superloop_lint::observation::refuse(&publication, class);
        policy::mark_refusal(class);
        tracing::error!(target: "superloop_lint", error = %error, "failed to publish export report");
        return finalizer_error_exit(&error);
    }
    output::ExitClass::Success.exit_code()
}

/// Report the reference graph and emit the result.
///
/// A label that is not well-formed is a usage failure rather than an empty
/// lookup: asking for the citations of a token that no occurrence could ever
/// carry is a mistake in the question, and answering "none" would hide it.
pub fn run_report(plan: &ExecutionPlan, cites: Option<&str>, hubs: usize) -> ExitCode {
    let label = match cites.map(Label::parse) {
        None => None,
        Some(Some(label)) => Some(label),
        Some(None) => {
            policy::mark_refusal(FailureClass::Usage);
            tracing::error!(target: "superloop_lint",
                cites = cites.unwrap_or_default(),
                "the label to look up is not well-formed"
            );
            return output::ExitClass::Usage.exit_code();
        }
    };

    let report = report_with_plan(plan, label.as_ref(), hubs);

    tracing::info!(target: "superloop_lint",
        sources_scanned = report.sources_scanned,
        mints = report.summary.mints,
        citations = report.summary.citations,
        orphans = report.summary.orphans.len(),
        dangling = report.dangling.len(),
        "graph report complete"
    );

    if let Err(error) = policy::emit(&report) {
        policy::mark_refusal(error.class);
        tracing::error!(target: "superloop_lint", error = %error, "failed to write JSON to stdout");
        return output::ExitClass::Failure.exit_code();
    }

    output::ExitClass::Success.exit_code()
}

/// Count the corpus's claims and emit the coverage report.
pub fn run_coverage(plan: &ExecutionPlan, uncited: usize) -> ExitCode {
    let report = coverage_with_plan(plan, uncited);

    tracing::info!(target: "superloop_lint",
        sources_scanned = report.sources_scanned,
        covered = report.summary.covered,
        claimed = report.summary.claimed,
        unclaimed = report.summary.unclaimed,
        mints = report.summary.mints,
        citations = report.summary.citations,
        uncited = report.summary.uncited,
        intents = report.summary.intents,
        unwitnessed = report.summary.unwitnessed,
        "coverage report complete"
    );

    if let Err(error) = policy::emit(&report) {
        policy::mark_refusal(error.class);
        tracing::error!(target: "superloop_lint", error = %error, "failed to write JSON to stdout");
        return output::ExitClass::Failure.exit_code();
    }

    output::ExitClass::Success.exit_code()
}

/// Measure the corpus's shape and emit the report.
pub fn run_shape(plan: &ExecutionPlan) -> ExitCode {
    let report = shape_with_plan(plan);

    tracing::info!(target: "superloop_lint",
        sources_scanned = report.sources_scanned,
        documents_measured = report.summary.documents_measured,
        environments = report.summary.environments,
        named = report.summary.named,
        words_p50 = report.summary.words.p50,
        words_p90 = report.summary.words.p90,
        division_words_p50 = report.summary.division_words.p50,
        "shape report complete"
    );

    if let Err(error) = policy::emit(&report) {
        policy::mark_refusal(error.class);
        tracing::error!(target: "superloop_lint", error = %error, "failed to write JSON to stdout");
        return output::ExitClass::Failure.exit_code();
    }

    output::ExitClass::Success.exit_code()
}
