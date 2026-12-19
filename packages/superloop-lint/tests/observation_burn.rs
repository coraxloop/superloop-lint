// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Burn observation witnesses.

#[path = "support/observation_fixtures.rs"]
mod fixtures;
#[path = "support/observation.rs"]
#[allow(dead_code)]
mod observation;

/// Burn verification enters its declared stages without lowering.
///
/// # Panics
/// Panics if the controlled fixture changes its observation contract.
/// ´test:integration:verification-has-completed-work-without-lowering´
#[test]
fn verification_has_completed_work_without_lowering() {
    let root = fixtures::build_mode_fixture("# One\n");
    let verify = fixtures::observable(root.path(), &["burn"]);
    let record = observation::final_observation(&verify);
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

/// Burn writes and maintenance refusals retain their effects.
///
/// # Panics
/// Panics if the controlled fixture changes its result or record.
/// ´test:integration:write-and-refused-maintenance-preserve-effects´
#[test]
fn write_and_refused_maintenance_preserve_effects() {
    let root = fixtures::build_mode_fixture("# One\n");
    let write = fixtures::observable(root.path(), &["burn", "--write"]);
    assert!(write.status.success());
    let record = observation::final_observation(&write);
    assert!(
        observation::stage_by_path(&record, &["burn", "burn.lower"])["invocations"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );

    let response = root.path().join("response.json");
    std::fs::write(&response, b"existing response").expect("seed response");
    let refused = fixtures::observable_with_input(
        root.path(),
        &["burn", "--audit", "--output", "response.json"],
        b"{}",
    );
    let refusal = observation::final_observation(&refused);
    assert!(!refused.status.success());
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
    assert_eq!(
        std::fs::read(response).expect("response"),
        b"existing response"
    );
    assert_eq!(refused.stdout, Vec::<u8>::new());
}

/// A failed receipt can follow a committed list write.
///
/// # Panics
/// Panics if the controlled partial failure changes its result or record.
/// ´test:integration:append-receipt-failure-reports-the-partial-list-write´
#[test]
fn append_receipt_failure_reports_the_partial_list_write() {
    let root = fixtures::build_mode_fixture("A paragraph carries one unpaired ` delimiter.\n");
    let audit = br#"{"schema":1,"operation":"audit","targets":[{"owner":"PROJECTA","policy":"labels.mints-well-formed","syntax":"fingerprint","rows":[],"authority":{"authorized_by":"the owner","ruling":"a ruling","reason":"a reason"}}]}"#;
    let audited = fixtures::observable_with_input(
        root.path(),
        &["burn", "--audit", "--output", "audit.json"],
        audit,
    );
    let answer: serde_json::Value =
        serde_json::from_slice(&audited.stdout).expect("audit response");
    let fingerprint = answer["targets"][0]["growth"][0]["identity"]["fingerprint"]
        .as_str()
        .expect("growth fingerprint");
    let request = format!(
        "{{\"schema\":1,\"operation\":\"append\",\"targets\":[{{\"owner\":\"PROJECTA\",\"policy\":\"labels.mints-well-formed\",\"syntax\":\"fingerprint\",\"rows\":[{{\"fingerprint\":\"{fingerprint}\",\"maximum\":1}}],\"authority\":{{\"authorized_by\":\"the owner\",\"ruling\":\"a ruling\",\"reason\":\"a reason\"}}}}]}}"
    );
    let lists = root.path().join(".linter/lists.toml");
    let before = std::fs::read(&lists).expect("lists before append");
    std::fs::create_dir(root.path().join("response.json")).expect("blocked response path");
    let output = fixtures::observable_with_input(
        root.path(),
        &["burn", "--append", "--output", "response.json"],
        request.as_bytes(),
    );
    assert!(!output.status.success());
    assert_eq!(output.stdout, Vec::<u8>::new());
    assert_ne!(std::fs::read(lists).expect("lists after append"), before);
    let record = observation::final_observation(&output);
    let append = observation::stage_by_path(&record, &["burn", "burn.maintenance.append"]);
    assert_eq!(append["outcomes"]["refused"], 1);
    assert_eq!(append["failures"]["mutation"], 1);
}
