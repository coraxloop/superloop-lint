// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Production witnesses for informational commands.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`inspect_library_calls_keep_results_and_enter_their_stage`] | observation | Inspection library calls keep results and enter their stages. |
//! | [`inspect_cli_variants_publish_one_record_and_their_stage`] | observation | Inspection CLI variants each publish one record. |

#[path = "support/observation_fixtures.rs"]
mod fixtures;
#[allow(dead_code)]
#[path = "support/observation.rs"]
mod observation;

use superloop_lint::observation::{Entry, record_operation};

/// Inspection library calls keep results and enter their stages.
///
///
/// # Panics
/// Panics only if the fixed inspection fixture or result differs.
///
/// ´claim:observation:inspect-library-calls-keep-results-and-enter-their-stage´
/// ´test:integration:inspect-library-calls-keep-results-and-enter-their-stage´
#[test]
fn inspect_library_calls_keep_results_and_enter_their_stage() {
    let root = fixtures::build_mode_fixture("# One\n");
    for (selector, stage) in [
        ("report", "report.collect"),
        ("coverage", "coverage.collect"),
        ("shape", "shape.collect"),
    ] {
        let run = || {
            match selector {
                "report" => serde_json::to_value(superloop_lint::report(root.path(), None, 5)),
                "coverage" => serde_json::to_value(superloop_lint::coverage(root.path(), 0)),
                _ => serde_json::to_value(superloop_lint::shape(root.path())),
            }
            .expect("serialize result")
        };
        let uncaptured = run();
        let captured = record_operation(
            superloop_lint::observation_profile(selector),
            Entry::LibraryRoot,
            |_| run(),
        );
        assert_eq!(captured.value, uncaptured);
        assert_eq!(
            captured
                .observation
                .stages
                .iter()
                .filter(|row| row.name == stage)
                .count(),
            1
        );
    }
    let plan = superloop_lint::ExecutionPlan::compile(
        root.path(),
        superloop_lint::configuration(root.path()),
    )
    .expect("plan");
    let uncaptured_sites = superloop_lint::citation_sites_with_plan(&plan);
    let captured = record_operation(
        superloop_lint::observation_profile("citation-sites"),
        Entry::LibraryRoot,
        |_| superloop_lint::citation_sites_with_plan(&plan),
    );
    assert_eq!(
        serde_json::to_value(captured.value).expect("captured"),
        serde_json::to_value(uncaptured_sites).expect("plain")
    );
    assert_eq!(
        captured
            .observation
            .stages
            .iter()
            .filter(|row| row.name == "citation-sites.collect")
            .count(),
        1
    );
}

/// Inspection CLI variants each publish one record.
///
///
/// # Panics
/// Panics only if the fixed CLI fixtures violate their output contract.
///
/// ´claim:observation:inspect-cli-variants-publish-one-record-and-their-stage´
/// ´test:integration:inspect-cli-variants-publish-one-record-and-their-stage´
#[test]
fn inspect_cli_variants_publish_one_record_and_their_stage() {
    let root = fixtures::build_mode_fixture("# One\n");
    for (selector, stage) in [
        ("citation-sites", "citation-sites.collect"),
        ("report", "report.collect"),
        ("coverage", "coverage.collect"),
        ("shape", "shape.collect"),
    ] {
        let output = fixtures::observable(root.path(), &[selector]);
        let payload = observation::final_observation(&output);
        assert_eq!(payload["operation"], selector);
        observation::stage_by_path(&payload, &[selector, stage]);
        if selector == "shape" {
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
            assert!(markdown_parses > 0, "{payload}");
        }
    }
    let refused = fixtures::observable(root.path(), &["report", "--cites", "not a label"]);
    let payload = observation::final_observation(&refused);
    assert_eq!(payload["stages"][0]["failures"]["usage"], 1);
}
