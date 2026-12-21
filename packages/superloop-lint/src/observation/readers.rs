// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Shared reader stage declarations.

use super::{StageDescriptor as Stage, StageMode as Mode, WorkCounter as Counter};

pub const STAGES: &[Stage] = &[
    Stage::new("configuration.load", Mode::Read),
    Stage::new("plan.compile", Mode::Evaluate),
    Stage::new("reader.manifest", Mode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadConfigurationAttempts,
        Counter::ReadConfigurationBytes,
        Counter::ParseAttempts,
        Counter::ParseFailures,
        Counter::ParseTomlAttempts,
        Counter::ParseTomlFailures,
    ]),
    Stage::new("reader.python", Mode::Read).with_counters(&[
        Counter::ReaderLaunchAttempts,
        Counter::ReaderLaunches,
        Counter::ParseAttempts,
        Counter::ParseFailures,
        Counter::ParsePythonAttempts,
        Counter::ParsePythonFailures,
    ]),
    Stage::new("reader.probe", Mode::Read).with_counters(&[
        Counter::ReaderLaunchAttempts,
        Counter::ReaderLaunches,
        Counter::ReaderProbes,
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadOriginalAttempts,
        Counter::ReadOriginalBytes,
    ]),
    Stage::new("reader.markdown", Mode::Read).with_counters(&[
        Counter::ParseAttempts,
        Counter::ParseFailures,
        Counter::ParseMarkdownAttempts,
        Counter::ParseMarkdownFailures,
    ]),
    Stage::new("reader.rust", Mode::Read).with_counters(&[
        Counter::ParseAttempts,
        Counter::ParseFailures,
        Counter::ParseRustAttempts,
        Counter::ParseRustFailures,
    ]),
    Stage::new("reader.toml", Mode::Read).with_counters(&[
        Counter::ParseAttempts,
        Counter::ParseFailures,
        Counter::ParseTomlAttempts,
        Counter::ParseTomlFailures,
    ]),
    Stage::new("reader.prepare", Mode::Read),
    Stage::new("labels.read", Mode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadOriginalAttempts,
        Counter::ReadOriginalBytes,
    ]),
];
