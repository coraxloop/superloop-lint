// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    ExecutionPlan, Finding, FixReport, FixWritePlan, ReportedFinding, Severity, TEST_KIND,
    TODO_KIND, attribute_profile_owners, cover, cover_todos, fix_profile, fix_todos,
    take_planned_census, take_planned_todo_census,
};
use crate::observation::{Counter, StageDescriptor, StageMode};

const TEST_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("fix.dirty-admission", StageMode::Admit),
    StageDescriptor::new("fix.test.census", StageMode::Read),
    StageDescriptor::new("fix.test.cover", StageMode::Evaluate),
    StageDescriptor::new("fix.test.sweep", StageMode::Evaluate),
    StageDescriptor::new("fix.test.original", StageMode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadOriginalAttempts,
        Counter::ReadOriginalBytes,
    ]),
    StageDescriptor::new("fix.test.verify", StageMode::Verify)
        .with_counters(&[Counter::ItemsInspected]),
    StageDescriptor::new("fix.test.mutate", StageMode::Publish),
    StageDescriptor::new("fix.test.report", StageMode::Evaluate),
];
const TEST_PREVIEW_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("fix.test.census", StageMode::Read),
    StageDescriptor::new("fix.test.cover", StageMode::Evaluate),
    StageDescriptor::new("fix.test.sweep", StageMode::Evaluate),
    StageDescriptor::new("fix.test.original", StageMode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadOriginalAttempts,
        Counter::ReadOriginalBytes,
    ]),
    StageDescriptor::new("fix.test.verify", StageMode::Verify)
        .with_counters(&[Counter::ItemsInspected]),
    StageDescriptor::new("fix.test.report", StageMode::Evaluate),
];
const TODO_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("fix.dirty-admission", StageMode::Admit),
    StageDescriptor::new("fix.todo.census", StageMode::Read),
    StageDescriptor::new("fix.todo.cover", StageMode::Evaluate),
    StageDescriptor::new("fix.todo.sweep", StageMode::Evaluate),
    StageDescriptor::new("fix.todo.original", StageMode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadOriginalAttempts,
        Counter::ReadOriginalBytes,
    ]),
    StageDescriptor::new("fix.todo.verify", StageMode::Verify)
        .with_counters(&[Counter::ItemsInspected]),
    StageDescriptor::new("fix.todo.mutate", StageMode::Publish),
    StageDescriptor::new("fix.todo.report", StageMode::Evaluate),
];
const TODO_PREVIEW_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("fix.todo.census", StageMode::Read),
    StageDescriptor::new("fix.todo.cover", StageMode::Evaluate),
    StageDescriptor::new("fix.todo.sweep", StageMode::Evaluate),
    StageDescriptor::new("fix.todo.original", StageMode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadOriginalAttempts,
        Counter::ReadOriginalBytes,
    ]),
    StageDescriptor::new("fix.todo.verify", StageMode::Verify)
        .with_counters(&[Counter::ItemsInspected]),
    StageDescriptor::new("fix.todo.report", StageMode::Evaluate),
];

pub const TEST_PREVIEW_OBSERVATION_PROFILE: crate::observation::Profile =
    crate::observation::Profile {
        selector: "fix-test-preview",
        stages: TEST_PREVIEW_STAGES,
    };
pub const TEST_WRITE_OBSERVATION_PROFILE: crate::observation::Profile =
    crate::observation::Profile {
        selector: "fix-test-write",
        stages: TEST_STAGES,
    };
pub const TODO_PREVIEW_OBSERVATION_PROFILE: crate::observation::Profile =
    crate::observation::Profile {
        selector: "fix-todo-preview",
        stages: TODO_PREVIEW_STAGES,
    };
pub const TODO_WRITE_OBSERVATION_PROFILE: crate::observation::Profile =
    crate::observation::Profile {
        selector: "fix-todo-write",
        stages: TODO_STAGES,
    };

// A missing sibling can hide a second occurrence of a Python test name.
// Check and fix need the same boundary, including the independent Rust sites.
pub(super) fn blocked_python_tests(
    sources: &[crate::plan::ProfileSource],
    workspace: &[Finding],
    reads: &[Finding],
) -> std::collections::BTreeSet<std::path::PathBuf> {
    let unknown = workspace
        .iter()
        .any(|issue| issue.severity() == crate::finding::Severity::Failure);
    let affected: std::collections::BTreeSet<_> = super::failed_sources(reads)
        .filter_map(|path| {
            sources
                .iter()
                .find(|source| crate::pattern::display_path(source.path()) == path)
                .map(crate::plan::ProfileSource::owner)
        })
        .collect();
    sources
        .iter()
        .filter(|source| {
            crate::python::is_python(source.path())
                && (unknown || affected.contains(source.owner()))
        })
        .map(|source| source.path().to_owned())
        .collect()
}

pub fn fix_with_plan(plan: &ExecutionPlan, dry_run: bool) -> FixReport {
    fix_with_write_plan(plan.fix_write(), dry_run)
}

pub fn fix_with_write_plan(plan: FixWritePlan<'_>, dry_run: bool) -> FixReport {
    let root = plan.root();
    let packages = plan.workspace().packages().to_vec();
    let mut workspace_findings = plan.guard().topology().corpus().listing_failures();
    workspace_findings.extend_from_slice(plan.workspace().findings());
    workspace_findings.extend_from_slice(&plan.profiles().failures);
    let sources = plan
        .profiles()
        .sources_for("profile.tests-conform", plan.activations());
    let (census, census_findings) = {
        let _stage = crate::observation_span!("fix.test.census").entered();
        take_planned_census(root, &sources)
    };
    let (assets, cover_findings) = {
        let _stage = crate::observation_span!("fix.test.cover").entered();
        cover(&packages, &census)
    };
    let (outcome, mut fix_findings) = {
        let _stage = crate::observation_span!("fix.test.sweep").entered();
        let mut assets = assets;
        let total = assets.len();
        let blocked = blocked_python_tests(&sources, &workspace_findings, &census_findings);
        assets.retain(|asset| !blocked.contains(asset.test().path()));
        let (mut result, diagnostics) = fix_profile(root, &assets, dry_run);
        let skipped = total - assets.len();
        result.covered += skipped;
        result.refused += skipped;
        (result, diagnostics)
    };

    let _stage = crate::observation_span!("fix.test.report").entered();

    let mut findings: Vec<Finding> = workspace_findings
        .into_iter()
        .chain(census_findings)
        .chain(cover_findings)
        .collect();

    findings.append(&mut fix_findings);
    attribute_profile_owners(&mut findings, plan.guard().topology().partition());
    super::sort_findings(&mut findings);

    let reported: Vec<ReportedFinding> = findings
        .into_iter()
        .map(|finding| {
            ReportedFinding::new(
                finding,
                false,
                &crate::repair::Context {
                    invocation: Some(crate::repair::Invocation {
                        root,
                        snapshot: plan.guard().snapshot(),
                    }),
                    producer: Some("profile.tests-conform"),
                    ..Default::default()
                },
            )
        })
        .collect();
    let failures = reported
        .iter()
        .filter(|finding| finding.severity == Severity::Failure)
        .count();

    FixReport {
        root: root.to_string_lossy().into_owned(),
        profile: TEST_KIND,
        dry_run,
        outcome,
        failures,
        findings: reported,
    }
}

pub fn fix_todo_with_plan(plan: &ExecutionPlan, dry_run: bool) -> FixReport {
    fix_todo_with_write_plan(plan.fix_write(), dry_run)
}

pub fn fix_todo_with_write_plan(plan: FixWritePlan<'_>, dry_run: bool) -> FixReport {
    let root = plan.root();
    let packages = plan.workspace().packages().to_vec();
    let mut workspace_findings = plan.guard().topology().corpus().listing_failures();
    workspace_findings.extend_from_slice(plan.workspace().findings());
    workspace_findings.extend_from_slice(&plan.profiles().failures);
    let sources = plan
        .profiles()
        .sources_for("profile.todos-conform", plan.activations());
    let (census, census_findings) = {
        let _stage = crate::observation_span!("fix.todo.census").entered();
        take_planned_todo_census(root, &sources)
    };
    let (notices, cover_findings) = {
        let _stage = crate::observation_span!("fix.todo.cover").entered();
        cover_todos(&packages, &census)
    };
    let (outcome, mut fix_findings) = {
        let _stage = crate::observation_span!("fix.todo.sweep").entered();
        fix_todos(root, &notices, dry_run)
    };

    let _stage = crate::observation_span!("fix.todo.report").entered();

    let mut findings: Vec<Finding> = workspace_findings
        .into_iter()
        .chain(census_findings)
        .chain(cover_findings)
        .collect();

    findings.append(&mut fix_findings);
    attribute_profile_owners(&mut findings, plan.guard().topology().partition());
    super::sort_findings(&mut findings);

    let reported: Vec<ReportedFinding> = findings
        .into_iter()
        .map(|finding| {
            ReportedFinding::new(
                finding,
                false,
                &crate::repair::Context {
                    invocation: Some(crate::repair::Invocation {
                        root,
                        snapshot: plan.guard().snapshot(),
                    }),
                    producer: Some("profile.todos-conform"),
                    ..Default::default()
                },
            )
        })
        .collect();
    let failures = reported
        .iter()
        .filter(|finding| finding.severity == Severity::Failure)
        .count();

    FixReport {
        root: root.to_string_lossy().into_owned(),
        profile: TODO_KIND,
        dry_run,
        outcome,
        failures,
        findings: reported,
    }
}
