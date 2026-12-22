// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Reader counters record each complete acquisition at its owning stage.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`reader_counts_each_acquisition`] | observation | Repeated acquisitions count separately. Two distinct source acquisitions contribute twice to the logical read count. |
//! | [`reader_counts_invalid_utf8_read_failure`] | observation | A failed read counts once. A tracked Markdown file with invalid UTF-8 is one failed logical acquisition. |
//! | [`reader_probe_reaches_selected_python`] | observation | Python readiness enters the probe stage; shared Rust facts produce one actual parse attempt or failure per source. A selected Python source runs the readiness probe before the command. Shared Rust facts parse the current source once, including a failed parse. |

#[path = "support/observation_fixtures.rs"]
mod fixture;
#[path = "support/observation.rs"]
#[allow(dead_code)]
mod observation;

/// Repeated acquisitions count separately.
///
/// Two distinct source acquisitions contribute twice to the logical read count.
///
/// # Panics
/// Panics only if the fixed corpus cannot run or its reader counts differ.
///
/// ´claim:observation:reader-counts-each-acquisition´
/// ´test:integration:reader-counts-each-acquisition´
#[test]
fn reader_counts_each_acquisition() {
    let root = fixture::build_mode_fixture("# First\n");
    fixture::write(root.path(), "adr/002-two.md", "# Second\n");
    fixture::track(root.path());
    let output = fixture::observable(root.path(), &["check"]);
    let payload = observation::final_observation(&output);
    let rows: Vec<_> = payload["stages"]
        .as_array()
        .expect("stage rows")
        .iter()
        .filter(|row| row["name"] == "labels.read")
        .collect();
    assert!(!rows.is_empty(), "{payload}");
    let total = |key: &str| {
        rows.iter()
            .map(|row| row["counts"][key].as_u64().unwrap_or(0))
            .sum::<u64>()
    };
    assert_eq!(total("read_attempts"), 2, "{payload}");
    assert_eq!(total("files_read"), 2);
    assert_eq!(total("bytes_read"), 17);
    assert_eq!(total("read_original_attempts"), 2);
    assert_eq!(total("read_original_bytes"), 17);
    let markdown: u64 = payload["stages"]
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
    assert_eq!(markdown, 2, "{payload}");
}

/// A failed read counts once.
///
/// A tracked Markdown file with invalid UTF-8 is one failed logical acquisition.
///
/// # Panics
/// Panics only if the fixed source or its read counter differs.
///
/// ´claim:observation:reader-counts-invalid-utf8-read-failure´
/// ´test:integration:reader-counts-invalid-utf8-read-failure´
#[test]
fn reader_counts_invalid_utf8_read_failure() {
    let root = fixture::build_mode_fixture("# First\n");
    std::fs::write(root.path().join("adr/001-one.md"), [0xff]).expect("invalid source");
    let output = fixture::observable(root.path(), &["check"]);
    let payload = observation::final_observation(&output);
    let failures: u64 = payload["stages"]
        .as_array()
        .expect("stage rows")
        .iter()
        .filter(|row| row["name"] == "labels.read")
        .map(|row| row["counts"]["read_failures"].as_u64().unwrap_or(0))
        .sum();
    assert_eq!(failures, 1, "{payload}");
}

/// Python readiness enters the probe stage; shared Rust facts produce one actual parse attempt or failure per source.
///
/// A selected Python source runs the readiness probe before the command.
/// Shared Rust facts parse the current source once, including a failed parse.
///
/// # Panics
/// Panics only if the fixed package or its reader probe counter differs.
///
/// ´claim:observation:reader-probe-reaches-selected-python´
/// ´test:integration:reader-probe-reaches-selected-python´
#[test]
fn reader_probe_reaches_selected_python() {
    let root = fixture::build_mode_fixture("# First\n");
    fixture::write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"packages/demo\"]\n",
    );
    fixture::write(
        root.path(),
        "packages/demo/Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    fixture::write(
        root.path(),
        "packages/demo/tests/test_one.py",
        "def test_one():\n    pass\n",
    );
    fixture::write(
        root.path(),
        "packages/demo/src/lib.rs",
        "#[test]\nfn one() {}\n",
    );
    let owners = root.path().join(".linter/owners.toml");
    let text = std::fs::read_to_string(&owners).expect("owner declaration");
    std::fs::write(&owners, text.replace("partitions = [", "partitions = [{ name = \"workspace-manifest\", owner = \"PROJECTA\", pattern = '%s\"Cargo.toml\"' }, { name = \"package-trees\", owner = \"PROJECTA\", pattern = '%s\"packages\" [ \"/\" *VCHAR ]' }, ")).expect("package partition");
    fixture::track(root.path());
    let output = fixture::observable(root.path(), &["check"]);
    let payload = observation::final_observation(&output);
    let probe = payload["stages"]
        .as_array()
        .expect("stage rows")
        .iter()
        .find(|row| row["name"] == "reader.probe")
        .expect("reader probe stage");
    assert_eq!(probe["counts"]["reader_probes"], 1, "{payload}");
    let rust_rows: Vec<_> = payload["stages"]
        .as_array()
        .expect("stage rows")
        .iter()
        .filter(|row| row["name"] == "reader.rust")
        .collect();
    let count = |key: &str| {
        rust_rows
            .iter()
            .map(|row| row["counts"][key].as_u64().unwrap_or(0))
            .sum::<u64>()
    };
    assert_eq!(count("parse_rust_attempts"), 1, "{payload}");
    assert_eq!(count("parse_attempts"), 1, "{payload}");
    assert_eq!(count("parse_rust_failures"), 0);
    fixture::write(root.path(), "packages/demo/src/lib.rs", "fn broken( {\n");
    let failed = fixture::observable(root.path(), &["check"]);
    let failed_payload = observation::final_observation(&failed);
    let failure_count = |key: &str| {
        failed_payload["stages"]
            .as_array()
            .expect("stage rows")
            .iter()
            .filter(|row| row["name"] == "reader.rust")
            .map(|row| row["counts"][key].as_u64().unwrap_or(0))
            .sum::<u64>()
    };
    assert_eq!(failure_count("parse_rust_attempts"), 1, "{failed_payload}");
    assert_eq!(failure_count("parse_attempts"), 1, "{failed_payload}");
    assert_eq!(failure_count("parse_rust_failures"), 1, "{failed_payload}");
    assert_eq!(failure_count("parse_failures"), 1, "{failed_payload}");
}
