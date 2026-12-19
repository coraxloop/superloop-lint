// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Destination observation at the existing filesystem primitives.

use super::{Counter, StageDescriptor as Stage, StageMode as Mode, add};
use std::io;
use std::path::Path;
use superloop_file_publication::{PublicationChange, PublicationMode};

/// Provisional destination stages for integration into command profiles.
pub const STAGES: &[Stage] = &[
    Stage::new("publication.destination.write", Mode::Publish)
        .with_counters(&[Counter::DestinationsWritten, Counter::BytesWritten]),
    Stage::new("publication.destination.publish_file", Mode::Publish).with_counters(&[
        Counter::DestinationsCompared,
        Counter::DestinationsWritten,
        Counter::BytesWritten,
        Counter::DestinationModeRepairs,
    ]),
    Stage::new("publication.stamp", Mode::Publish),
];

/// Crate publication adapter; not public API.
/// Write through the existing filesystem primitive.
/// `destinations_written` counts successful `fs::write` calls and
/// `bytes_written` counts the bytes passed to each successful call. This
/// includes staging writes, such as the control writer's staging file.
/// Neither count promises final destination persistence or atomicity.
///
/// # Errors
/// Returns the filesystem primitive's error unchanged.
#[doc(hidden)]
pub fn write<P, C>(path: P, contents: C) -> io::Result<()>
where
    P: AsRef<Path>,
    C: AsRef<[u8]>,
{
    let _stage = crate::observation_span!("publication.destination.write").entered();
    let length = u64::try_from(contents.as_ref().len()).unwrap_or(u64::MAX);
    let result = std::fs::write(path, contents);
    if result.is_ok() {
        add(Counter::DestinationsWritten, 1);
        add(Counter::BytesWritten, length);
    }
    result
}

/// Crate publication adapter; not public API.
/// Publish through the existing file publication primitive.
///
/// # Errors
/// Returns the publication primitive's error unchanged.
#[doc(hidden)]
pub fn publish_file(
    path: &Path,
    bytes: &[u8],
    mode: PublicationMode,
) -> io::Result<PublicationChange> {
    let _stage = crate::observation_span!("publication.destination.publish_file").entered();
    let result = superloop_file_publication::publish_file(path, bytes, mode);
    if let Ok(change) = &result {
        add(Counter::DestinationsCompared, 1);
        if change.bytes_changed {
            add(Counter::DestinationsWritten, 1);
            add(
                Counter::BytesWritten,
                u64::try_from(bytes.len()).unwrap_or(u64::MAX),
            );
        }
        if change.mode_changed {
            add(Counter::DestinationModeRepairs, 1);
        }
    }
    result
}
