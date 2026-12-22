// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Production witnesses for the Meson census.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`census_library_result_and_visit_count_are_observed`] | observation | Library census retains its result and explicit visit count. |
//! | [`census_cli_publishes_one_record_and_marks_missing_list`] | observation | Census CLI records one result and a missing-list refusal. |

#[path = "support/observation_fixtures.rs"]
mod fixtures;
#[allow(dead_code)]
#[path = "support/observation.rs"]
mod observation;

use superloop_lint::observation::{Counter, Entry, FailureClass, record_operation};

/// Library census retains its result and explicit visit count.
///
///
/// # Panics
/// Panics only if the fixed fixture or census observation differs.
///
/// ´claim:observation:census-library-result-and-visit-count-are-observed´
/// ´test:integration:census-library-result-and-visit-count-are-observed´
#[test]
fn census_library_result_and_visit_count_are_observed() {
    let root = fixtures::build_mode_fixture("# One\n");
    let declared = root.path().join("declared.txt");
    let excluded = root.path().join("excluded.txt");
    std::fs::write(&declared, "adr/001-one.md\n").expect("declared list");
    std::fs::write(&excluded, "").expect("excluded list");
    let plan = superloop_lint::ExecutionPlan::compile(
        root.path(),
        superloop_lint::configuration(root.path()),
    )
    .expect("plan");
    let run = || superloop_lint::audit_meson_census(&plan, &declared, &excluded, "^$", None);
    let uncaptured = run();
    let captured = record_operation(
        superloop_lint::observation_profile("census"),
        Entry::LibraryRoot,
        |_| run(),
    );
    assert_eq!(
        serde_json::to_value(captured.value).expect("captured"),
        serde_json::to_value(uncaptured).expect("plain")
    );
    let stage = captured
        .observation
        .stages
        .iter()
        .find(|row| row.name == "census.audit")
        .expect("audit stage");
    let corpus = plan.topology().corpus();
    let tracked = u64::try_from(corpus.base().len()).expect("small fixture");
    let findings = u64::try_from(corpus.findings().len()).expect("small fixture");
    assert_eq!(
        stage.counts[&Counter::ItemsInspected],
        1 + tracked + tracked + findings
    );

    let missing = record_operation(
        superloop_lint::observation_profile("census"),
        Entry::LibraryRoot,
        |_| {
            superloop_lint::audit_meson_census(
                &plan,
                root.path().join("absent").as_path(),
                &excluded,
                "^$",
                None,
            )
        },
    );
    assert!(missing.value.is_err());
    let stage = missing
        .observation
        .stages
        .iter()
        .find(|row| row.name == "census.audit")
        .expect("audit stage");
    assert_eq!(stage.failures[&FailureClass::Configuration], 1);
}

/// Census CLI records one result and a missing-list refusal.
///
///
/// # Panics
/// Panics only if the fixed CLI fixture violates its output contract.
///
/// ´claim:observation:census-cli-publishes-one-record-and-marks-missing-list´
/// ´test:integration:census-cli-publishes-one-record-and-marks-missing-list´
#[test]
fn census_cli_publishes_one_record_and_marks_missing_list() {
    let root = fixtures::build_mode_fixture("# One\n");
    std::fs::write(root.path().join("declared.txt"), "adr/001-one.md\n").expect("declared list");
    std::fs::write(root.path().join("excluded.txt"), "").expect("excluded list");
    let output = fixtures::observable(
        root.path(),
        &[
            "census",
            "--declared",
            "declared.txt",
            "--excluded",
            "excluded.txt",
            "--pattern",
            "^$",
        ],
    );
    let payload = observation::final_observation(&output);
    observation::stage_by_path(&payload, &["census", "census.audit"]);

    let refused = fixtures::observable(
        root.path(),
        &[
            "census",
            "--declared",
            "absent",
            "--excluded",
            "excluded.txt",
            "--pattern",
            "^$",
        ],
    );
    let payload = observation::final_observation(&refused);
    assert_eq!(payload["stages"][0]["failures"]["configuration"], 1);
    assert_eq!(
        observation::stage_by_path(&payload, &["census", "census.audit"])["failures"]["configuration"],
        1
    );
}
