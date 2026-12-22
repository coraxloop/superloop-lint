// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Command-root observation witnesses.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`prepared_check_keeps_observation_out_of_results`] | integration | Capturing a prepared check preserves its complete library report and the CLI publishes a separate observation. Capturing a prepared check preserves its complete library report and the CLI still publishes a separate observation. A prepared check has the same result with and without observation capture. |
//! | [`every_admitted_selector_emits_one_root`] | integration | Every admitted selector freezes one schema-2 root, including refusals. |

#[path = "support/observation_fixtures.rs"]
mod fixtures;
#[allow(dead_code)]
#[path = "support/observation.rs"]
mod observation;

use std::process::Command;
use superloop_lint::observation::{Entry, record_operation};

/// Capturing a prepared check preserves its complete library report and the CLI publishes a separate observation.
/// Capturing a prepared check preserves its complete library report and the CLI still publishes a separate observation.
///
/// A prepared check has the same result with and without observation capture.
///
/// # Panics
/// Panics only if the fixed fixture cannot compile or its report changes.
///
/// ´claim:integration:prepared-check-keeps-observation-out-of-results´
/// ´test:integration:prepared-check-keeps-observation-out-of-results´
#[test]
fn prepared_check_keeps_observation_out_of_results() {
    let root = fixtures::build_mode_fixture("# One\n");
    let plan = superloop_lint::ExecutionPlan::compile(
        root.path(),
        superloop_lint::configuration(root.path()),
    )
    .expect("plan");
    let unobserved_report = superloop_lint::check_with_plan(&plan);
    let captured = record_operation(
        superloop_lint::observation_profile("check"),
        Entry::LibraryRoot,
        |_| superloop_lint::check_with_plan(&plan),
    );
    assert_eq!(
        serde_json::to_value(unobserved_report).expect("plain report"),
        serde_json::to_value(captured.value).expect("captured report"),
    );
    let output = fixtures::observable(root.path(), &["check"]);
    let payload = observation::final_observation(&output);
    assert_eq!(payload["operation"], "check");
}

/// Every admitted selector freezes one schema-2 root, including refusals.
///
/// # Panics
/// Panics only if the fixed subprocess table violates the observation contract.
///
/// ´claim:integration:every-admitted-selector-emits-one-root´
/// ´test:integration:every-admitted-selector-emits-one-root´
#[test]
fn every_admitted_selector_emits_one_root() {
    let root = tempfile::tempdir().expect("fixture root");
    let markdown = root.path().join("source.md");
    std::fs::write(&markdown, "# Title\n").expect("markdown fixture");
    let out = root.path().join("out.json");
    let cases: &[(&str, &str, &[&str])] = &[
        ("check", "check", &["check"]),
        ("project-preview", "project", &["project"]),
        ("project-write", "project", &["project", "--write"]),
        ("fix-test-preview", "fix", &["fix", "--profile", "test"]),
        (
            "fix-test-write",
            "fix",
            &["fix", "--profile", "test", "--write"],
        ),
        ("fix-todo-preview", "fix", &["fix", "--profile", "todo"]),
        (
            "fix-todo-write",
            "fix",
            &["fix", "--profile", "todo", "--write"],
        ),
        ("assemble-verify", "assemble", &["assemble"]),
        ("assemble-write", "assemble", &["assemble", "--write"]),
        ("burn-verify", "burn", &["burn"]),
        ("burn-write", "burn", &["burn", "--write"]),
        ("report", "report", &["report"]),
        ("coverage", "coverage", &["coverage"]),
        ("shape", "shape", &["shape"]),
        ("citation-sites", "citation-sites", &["citation-sites"]),
    ];
    for (selector, operation, args) in cases {
        let output = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
            .args(*args)
            .arg("--root")
            .arg(root.path())
            .output()
            .expect("command");
        assert_eq!(
            output.status.code(),
            Some(1),
            "{selector}: {:?}",
            output.stderr
        );
        check_record(&output, operation, selector, false);
    }
    for (selector, args) in [
        (
            "fmt-check",
            vec!["fmt", "--check", markdown.to_str().expect("path")],
        ),
        ("fmt-write", vec!["fmt", markdown.to_str().expect("path")]),
        (
            "export",
            vec![
                "export",
                "--owner",
                "TEST",
                "--out",
                out.to_str().expect("path"),
                "--root",
                root.path().to_str().expect("root"),
            ],
        ),
        (
            "census",
            vec![
                "census",
                "--declared",
                "absent",
                "--excluded",
                "absent",
                "--pattern",
                "x",
                "--root",
                root.path().to_str().expect("root"),
            ],
        ),
        (
            "burn-maintenance",
            vec![
                "burn",
                "--audit",
                "--root",
                root.path().to_str().expect("root"),
            ],
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
            .args(args)
            .output()
            .expect("command");
        let operation = selector.split('-').next().unwrap_or(selector);
        check_record(&output, operation, selector, selector.starts_with("fmt-"));
    }
}

fn check_record(output: &std::process::Output, operation: &str, selector: &str, publishes: bool) {
    let records: Vec<serde_json::Value> = output
        .stderr
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).expect("JSON stderr"))
        .collect();
    let observations: Vec<_> = records
        .iter()
        .filter(|record| record["kind"] == "observation")
        .collect();
    assert_eq!(observations.len(), 1, "{selector}: {:?}", output.stderr);
    assert_eq!(
        records.last(),
        Some(observations[0]),
        "{selector} final record"
    );
    let payload = &observations[0]["fields"]["observation"];
    assert_eq!(payload["schema"], 2, "{selector}");
    assert_eq!(payload["operation"], operation, "{selector}");
    assert_eq!(
        payload["coverage"]["profile"],
        format!(
            "{selector}-spans-v{}",
            if matches!(selector, "burn-maintenance" | "burn-write") {
                3
            } else {
                2
            }
        )
    );
    assert_eq!(payload["output"], "direct", "{selector}");
    assert_eq!(payload["stages"][0]["name"], operation);
    let result_rows: Vec<_> = payload["stages"]
        .as_array()
        .expect("stage rows")
        .iter()
        .filter(|row| row["name"] == "publication.result")
        .collect();
    assert!(result_rows.len() <= 1, "{selector}: duplicate result stage");
    if publishes {
        assert_eq!(result_rows.len(), 1, "{selector}: missing result stage");
    }
    if let Some(row) = result_rows.first() {
        assert_eq!(row["parent"], 0, "{selector}: nested result stage");
    }
}
