// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! The refused-pattern policy through the published command surface.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`refused_patterns_end_to_end`] | refused | Check reports a selected word, append records one counted allowance, and check then passes with the finding tolerated. Check and maintenance preserve typed refusal counts through the command surface. |

#[path = "support/labels.rs"]
mod labels;

use std::fs;
use std::path::Path;
use std::process::Command;

#[path = "support/git.rs"]
mod git_fixture;

fn write(root: &Path, path: &str, text: &str) {
    let target = root.join(path);
    fs::create_dir_all(target.parent().expect("fixture parent")).expect("create fixture directory");
    fs::write(target, text).expect("write fixture file");
}

fn activate(root: &Path, owners: &[&str]) {
    let policies = labels::syntax_only(
        owners,
        r#"{ owner = "DEMO", policy = "labels.refused-patterns" }"#,
    );
    write(
        root,
        ".linter/policies.toml",
        &format!("namespace = \"org.example.linter.policies\"\nversion = [1, 0, 0]\n{policies}"),
    );
}

fn fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("fixture root");
    write(root.path(), "README.md", "cargo appears in prose.\n");
    write(
        root.path(),
        ".linter/owners.toml",
        "namespace = \"org.example.linter.owners\"\nversion = [1, 0, 0]\nroot_owner = \"DEMO\"\nowners = [\"DEMO\"]\npartitions = [{ name = \"all\", owner = \"DEMO\", pattern = '*VCHAR' }]\nmay_cite = []\n",
    );
    write(
        root.path(),
        ".linter/environments.toml",
        "namespace = \"org.example.linter.environments\"\nversion = [1, 0, 0]\nreserved_kinds = []\nreserved_extensions = []\nenvironments = []\nextensions = []\n",
    );
    activate(root.path(), &["DEMO"]);
    write(
        root.path(),
        ".linter/lists.toml",
        "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n[DEMO.\"labels.mints-well-formed\"]\nallowances = []\n[DEMO.\"labels.refused-patterns\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\nversion = [1, 0, 0]\nuniverse = \"git-tracked\"\nignore = []\n",
    );
    write(
        root.path(),
        ".linter/policy-refused.toml",
        "namespace = \"class.linter.policy.labels.refused-patterns\"\nversion = [1, 0, 0]\n[set.refused.abstract]\nclasses = []\npath_roots = []\nfile_suffixes = []\nwords = [\"cargo\"]\npatterns = []\n[owners.DEMO.refused]\nuse = \"abstract\"\n",
    );
    git_fixture::track_all(root.path());
    root
}

fn run(root: &Path, args: &[&str]) -> (Option<i32>, serde_json::Value) {
    let output = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .args(args)
        .arg("--root")
        .arg(root)
        .output()
        .expect("run linter");
    let report = serde_json::from_slice(&output.stdout).expect("JSON report");
    (output.status.code(), report)
}

/// Check reports a selected word, append records one counted allowance, and check then passes with the finding tolerated.
///
/// Check and maintenance preserve typed refusal counts through the command surface.
///
/// ´claim:refused:refused-patterns-end-to-end´
/// ´test:integration:refused-patterns-end-to-end´
#[test]
#[allow(clippy::too_many_lines)]
fn refused_patterns_end_to_end() {
    let root = fixture();
    let (_, first) = run(root.path(), &["check"]);
    assert!(first.to_string().contains("refused_word"), "{first}");
    assert!(
        first["findings"][0]["repair"]["text"]
            .as_str()
            .expect("specific edit")
            .contains("replace the refused word")
    );
    assert_eq!(first["clean"], false, "{first}");
    assert_eq!(first["failures"], 1, "{first}");
    let (_, append) = run(
        root.path(),
        &[
            "burn",
            "--append",
            "--owner",
            "DEMO",
            "--policy",
            "labels.refused-patterns",
        ],
    );
    assert!(!append.is_null(), "{append}");
    let (_, second) = run(root.path(), &["check"]);
    assert_eq!(second["clean"], true);
    assert_eq!(second["findings"][0]["tolerated"], true);
    assert_eq!(second["tolerated"], 1);
    let rows = fs::read_to_string(root.path().join(".linter/lists.toml")).expect("allowance rows");
    assert!(rows.contains("finding = \"refused_word\", text = \"cargo\", maximum = 1"));
    fs::remove_file(root.path().join("README.md")).expect("hide tracked prose source");
    let (_, incomplete) = run(
        root.path(),
        &[
            "burn",
            "--write",
            "--owner",
            "DEMO",
            "--policy",
            "labels.refused-patterns",
        ],
    );
    assert_eq!(
        fs::read_to_string(root.path().join(".linter/lists.toml")).expect("preserved rows"),
        rows,
        "{incomplete}"
    );
    assert_eq!(
        incomplete["skipped_pairs"][0]["coverage"], "evaluation_failed",
        "{incomplete}"
    );
    write(
        root.path(),
        "README.md",
        "An unpaired ` leaves prose incomplete.\n",
    );
    let (_, unpaired) = run(
        root.path(),
        &[
            "burn",
            "--write",
            "--owner",
            "DEMO",
            "--policy",
            "labels.refused-patterns",
        ],
    );
    assert_eq!(
        fs::read_to_string(root.path().join(".linter/lists.toml")).expect("preserved rows"),
        rows,
        "{unpaired}"
    );
    write(root.path(), "README.md", "cargo appears in prose.\n");
    let (_, audit) = run(
        root.path(),
        &[
            "burn",
            "--audit",
            "--owner",
            "DEMO",
            "--policy",
            "labels.refused-patterns",
        ],
    );
    assert_eq!(audit["targets"][0]["unchanged_total"], 1, "{audit}");
    let (_, written) = run(
        root.path(),
        &[
            "burn",
            "--write",
            "--owner",
            "DEMO",
            "--policy",
            "labels.refused-patterns",
        ],
    );
    assert_eq!(written["converged"], true, "{written}");
    assert_eq!(
        written["before_lists_sha256"],
        written["after_lists_sha256"]
    );
    assert_eq!(
        fs::read_to_string(root.path().join(".linter/lists.toml")).expect("unchanged rows"),
        rows
    );
    write(root.path(), "README.md", "No selected words remain.\n");
    let (_, excess) = run(root.path(), &["check"]);
    assert_eq!(excess["clean"], false);
    assert!(
        excess["findings"]
            .to_string()
            .contains("unused_allowance_capacity")
    );
    let (_, lowered) = run(
        root.path(),
        &[
            "burn",
            "--write",
            "--owner",
            "DEMO",
            "--policy",
            "labels.refused-patterns",
        ],
    );
    assert_eq!(lowered["converged"], true, "{lowered}");
    assert_eq!(
        lowered["targets"][0]["removed"][0]["identity"]["text"],
        "cargo"
    );
    let (_, third) = run(root.path(), &["check"]);
    assert_eq!(third["clean"], true, "{third}");
    segmented_allowances();
    owner_and_carrier_filtering();
}

fn owner_and_carrier_filtering() {
    let root = fixture();
    let owners =
        fs::read_to_string(root.path().join(".linter/owners.toml")).expect("owner declaration");
    let owners = owners
        .replace("owners = [\"DEMO\"]", "owners = [\"DEMO\", \"OTHER\"]")
        .replace(
            "{ name = \"all\", owner = \"DEMO\", pattern = '*VCHAR' }",
            "{ name = \"declarations\", owner = \"DEMO\", pattern = '(%s\"README.md\" / %s\".linter\" [ \"/\" *VCHAR ])' }, { name = \"other\", owner = \"OTHER\", pattern = '%s\"docs\" [ \"/\" *VCHAR ]' }",
        );
    write(root.path(), ".linter/owners.toml", &owners);
    activate(root.path(), &["DEMO", "OTHER"]);
    let lists =
        fs::read_to_string(root.path().join(".linter/lists.toml")).expect("allowance lists");
    write(
        root.path(),
        ".linter/lists.toml",
        &format!("{lists}\n[OTHER.\"labels.mints-well-formed\"]\nallowances = []\n"),
    );
    write(root.path(), "docs/ignored.md", "cargo in another owner.\n");
    write(root.path(), "docs/ignored.rs", "// cargo in source.\n");
    git_fixture::track_all(root.path());
    let (_, report) = run(root.path(), &["check"]);
    assert_eq!(report["failures"], 1, "{report}");
    assert_eq!(report["findings"][0]["location"]["path"], "README.md");
}

fn segmented_allowances() {
    let root = fixture();
    for path in [
        ".linter/owners.toml",
        ".linter/policies.toml",
        ".linter/policy-refused.toml",
    ] {
        let body = fs::read_to_string(root.path().join(path)).expect("owner declaration");
        let mut changed = body.replace("DEMO", "DEMO-CONCEPT");
        if path == ".linter/owners.toml" {
            changed.push_str("export_prefix = \"EXPORTED\"\n");
        }
        write(root.path(), path, &changed);
    }
    let lists = fs::read_to_string(root.path().join(".linter/lists.toml")).expect("lists");
    write(
        root.path(),
        ".linter/lists.toml",
        &lists.replace("DEMO.", "\"DEMO-CONCEPT\"."),
    );
    let policy = fs::read_to_string(root.path().join(".linter/policy-refused.toml"))
        .expect("policy declaration");
    write(
        root.path(),
        ".linter/policy-refused.toml",
        &policy
            .replace(
                "patterns = []",
                "patterns = [{ name = \"compiler-code\", pattern = '%s\"E0\" 3DIGIT' }]",
            )
            .replace(
                "words = [\"cargo\"]",
                "words = [\"cargo\", \"release branch\"]",
            ),
    );
    write(
        root.path(),
        "README.md",
        "cargo and E0123 appear here.\n\n> release\n> branch remains.\n",
    );
    let (_, first) = run(root.path(), &["check"]);
    assert_eq!(first["failures"], 3, "{first}");
    let (_, appended) = run(
        root.path(),
        &[
            "burn",
            "--append",
            "--owner",
            "DEMO-CONCEPT",
            "--policy",
            "labels.refused-patterns",
        ],
    );
    assert_eq!(appended["failures"], 0, "{appended}");
    let rows = fs::read_to_string(root.path().join(".linter/lists.toml")).expect("typed rows");
    assert!(rows.contains("finding = \"refused_pattern\""), "{rows}");
    assert!(rows.contains("pattern = \"compiler-code\""), "{rows}");
    assert!(rows.contains("text = \"release branch\""), "{rows}");
    let (_, second) = run(root.path(), &["check"]);
    assert_eq!(second["clean"], true, "{second}");
    assert_eq!(second["tolerated"], 3, "{second}");
    write(
        root.path(),
        "README.md",
        "cargo and E0123 appear here.\n\nrelease\nbranch remains.\n",
    );
    let (_, reflowed) = run(root.path(), &["check"]);
    assert_eq!(reflowed["clean"], true, "{reflowed}");
    write(
        root.path(),
        ".linter/lists.toml",
        &rows.replace("[\"DEMO-CONCEPT\".", "[DEMO-CONCEPT."),
    );
    let (_, bare_key) = run(root.path(), &["check"]);
    assert_eq!(bare_key["clean"], true, "{bare_key}");
    write(
        root.path(),
        "README.md",
        "E0123 and release branch remain.\n",
    );
    let (_, excess) = run(root.path(), &["check"]);
    assert!(
        excess["findings"]
            .to_string()
            .contains("unused_allowance_capacity")
    );
    let allowance = excess["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|finding| finding["code"] == "unused_allowance_capacity")
        .expect("unused capacity");
    assert_eq!(allowance["location"]["path"], ".linter/lists.toml");
}
