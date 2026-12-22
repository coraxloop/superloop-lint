// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Destination adapters preserve primitive results and count completed work.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`destination_publication_preserves_changes_and_counts`] | observation | Publication keeps effects and successful destination counts. Compare unchanged, changed and mode-only publication with the original primitive. |
//! | [`destination_write_prefix_and_error_preserve_primitive_behavior`] | observation | A write prefix and later error keep primitive effects. A failed write retains its error while earlier successful calls remain counted. |
//! | [`destination_publication_error_preserves_primitive_error`] | observation | Publication errors keep primitive identity and effects. |

use superloop_file_publication::{PublicationMode, publish_file};
use superloop_lint::observation::destination;
use superloop_lint::observation::{Counter, Entry, Profile, record_operation};

const DESTINATION: Profile = Profile {
    selector: "destination-test",
    stages: destination::STAGES,
};

fn count(
    record: &superloop_lint::observation::OperationObservation,
    name: &str,
    counter: Counter,
) -> u64 {
    record
        .stages
        .iter()
        .find(|row| row.name == name)
        .and_then(|row| row.counts.get(&counter))
        .copied()
        .unwrap_or(0)
}

/// Publication keeps effects and successful destination counts.
///
/// Compare unchanged, changed and mode-only publication with the original primitive.
///
/// # Panics
/// Panics only if the fixed publication fixture loses parity or counts.
/// Publication preserves its changes and counts successful destinations.
///
/// # Panics
/// Panics only if the fixed publication fixture or count differs.
///
/// ´claim:observation:destination-publication-preserves-changes-and-counts´
/// ´test:integration:destination-publication-preserves-changes-and-counts´
#[test]
fn destination_publication_preserves_changes_and_counts() {
    let root = tempfile::tempdir().expect("root");
    let adapted = root.path().join("adapted");
    let direct = root.path().join("direct");
    let captured = record_operation(&DESTINATION, Entry::LibraryRoot, |_| {
        let mut changes = Vec::new();
        for bytes in [&b"first"[..], &b"first"[..], &b"second"[..]] {
            let actual = destination::publish_file(&adapted, bytes, PublicationMode::Public)
                .expect("adapter");
            let expected =
                publish_file(&direct, bytes, PublicationMode::Public).expect("primitive");
            assert_eq!(actual, expected);
            changes.push(actual);
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            for path in [&adapted, &direct] {
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
                    .expect("mode fixture");
            }
            let actual = destination::publish_file(&adapted, b"second", PublicationMode::Public)
                .expect("repair");
            let expected =
                publish_file(&direct, b"second", PublicationMode::Public).expect("direct repair");
            assert_eq!(actual, expected);
            assert!(!actual.bytes_changed);
            assert!(actual.mode_changed);
            let adapted_mode = std::fs::metadata(&adapted)
                .expect("adapted mode")
                .permissions()
                .mode()
                & 0o777;
            let direct_mode = std::fs::metadata(&direct)
                .expect("direct mode")
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(adapted_mode, direct_mode);
            assert_eq!(adapted_mode, 0o644);
            changes.push(actual);
        }
        assert_eq!(
            std::fs::read(&adapted).expect("adapted bytes"),
            std::fs::read(&direct).expect("direct bytes")
        );
        changes
    });
    assert!(captured.value[0].bytes_changed);
    assert!(!captured.value[1].bytes_changed);
    assert!(captured.value[2].bytes_changed);
    let name = "publication.destination.publish_file";
    assert_eq!(
        count(&captured.observation, name, Counter::DestinationsCompared),
        captured.value.len() as u64
    );
    assert_eq!(
        count(&captured.observation, name, Counter::DestinationsWritten),
        2
    );
    assert_eq!(
        count(&captured.observation, name, Counter::BytesWritten),
        11
    );
    #[cfg(unix)]
    assert_eq!(
        count(&captured.observation, name, Counter::DestinationModeRepairs),
        1
    );
}

/// A write prefix and later error keep primitive effects.
///
/// A failed write retains its error while earlier successful calls remain counted.
///
/// # Panics
/// Panics only if the fixed filesystem fixture loses parity or counts.
/// A successful write prefix and later error preserve primitive behavior.
///
/// # Panics
/// Panics only if the fixed filesystem effects or errors differ.
///
/// ´claim:observation:destination-write-prefix-and-error-preserve-primitive-behavior´
/// ´test:integration:destination-write-prefix-and-error-preserve-primitive-behavior´
#[test]
fn destination_write_prefix_and_error_preserve_primitive_behavior() {
    let root = tempfile::tempdir().expect("root");
    let first = root.path().join("first");
    let missing = root.path().join("missing").join("second");
    let direct_missing = root.path().join("other-missing").join("second");
    let captured = record_operation(&DESTINATION, Entry::LibraryRoot, |_| {
        destination::write(&first, b"hello").expect("first write");
        destination::write(&missing, b"lost").expect_err("missing parent")
    });
    let direct_error = std::fs::write(&direct_missing, b"lost").expect_err("direct missing parent");
    assert_eq!(captured.value.kind(), direct_error.kind());
    assert_eq!(captured.value.raw_os_error(), direct_error.raw_os_error());
    assert_eq!(std::fs::read(&first).expect("successful prefix"), b"hello");
    assert_eq!(missing.exists(), direct_missing.exists());
    assert_eq!(
        missing.parent().expect("adapted parent").exists(),
        direct_missing.parent().expect("direct parent").exists()
    );
    let name = "publication.destination.write";
    assert_eq!(
        count(&captured.observation, name, Counter::DestinationsWritten),
        1
    );
    assert_eq!(count(&captured.observation, name, Counter::BytesWritten), 5);
    assert_eq!(
        count(&captured.observation, name, Counter::DestinationModeRepairs),
        0
    );
}

/// Publication errors keep primitive identity and effects.
///
///
/// # Panics
/// Panics only if the directory publication fixture loses parity or counts.
/// A publication error retains the primitive error and filesystem effects.
///
/// # Panics
/// Panics only if the fixed error or filesystem effects differ.
///
/// ´claim:observation:destination-publication-error-preserves-primitive-error´
/// ´test:integration:destination-publication-error-preserves-primitive-error´
#[test]
fn destination_publication_error_preserves_primitive_error() {
    let root = tempfile::tempdir().expect("root");
    let adapted = root.path().join("adapted-directory");
    let direct = root.path().join("direct-directory");
    std::fs::create_dir(&adapted).expect("adapted directory");
    std::fs::create_dir(&direct).expect("direct directory");
    let captured = record_operation(&DESTINATION, Entry::LibraryRoot, |_| {
        destination::publish_file(&adapted, b"report", PublicationMode::Public)
            .expect_err("directory destination")
    });
    let expected = publish_file(&direct, b"report", PublicationMode::Public)
        .expect_err("direct directory destination");
    assert_eq!(captured.value.kind(), expected.kind());
    assert_eq!(captured.value.raw_os_error(), expected.raw_os_error());
    assert!(adapted.is_dir());
    assert!(direct.is_dir());
    let adapted_entries: Vec<_> = std::fs::read_dir(&adapted)
        .expect("adapted entries")
        .map(|entry| entry.expect("adapted entry").file_name())
        .collect();
    let direct_entries: Vec<_> = std::fs::read_dir(&direct)
        .expect("direct entries")
        .map(|entry| entry.expect("direct entry").file_name())
        .collect();
    assert_eq!(adapted_entries, direct_entries);
    let name = "publication.destination.publish_file";
    assert_eq!(
        count(&captured.observation, name, Counter::DestinationsCompared),
        0
    );
    assert_eq!(
        count(&captured.observation, name, Counter::DestinationsWritten),
        0
    );
    assert_eq!(count(&captured.observation, name, Counter::BytesWritten), 0);
    assert_eq!(
        count(&captured.observation, name, Counter::DestinationModeRepairs),
        0
    );
}
