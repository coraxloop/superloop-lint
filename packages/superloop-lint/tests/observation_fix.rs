// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Fix command observations and unchanged filesystem effects.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`fix_preview_observes_reads_and_writes_nothing`] | observation | Fix preview reads without mutation. |
//! | [`fix_mutation_preserves_unobserved_bytes`] | observation | Observed fix mutation matches the plain sweep. An observed command writes exactly the bytes of a direct library sweep. |
//! | [`fix_dirty_admission_refuses_before_publication`] | observation | Dirty fix admission refuses before publication. |
//! | [`fix_partial_failure_keeps_earlier_write`] | observation | A later fix failure leaves an earlier successful write. A successful earlier write remains when a later tracked source is a directory. |

#[path = "support/observation_fixtures.rs"]
mod fixture;
#[allow(dead_code)]
#[path = "support/observation.rs"]
mod observation_support;

use fixture::{FIXTURE_ENVIRONMENTS, declare, observable, track, write};
use observation_support::{final_observation, stage_by_path};
use std::{fs, path::Path};
use superloop_lint::{Package, TodoCensus, cover_todos, fix_todos, scan_todos};

fn todo_fixture(root: &Path) {
    write(
        root,
        "Cargo.toml",
        "[workspace]\nmembers = [\".\"]\n\n[package]\nname = \"example-fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    );
    write(root, "src/a.rs", "// TODO: read the first flag\n");
    write(root, "src/b.rs", "// TODO: read the second flag\n");
    declare(
        root,
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\npartitions = [{ name = \"fixture\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        "policies = [{ owner = \"PROJECTA\", policy = \"labels.mints-well-formed\" }, { owner = \"PROJECTA\", policy = \"profile.todos-conform\" }]\n",
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"profile.todos-conform\"]\nallowances = []\n",
    );
    track(root);
}

fn unobserved_sweep(root: &Path) {
    let mut notices = Vec::new();
    for path in ["src/a.rs", "src/b.rs"] {
        let source = fs::read_to_string(root.join(path)).expect("original source");
        let (found, findings) = scan_todos(
            "example-fixture",
            "example-fixture",
            Path::new(path),
            &source,
        );
        assert!(findings.is_empty(), "{findings:?}");
        notices.extend(found);
    }
    let census = TodoCensus::from_notices(notices, 2);
    let (covered, findings) = cover_todos(&[Package::new("example-fixture", "")], &census);
    assert!(findings.is_empty(), "{findings:?}");
    assert_eq!(covered.len(), 2);
    let (outcome, findings) = fix_todos(root, &covered, false);
    assert!(findings.is_empty(), "{findings:?}");
    assert_eq!(outcome.files_changed, 2);
}

/// Fix preview reads without mutation.
///
///
/// # Panics
/// Panics only if the fixed fixture violates the fix command contract.
///
/// ´claim:observation:fix-preview-observes-reads-and-writes-nothing´
/// ´test:integration:fix-preview-observes-reads-and-writes-nothing´
#[test]
fn fix_preview_observes_reads_and_writes_nothing() {
    let root = tempfile::tempdir().expect("fixture root");
    todo_fixture(root.path());
    let before = fs::read(root.path().join("src/a.rs")).expect("source");
    let output = observable(root.path(), &["fix", "--profile", "todo"]);
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    assert_eq!(
        fs::read(root.path().join("src/a.rs")).expect("source"),
        before
    );
    let observation = final_observation(&output);
    assert_eq!(observation["operation"], "fix");
    let original = stage_by_path(
        &observation,
        &["fix", "fix.todo.sweep", "fix.todo.original"],
    );
    assert_eq!(original["counts"]["read_attempts"], 2);
    assert_eq!(original["counts"]["files_read"], 2);
    assert_eq!(original["counts"]["read_original_attempts"], 2);
    assert_eq!(
        original["counts"]["read_original_bytes"],
        original["counts"]["bytes_read"]
    );
    let verify = stage_by_path(&observation, &["fix", "fix.todo.sweep", "fix.todo.verify"]);
    assert_eq!(verify["counts"]["items_inspected"], 2);
    assert!(
        !observation["stages"]
            .as_array()
            .expect("stages")
            .iter()
            .any(|row| row["name"] == "fix.todo.mutate")
    );
}

/// Observed fix mutation matches the plain sweep.
///
/// An observed command writes exactly the bytes of a direct library sweep.
///
/// # Panics
/// Panics only if the fixed fixture violates the fix command contract.
///
/// ´claim:observation:fix-mutation-preserves-unobserved-bytes´
/// ´test:integration:fix-mutation-preserves-unobserved-bytes´
#[test]
fn fix_mutation_preserves_unobserved_bytes() {
    let direct = tempfile::tempdir().expect("direct root");
    let observed = tempfile::tempdir().expect("observed root");
    todo_fixture(direct.path());
    todo_fixture(observed.path());
    unobserved_sweep(direct.path());
    let output = observable(
        observed.path(),
        &["fix", "--profile", "todo", "--write", "--allow-dirty"],
    );
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    for path in ["src/a.rs", "src/b.rs"] {
        assert_eq!(
            fs::read(direct.path().join(path)).expect("direct"),
            fs::read(observed.path().join(path)).expect("observed")
        );
    }
    let observation = final_observation(&output);
    let mutate = stage_by_path(&observation, &["fix", "fix.todo.sweep", "fix.todo.mutate"]);
    assert_eq!(mutate["invocations"], 2);
}

/// Dirty fix admission refuses before publication.
///
///
/// # Panics
/// Panics only if the fixed fixture violates the fix command contract.
///
/// ´claim:observation:fix-dirty-admission-refuses-before-publication´
/// ´test:integration:fix-dirty-admission-refuses-before-publication´
#[test]
fn fix_dirty_admission_refuses_before_publication() {
    let root = tempfile::tempdir().expect("fixture root");
    todo_fixture(root.path());
    write(
        root.path(),
        "src/a.rs",
        "// TODO: preserve the unstaged edit\n",
    );
    let before = fs::read(root.path().join("src/a.rs")).expect("source");
    let output = observable(root.path(), &["fix", "--profile", "todo", "--write"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(
        fs::read(root.path().join("src/a.rs")).expect("source"),
        before
    );
    let observation = final_observation(&output);
    assert_eq!(observation["exit_code"], 1);
    assert_eq!(observation["publication"], "not-attempted");
    let root_stage = stage_by_path(&observation, &["fix"]);
    assert_eq!(root_stage["outcomes"]["refused"], 1);
    assert_eq!(root_stage["failures"]["admission"], 1);
    let admission = stage_by_path(&observation, &["fix", "fix.dirty-admission"]);
    assert_eq!(admission["outcomes"]["refused"], 1);
    assert_eq!(admission["failures"]["admission"], 1);
}

/// A later fix failure leaves an earlier successful write.
///
/// A successful earlier write remains when a later tracked source is a directory.
///
/// # Panics
/// Panics only if the fixed fixture violates the fix command contract.
///
/// ´claim:observation:fix-partial-failure-keeps-earlier-write´
/// ´test:integration:fix-partial-failure-keeps-earlier-write´
#[test]
fn fix_partial_failure_keeps_earlier_write() {
    let root = tempfile::tempdir().expect("fixture root");
    todo_fixture(root.path());
    fs::remove_file(root.path().join("src/b.rs")).expect("remove later source");
    fs::create_dir(root.path().join("src/b.rs")).expect("later path is a directory");
    let before = fs::read(root.path().join("src/a.rs")).expect("first source");
    let output = observable(
        root.path(),
        &["fix", "--profile", "todo", "--write", "--allow-dirty"],
    );
    assert_eq!(output.status.code(), Some(3), "{:?}", output.stderr);
    assert_ne!(
        fs::read(root.path().join("src/a.rs")).expect("first source"),
        before
    );
    let observation = final_observation(&output);
    assert!(
        stage_by_path(&observation, &["fix", "fix.todo.sweep", "fix.todo.mutate"])["invocations"]
            .as_u64()
            .is_some()
    );
    assert!(
        !observation["stages"]
            .as_array()
            .expect("stages")
            .iter()
            .any(|row| row["name"]
                .as_str()
                .is_some_and(|name| name.contains("rollback")))
    );
}
