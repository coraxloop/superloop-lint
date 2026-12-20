// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    BurnReport, BurnWritePlan, ExecutionPlan, Finding, ReportedFinding, Severity, census,
    reported_burn_family, verify,
};
use crate::observation::{StageDescriptor, StageMode, WorkCounter, add};

const STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("burn.census", StageMode::Read),
    StageDescriptor::new("burn.verify", StageMode::Verify)
        .with_counters(&[WorkCounter::ChecksRun, WorkCounter::ItemsInspected]),
    StageDescriptor::new("burn.lower", StageMode::Publish),
];
const MAINTENANCE_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("burn.census", StageMode::Read),
    StageDescriptor::new("burn.verify", StageMode::Verify)
        .with_counters(&[WorkCounter::ChecksRun, WorkCounter::ItemsInspected]),
    StageDescriptor::new("burn.maintenance.audit", StageMode::Verify),
    StageDescriptor::new("burn.maintenance.append", StageMode::Publish),
    StageDescriptor::new("burn.maintenance.write", StageMode::Publish),
];
const WRITE_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("burn.census", StageMode::Read),
    StageDescriptor::new("burn.verify", StageMode::Verify)
        .with_counters(&[WorkCounter::ChecksRun, WorkCounter::ItemsInspected]),
    StageDescriptor::new("burn.maintenance.write", StageMode::Publish),
];

pub const VERIFY_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "burn-verify",
    stages: STAGES,
};
pub const WRITE_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "burn-write",
    stages: WRITE_STAGES,
};
pub const MAINTENANCE_OBSERVATION_PROFILE: crate::observation::Profile =
    crate::observation::Profile {
        selector: "burn-maintenance",
        stages: MAINTENANCE_STAGES,
    };

pub fn burn_with_plan(plan: &ExecutionPlan, write: bool) -> BurnReport {
    burn_with_write_plan(plan.burn_write(), write)
}

pub fn burn_with_write_plan(plan: BurnWritePlan<'_>, write: bool) -> BurnReport {
    let root = plan.root();
    let mut families = Vec::new();
    let mut findings: Vec<Finding> = Vec::new();

    for run in plan.migrations().runs() {
        let list = run.list();
        let (taken, census_findings) = {
            let _stage = crate::observation_span!("burn.census").entered();
            census(
                root,
                list,
                plan.control().topology().corpus(),
                plan.control().topology().partition().attribution(),
            )
        };
        findings.extend(census_findings);

        let mut judgment = {
            let _stage = crate::observation_span!("burn.verify").entered();
            add(WorkCounter::ChecksRun, 1);
            let visits = taken.rows().len().saturating_add(run.declared().len());
            add(
                WorkCounter::ItemsInspected,
                u64::try_from(visits).unwrap_or(u64::MAX),
            );
            verify(list, &taken, run.declared())
        };

        if write {
            judgment.retain(|finding| matches!(finding, Finding::BurnListGrowth { .. }));
        }

        findings.append(&mut judgment);

        families.push(reported_burn_family(list, &taken, run.declared()));
    }

    findings.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));

    let reported: Vec<ReportedFinding> = findings.into_iter().map(ReportedFinding::from).collect();
    let failures = reported
        .iter()
        .filter(|finding| finding.severity == Severity::Failure)
        .count();

    BurnReport {
        root: root.to_string_lossy().into_owned(),
        public_pack: plan.control().snapshot().public_pack(),
        write,
        lowered: false,
        families,
        failures,
        findings: reported,
    }
}
