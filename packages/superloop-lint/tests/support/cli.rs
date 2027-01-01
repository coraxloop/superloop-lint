// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Start the CLI with its default diagnostics unless a test selects a filter.

use std::process::Command;

/// Use this to start the linter because the caller's `RUST_LOG` changes which
/// diagnostics it writes. Tests that need a filter set `RUST_LOG` on the
/// returned command.
pub fn linter() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_superloop-lint"));
    command.env_remove("RUST_LOG");
    command
}
