// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Shared analysis stage declarations.

use super::{StageDescriptor as Stage, StageMode as Mode, WorkCounter as Counter};

pub const STAGES: &[Stage] = &[
    Stage::new("analysis.labels", Mode::Evaluate),
    Stage::new("labels.reach", Mode::Evaluate),
    Stage::new("labels.harvest", Mode::Evaluate),
    Stage::new("labels.resolve", Mode::Evaluate)
        .with_counters(&[Counter::ResolutionRequests, Counter::ResolutionFailures]),
    Stage::new("labels.track", Mode::Evaluate),
    Stage::new("guard.configuration", Mode::Verify),
    Stage::new("guard.dependencies.check", Mode::Verify),
    Stage::new("guard.spdx.check", Mode::Verify),
    Stage::new("guard.interchange.check", Mode::Verify),
    Stage::new("guard.names.check", Mode::Verify),
    Stage::new("guard.references.check", Mode::Verify),
];
