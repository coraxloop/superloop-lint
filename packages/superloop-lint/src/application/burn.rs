// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    BurnReport, BurnWritePlan, ExecutionPlan, Finding, ReportedFinding, Severity,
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
    with_reads(plan, write, &mut FamilyReads::new())
}

pub type FamilyReads = std::collections::BTreeMap<String, (crate::burn::BurnCensus, Vec<Finding>)>;

pub fn with_reads(plan: BurnWritePlan<'_>, write: bool, cache: &mut FamilyReads) -> BurnReport {
    let root = plan.root();
    let mut families = Vec::new();
    let mut findings = plan.guard().topology().corpus().listing_failures();

    let inventory_available = findings.is_empty();
    let mut failures_by_policy = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for run in plan.migrations().runs() {
        if !inventory_available {
            break;
        }
        let list = run.list();
        let (taken, census_findings) = {
            let _stage = crate::observation_span!("burn.census").entered();
            crate::burn::census_in(
                root,
                plan.control().execution().workspace(),
                list,
                plan.control().topology().corpus(),
                plan.control().topology().partition().attribution(),
            )
        };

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

        judgment.retain(|finding| crate::burn::observed_path(finding, &census_findings));
        failures_by_policy.extend(
            census_findings
                .iter()
                .cloned()
                .map(|failure| ("burn", failure)),
        );
        for failure in &census_findings {
            if seen.insert(failure.to_string()) {
                findings.push(failure.clone());
            }
        }
        findings.append(&mut judgment);

        families.push(reported_burn_family(list, &taken, run.declared()));
        cache.insert(list.family().to_owned(), (taken, census_findings));
    }

    findings.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));

    let reported: Vec<ReportedFinding> = findings
        .into_iter()
        .map(|finding| {
            let snapshot = plan.control().snapshot();
            let context = crate::repair::Context {
                invocation: Some(crate::repair::Invocation { root, snapshot }),
                pair: crate::control::lowering_pair(
                    plan.control(),
                    &finding,
                    &failures_by_policy,
                    &[],
                ),
                ..Default::default()
            };
            ReportedFinding::new(finding, false, &context)
        })
        .collect();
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
