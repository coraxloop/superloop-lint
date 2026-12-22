// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Production witnesses for label export.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`export_library_result_and_refusal_are_observed`] | observation | Library export retains its result and refusal stage. |
//! | [`export_cli_publishes_one_record_and_marks_unknown_owner`] | observation | Export CLI records one result and an unknown-owner refusal. |

#[path = "support/observation_fixtures.rs"]
mod fixtures;
#[allow(dead_code)]
#[path = "support/observation.rs"]
mod observation;

use superloop_lint::observation::{Entry, FailureClass, record_operation};

/// Library export retains its result and refusal stage.
///
///
/// # Panics
/// Panics only if the fixed export fixture or observation differs.
///
/// ´claim:observation:export-library-result-and-refusal-are-observed´
/// ´test:integration:export-library-result-and-refusal-are-observed´
#[test]
fn export_library_result_and_refusal_are_observed() {
    let root = fixtures::build_mode_fixture("# One\n");
    let plan = superloop_lint::ExecutionPlan::compile(
        root.path(),
        superloop_lint::configuration(root.path()),
    )
    .expect("plan");
    let uncaptured = superloop_lint::export_with_plan(&plan, "PROJECTA");
    let captured = record_operation(
        superloop_lint::observation_profile("export"),
        Entry::LibraryRoot,
        |_| superloop_lint::export_with_plan(&plan, "PROJECTA"),
    );
    assert_eq!(captured.value, uncaptured);
    assert_eq!(
        captured
            .observation
            .stages
            .iter()
            .filter(|row| row.name == "export.collect")
            .count(),
        1
    );

    let refused = record_operation(
        superloop_lint::observation_profile("export"),
        Entry::LibraryRoot,
        |_| superloop_lint::export_with_plan(&plan, "UNKNOWN"),
    );
    assert!(refused.value.is_err());
    let stage = refused
        .observation
        .stages
        .iter()
        .find(|row| row.name == "export.collect")
        .expect("collect stage");
    assert_eq!(stage.failures[&FailureClass::Usage], 1);
}

/// Export CLI records one result and an unknown-owner refusal.
///
///
/// # Panics
/// Panics only if the fixed CLI fixture violates its output contract.
///
/// ´claim:observation:export-cli-publishes-one-record-and-marks-unknown-owner´
/// ´test:integration:export-cli-publishes-one-record-and-marks-unknown-owner´
#[test]
fn export_cli_publishes_one_record_and_marks_unknown_owner() {
    let root = fixtures::build_mode_fixture("# One\n");
    let output = fixtures::observable(
        root.path(),
        &["export", "--owner", "PROJECTA", "--out", "registry.toml"],
    );
    let payload = observation::final_observation(&output);
    observation::stage_by_path(&payload, &["export", "export.collect"]);
    observation::stage_by_path(&payload, &["export", "export.write"]);
    let markdown_parses: u64 = payload["stages"]
        .as_array()
        .expect("stage rows")
        .iter()
        .filter(|row| row["name"] == "reader.markdown")
        .map(|row| {
            row["counts"]["parse_markdown_attempts"]
                .as_u64()
                .unwrap_or(0)
        })
        .sum();
    assert_eq!(markdown_parses, 2);

    let refused = fixtures::observable(
        root.path(),
        &["export", "--owner", "UNKNOWN", "--out", "missing.toml"],
    );
    let payload = observation::final_observation(&refused);
    assert_eq!(payload["stages"][0]["failures"]["usage"], 1);
    assert_eq!(
        observation::stage_by_path(&payload, &["export", "export.collect"])["failures"]["usage"],
        1
    );
}
