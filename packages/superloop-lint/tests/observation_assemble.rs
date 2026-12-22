// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Assembly observation witnesses.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`verify_and_write_keep_the_same_publication`] | observation | Assembly verify and write retain bytes. |
//! | [`one_failed_write_keeps_the_other_publication`] | observation | One assembly write failure preserves the other. |

#[path = "support/observation_fixtures.rs"]
mod fixtures;
#[path = "support/observation.rs"]
#[allow(dead_code)]
mod observation;

/// Assembly verify and write retain bytes.
///
///
/// # Panics
/// Panics if the controlled fixture changes its result or record.
///
/// ´claim:observation:verify-and-write-keep-the-same-publication´
/// ´test:integration:verify-and-write-keep-the-same-publication´
#[test]
fn verify_and_write_keep_the_same_publication() {
    let root = tempfile::tempdir().expect("temporary directory");
    fixtures::spec_fixture(root.path());
    fixtures::track(root.path());

    let verify = fixtures::observable(root.path(), &["assemble"]);
    assert!(!verify.status.success());
    let verify_record = observation::final_observation(&verify);
    assert_eq!(verify_record["operation"], "assemble");
    assert_eq!(verify_record["schema"], 2);
    assert_eq!(verify_record["stages"][0]["outcomes"]["completed"], 1);
    assert!(
        observation::stage_by_path(&verify_record, &["assemble", "assemble.verify"])["invocations"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
    let markdown_parses: u64 = verify_record["stages"]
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
    assert!(markdown_parses > 0, "{verify_record}");

    let write = fixtures::observable(root.path(), &["assemble", "--write"]);
    assert!(write.status.success());
    let write_record = observation::final_observation(&write);
    assert!(
        observation::stage_by_path(&write_record, &["assemble", "assemble.write"])["invocations"]
            .as_u64()
            .unwrap_or(0)
            > 0
    );
    let target = root.path().join(fixtures::SPEC_TARGET);
    let bytes = std::fs::read(&target).expect("assembled bytes");
    assert_ne!(bytes.len(), 0);
    let second = fixtures::observable(root.path(), &["assemble", "--write"]);
    assert!(second.status.success());
    assert_eq!(std::fs::read(target).expect("repeated bytes"), bytes);
}

/// One assembly write failure preserves the other.
///
///
/// # Panics
/// Panics if the controlled partial failure changes its result or record.
///
/// ´claim:observation:one-failed-write-keeps-the-other-publication´
/// ´test:integration:one-failed-write-keeps-the-other-publication´
#[test]
fn one_failed_write_keeps_the_other_publication() {
    let root = tempfile::tempdir().expect("temporary directory");
    fixtures::spec_fixture(root.path());
    let declaration = format!(
        "namespace = \"class.linter.policy.assembly-publications\"\nversion = [1, 0, 0]\n\n[owners.PROJECTA]\ngood = {{ parts = \"{}\", target = \"{}\" }}\nbad = {{ parts = \"{}\", target = \"packages/project-b/docs/bad.md\" }}\n",
        fixtures::SPEC_PARTS,
        fixtures::SPEC_TARGET,
        fixtures::SPEC_PARTS,
    );
    fixtures::write(
        root.path(),
        ".linter/policy-assembly-publications.toml",
        &declaration,
    );
    std::fs::create_dir_all(root.path().join("packages/project-b/docs/bad.md"))
        .expect("directory in place of destination");
    fixtures::track(root.path());

    let output = fixtures::observable(root.path(), &["assemble", "--write"]);
    assert!(!output.status.success());
    let record = observation::final_observation(&output);
    let stage = observation::stage_by_path(&record, &["assemble", "assemble.write"]);
    assert_eq!(stage["outcomes"]["refused"], 1);
    assert_eq!(stage["failures"]["mutation"], 1);
    assert_eq!(record["stages"][0]["outcomes"]["completed"], 1);
    assert!(root.path().join(fixtures::SPEC_TARGET).is_file());
}
