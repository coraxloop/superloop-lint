// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Formatter observation and build-byte witnesses.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`formatter_build_report_is_stable`] | fmt | Formatter build bytes omit nested timing and preserve stamp eligibility. Repeated build reports have identical complete bytes and omit nested timers. |
//! | [`formatter_direct_and_refusal_observation`] | fmt | Direct formatting and refusals keep their results and observation classes. Direct timers remain, and a traversal refusal is classified. Direct formatter output retains timers and traversal failure is observed. |
//! | [`formatter_write_and_file_findings`] | fmt | Formatter writes and per-file findings retain counters and effects. Write work and per-file findings have the expected stages and outcomes. A write run records its write stage while per-file findings complete. |
//! | [`formatter_command_refusal_classes`] | fmt | Argument, mutation and publication failures carry their own classes. Formatter command refusals name their causes. Command-stopping formatter failures retain their origin class. |

use std::process::Command;
#[path = "support/observation.rs"]
#[allow(dead_code)]
mod observation;
use observation::{final_observation, stage_by_path};

/// Formatter build bytes omit nested timing and preserve stamp eligibility.
/// Repeated build reports have identical complete bytes and omit nested timers.
///
///
/// # Panics
/// Panics only if the fixture cannot be prepared or the formatter changes its build bytes.
///
/// ´claim:fmt:formatter-build-report-is-stable´
/// ´test:integration:formatter-build-report-is-stable´
#[test]
fn formatter_build_report_is_stable() {
    let root = tempfile::tempdir().expect("fixture root");
    let source = root.path().join("source.md");
    let unreadable = root.path().join("unreadable.md");
    let report = root.path().join("report.json");
    let stamp = root.path().join("stamp");
    std::fs::write(&source, "A paragraph that is\nhard wrapped.\n").expect("source");
    std::fs::write(&unreadable, [0xff]).expect("unreadable fixture");
    let run = || {
        let output = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
            .arg("fmt")
            .arg("--check")
            .arg(&source)
            .arg(&unreadable)
            .arg("--write-report")
            .arg(&report)
            .arg("--write-stamp")
            .arg(&stamp)
            .output()
            .expect("fmt process");
        assert_eq!(output.status.code(), Some(3), "{:?}", output.stderr);
        assert!(!stamp.exists(), "a finding cannot earn a stamp");
        let bytes = std::fs::read(&report).expect("build report");
        let value: serde_json::Value = serde_json::from_slice(&bytes).expect("report JSON");
        assert_eq!(value["files_changed"], 1);
        assert_eq!(value["files_rejected"], 1);
        assert!(value.get("elapsed_micros").is_none());
        assert!(value["changed"][0].get("elapsed_micros").is_none());
        assert!(value["rejected"][0].get("elapsed_micros").is_none());
        bytes
    };
    let first = run();
    let second = run();
    assert_eq!(first, second, "complete build report bytes");

    let clean = root.path().join("clean.md");
    std::fs::write(&clean, "Already on one line.\n").expect("clean source");
    let clean_output = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .arg("fmt")
        .arg("--check")
        .arg(&clean)
        .arg("--write-report")
        .arg(&report)
        .arg("--write-stamp")
        .arg(&stamp)
        .output()
        .expect("clean check");
    assert_eq!(clean_output.status.code(), Some(0));
    assert!(stamp.exists(), "clean check earns a stamp");
}

/// Direct formatting and refusals keep their results and observation classes.
/// Direct timers remain, and a traversal refusal is classified.
///
/// Direct formatter output retains timers and traversal failure is observed.
///
/// # Panics
/// Panics only if the fixture or command fails its declared behavior.
///
/// ´claim:fmt:formatter-direct-and-refusal-observation´
/// ´test:integration:formatter-direct-and-refusal-observation´
#[test]
fn formatter_direct_and_refusal_observation() {
    let root = tempfile::tempdir().expect("fixture root");
    let source = root.path().join("source.md");
    std::fs::write(&source, "A paragraph that is\nhard wrapped.\n").expect("source");
    let output = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .arg("fmt")
        .arg("--check")
        .arg(&source)
        .output()
        .expect("fmt");
    assert_eq!(output.status.code(), Some(3));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("direct JSON");
    assert!(report.get("elapsed_micros").is_some());
    assert!(report["changed"][0].get("elapsed_micros").is_some());
    let payload = final_observation(&output);
    let root_row = stage_by_path(&payload, &["fmt"]);
    assert_eq!(root_row["outcomes"]["completed"], 1);
    stage_by_path(&payload, &["fmt", "fmt.discover"]);
    let read = stage_by_path(&payload, &["fmt", "fmt.read"]);
    assert_eq!(read["counts"]["read_attempts"], 1);
    assert_eq!(read["counts"]["files_read"], 1);
    assert_eq!(read["counts"]["bytes_read"], 34);
    assert_eq!(read["counts"]["read_failures"], 0);
    let parsed = stage_by_path(&payload, &["fmt", "fmt.render", "fmt.parse"]);
    assert_eq!(parsed["counts"]["parse_attempts"], 1);
    assert_eq!(parsed["counts"]["parse_markdown_attempts"], 1);
    assert_eq!(parsed["counts"]["parse_failures"], 0);
    assert_eq!(parsed["counts"]["parse_markdown_failures"], 0);
    stage_by_path(&payload, &["fmt", "fmt.guard"]);
    let missing = root.path().join("missing.md");
    let refused = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .arg("fmt")
        .arg("--check")
        .arg(&missing)
        .output()
        .expect("refusal");
    assert_eq!(refused.status.code(), Some(1));
    let payload = final_observation(&refused);
    assert_eq!(stage_by_path(&payload, &["fmt"])["failures"]["reader"], 1);
    assert_eq!(
        stage_by_path(&payload, &["fmt", "fmt.discover"])["failures"]["reader"],
        1
    );
}

/// Formatter writes and per-file findings retain counters and effects.
/// Write work and per-file findings have the expected stages and outcomes.
///
/// A write run records its write stage while per-file findings complete.
///
/// # Panics
/// Panics only if the formatter changes the fixture's result or observation.
///
/// ´claim:fmt:formatter-write-and-file-findings´
/// ´test:integration:formatter-write-and-file-findings´
#[test]
fn formatter_write_and_file_findings() {
    let root = tempfile::tempdir().expect("fixture root");
    let guard = root.path().join("guard.md");
    let reflow = root.path().join("reflow.md");
    let unreadable = root.path().join("unreadable.md");
    std::fs::write(
        &guard,
        "A [the\nparser].\n\n[the parser]: https://example.com\n",
    )
    .expect("guard fixture");
    std::fs::write(&reflow, "A paragraph that is\nhard wrapped.\n").expect("reflow fixture");
    std::fs::write(&unreadable, [0xff]).expect("read fixture");
    let output = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .arg("fmt")
        .arg(root.path())
        .output()
        .expect("write run");
    assert_eq!(output.status.code(), Some(3));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("report");
    assert_eq!(report["files_changed"], 1);
    assert_eq!(report["files_rejected"], 2);
    let payload = final_observation(&output);
    assert_eq!(
        stage_by_path(&payload, &["fmt"])["outcomes"]["completed"],
        1
    );
    assert_eq!(
        stage_by_path(&payload, &["fmt", "fmt.read"])["failures"]["reader"],
        1
    );
    assert_eq!(
        stage_by_path(&payload, &["fmt", "fmt.read"])["counts"]["read_failures"],
        1
    );
    assert_eq!(
        stage_by_path(&payload, &["fmt", "fmt.guard"])["outcomes"]["completed"],
        2
    );
    assert_eq!(
        stage_by_path(&payload, &["fmt", "fmt.write"])["outcomes"]["completed"],
        1
    );
}

/// Argument, mutation and publication failures carry their own classes.
/// Formatter command refusals name their causes.
///
/// Command-stopping formatter failures retain their origin class.
///
/// # Panics
/// Panics only if the fixtures cannot be prepared or refusal classes drift.
///
/// ´claim:fmt:formatter-command-refusal-classes´
/// ´test:integration:formatter-command-refusal-classes´
#[test]
fn formatter_command_refusal_classes() {
    let root = tempfile::tempdir().expect("fixture root");
    let wrong = root.path().join("wrong.txt");
    std::fs::write(&wrong, "Text.\n").expect("wrong extension");
    let usage = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .arg("fmt")
        .arg("--check")
        .arg(&wrong)
        .output()
        .expect("usage run");
    assert_eq!(usage.status.code(), Some(1));
    let payload = final_observation(&usage);
    assert_eq!(stage_by_path(&payload, &["fmt"])["failures"]["usage"], 1);
    assert_eq!(
        stage_by_path(&payload, &["fmt", "fmt.discover"])["failures"]["usage"],
        1
    );

    let readonly = root.path().join("readonly.md");
    std::fs::write(&readonly, "A line that is\nhard wrapped.\n").expect("write fixture");
    let mut permissions = std::fs::metadata(&readonly)
        .expect("metadata")
        .permissions();
    permissions.set_readonly(true);
    std::fs::set_permissions(&readonly, permissions).expect("read-only fixture");
    let mutation = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .arg("fmt")
        .arg(&readonly)
        .output()
        .expect("mutation run");
    assert_eq!(mutation.status.code(), Some(1));
    let payload = final_observation(&mutation);
    assert_eq!(stage_by_path(&payload, &["fmt"])["failures"]["mutation"], 1);
    assert_eq!(
        stage_by_path(&payload, &["fmt", "fmt.write"])["failures"]["mutation"],
        1
    );

    let alias = root.path().join("alias.json");
    let publication = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .arg("fmt")
        .arg("--check")
        .arg(&readonly)
        .arg("--write-report")
        .arg(&alias)
        .arg("--write-stamp")
        .arg(&alias)
        .output()
        .expect("publication run");
    assert_eq!(publication.status.code(), Some(1));
    let payload = final_observation(&publication);
    assert_eq!(
        stage_by_path(&payload, &["fmt"])["failures"]["admission"],
        1
    );
    assert_eq!(
        stage_by_path(&payload, &["fmt", "publication.result"])["failures"]["admission"],
        1
    );
}
