// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Independent checks of the running executable reported by the CLI.

use sha2::{Digest, Sha256};

/// The lowercase SHA-256 spelling used by every byte oracle.
pub fn byte_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";

    let mut digest = String::with_capacity(64);
    for byte in Sha256::digest(bytes) {
        digest.push(char::from(HEX[usize::from(byte >> 4)]));
        digest.push(char::from(HEX[usize::from(byte & 0x0f)]));
    }
    digest
}

/// Only Linux supplies the running image through /proc/self/exe.
///
/// # Panics
/// Panics if the fixture executable cannot be read.
pub fn binary_digest(binary: &std::path::Path) -> Option<String> {
    cfg!(target_os = "linux").then(|| byte_digest(&std::fs::read(binary).expect("binary bytes")))
}

/// Check both fields, since JSON indexing alone treats a missing key as null.
///
/// # Panics
/// Panics if the record misidentifies the executable or omits either field.
pub fn assert_image(identity: &serde_json::Value, digest: Option<&str>) {
    let reason = digest.is_none().then_some("no-running-image-handle");
    assert_eq!(
        identity.get("artifact_sha256"),
        Some(&serde_json::json!(digest))
    );
    assert_eq!(
        identity.get("digest_absence"),
        Some(&serde_json::json!(reason))
    );
}
