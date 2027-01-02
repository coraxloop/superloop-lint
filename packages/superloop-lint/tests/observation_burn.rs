// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Burn observation witnesses.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`verification_has_completed_work_without_lowering`] | observation | Burn verification does not lower lists. |
//! | [`write_and_refused_maintenance_preserve_effects`] | observation | Burn write and refusal retain effects. |
//! | [`failed_maintenance_publication_discloses_possible_write`] | observation | A failed JSON publication warns that its list write may have succeeded. A lost stdout result says that the list may already have moved. |
//! | [`append_reports_incomplete_observation_without_changing_lists`] | observation | Incomplete append reports evaluation failure and preserves list bytes. A malformed participating source leaves its allowance list untouched. |

#[path = "support/observation_fixtures.rs"]
mod fixtures;
#[path = "support/observation.rs"]
#[allow(dead_code)]
mod observation;

/// Burn verification does not lower lists.
///
///
/// # Panics
/// Panics if the controlled fixture changes its observation contract.
///
/// ´claim:observation:verification-has-completed-work-without-lowering´
/// ´test:integration:verification-has-completed-work-without-lowering´
#[test]
fn verification_has_completed_work_without_lowering() {
    let root = fixtures::build_mode_fixture("# One\n");
    let verify = fixtures::observable(root.path(), &["burn"]);
    let record = observation::final_observation(&verify);
    assert_eq!(record["coverage"]["profile"], "burn-verify-spans-v2");
    assert_eq!(record["operation"], "burn");
    assert_eq!(record["schema"], 2);
    assert!(verify.status.success());
    assert!(
        record["stages"]
            .as_array()
            .expect("stages")
            .iter()
            .all(|row| row["name"] != "burn.lower")
    );
    let census = observation::stage_by_path(&record, &["burn", "burn.census"]);
    assert!(census["invocations"].as_u64().unwrap_or(0) > 0);
    assert_eq!(census["outcomes"]["completed"], census["invocations"]);
}

/// Burn write and refusal retain effects.
///
///
/// # Panics
/// Panics if the controlled fixture changes its result or record.
///
/// ´claim:observation:write-and-refused-maintenance-preserve-effects´
/// ´test:integration:write-and-refused-maintenance-preserve-effects´
#[test]
fn write_and_refused_maintenance_preserve_effects() {
    let root = fixtures::build_mode_fixture("# One\n");
    let audit = fixtures::observable(root.path(), &["burn", "--audit"]);
    let audit_record = observation::final_observation(&audit);
    assert_eq!(audit_record["detail_complete"], true);
    assert_eq!(audit_record["loss"]["undeclared_stages"], 0);
    assert_eq!(audit_record["loss"]["undeclared_counters"], 0);
    let write = fixtures::observable(root.path(), &["burn", "--write"]);
    assert!(write.status.success());
    let record = observation::final_observation(&write);
    assert_eq!(record["coverage"]["profile"], "burn-write-spans-v3");
    assert_eq!(record["detail_complete"], true);
    assert_eq!(record["loss"]["undeclared_stages"], 0);
    assert_eq!(record["loss"]["undeclared_counters"], 0);
    assert!(
        observation::stage_by_path(&record, &["burn", "burn.maintenance.write"])["invocations"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );

    let refused = fixtures::observable(root.path(), &["burn", "--audit", "--owner", "UNKNOWN"]);
    let refusal = observation::final_observation(&refused);
    assert_eq!(refusal["coverage"]["profile"], "burn-maintenance-spans-v3");
    assert!(refusal["stages"].as_array().is_some_and(|stages| {
        stages
            .iter()
            .all(|stage| stage["name"] != "burn.maintenance.request")
    }));
    assert!(!refused.status.success());
    assert_eq!(refused.status.code(), Some(2));
    assert_eq!(refusal["stages"][0]["outcomes"]["refused"], 1);
    assert_eq!(refusal["stages"][0]["failures"]["usage"], 1);
    assert!(
        observation::stage_by_path(&refusal, &["burn", "burn.maintenance.audit"])["invocations"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
    assert_eq!(
        observation::stage_by_path(&refusal, &["burn", "burn.maintenance.audit"])["failures"]["usage"],
        1
    );
    assert_eq!(refused.stdout, Vec::<u8>::new());
}

/// A failed JSON publication warns that its list write may have succeeded.
///
/// A lost stdout result says that the list may already have moved.
///
/// ´claim:observation:failed-maintenance-publication-discloses-possible-write´
/// ´test:integration:failed-maintenance-publication-discloses-possible-write´
#[test]
fn failed_maintenance_publication_discloses_possible_write() {
    let root = fixtures::build_mode_fixture("# One\n");
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .env("RUST_LOG", "error")
        .current_dir(root.path())
        .args(["burn", "--write", "--root", "."])
        .stdout(fixtures::failed_writer())
        .output()
        .expect("maintenance output");
    assert_eq!(output.status.code(), Some(1));
    assert!(
        String::from_utf8_lossy(&output.stderr)
            .contains("burn did not finish; see any earlier error messages. Exit 1.")
    );
    assert!(String::from_utf8_lossy(&output.stderr).contains("list file may already have changed"));
}

/// Incomplete append reports evaluation failure and preserves list bytes.
///
/// A malformed participating source leaves its allowance list untouched.
///
/// # Panics
/// Panics if the controlled partial failure changes its result or record.
///
/// ´claim:observation:append-reports-incomplete-observation-without-changing-lists´
/// ´test:integration:append-reports-incomplete-observation-without-changing-lists´
#[test]
fn append_reports_incomplete_observation_without_changing_lists() {
    let root = fixtures::build_mode_fixture("A paragraph carries one unpaired ` delimiter.\n");
    let lists = root.path().join(".linter/lists.toml");
    let before = std::fs::read(&lists).expect("lists before append");
    let output = fixtures::observable(root.path(), &["burn", "--append"]);
    assert!(!output.status.success());
    let answer: serde_json::Value = serde_json::from_slice(&output.stdout).expect("append report");
    assert_eq!(answer["targets"][0]["coverage"], "evaluation_failed");
    assert_eq!(std::fs::read(lists).expect("lists after append"), before);
    let record = observation::final_observation(&output);
    assert_eq!(record["coverage"]["profile"], "burn-maintenance-spans-v3");
    let append = observation::stage_by_path(&record, &["burn", "burn.maintenance.append"]);
    assert_eq!(append["outcomes"]["completed"], 1);
}
