// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    AssembleReport, AssembledDocument, Assembly, AssemblyWritePlan, ExecutionPlan, Finding, Path,
    ReportedFinding, Severity, part_duplicate_mints, verify_assembly, write_assembly,
};
use crate::observation::{FailureClass, StageDescriptor, StageMode, WorkCounter, add, refuse};

const STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("assemble.verify", StageMode::Verify)
        .with_counters(&[WorkCounter::ChecksRun, WorkCounter::ItemsInspected]),
    StageDescriptor::new("assemble.write", StageMode::Publish),
];

pub const VERIFY_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "assemble-verify",
    stages: STAGES,
};
pub const WRITE_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "assemble-write",
    stages: STAGES,
};

pub fn assemble_with_plan(plan: &ExecutionPlan, write: bool) -> AssembleReport {
    assemble_with_write_plan(plan.assembly_write(), write)
}

pub fn assemble_with_write_plan(plan: AssemblyWritePlan<'_>, write: bool) -> AssembleReport {
    let root = plan.root();

    let mut assemblies = Vec::new();
    let mut findings: Vec<Finding> = Vec::new();

    for run in plan.publications().runs() {
        let assembly = run.assembly();
        let (assembled, mut assembly_findings) = {
            let _stage = crate::observation_span!("assemble.verify").entered();
            add(WorkCounter::ChecksRun, 1);
            add(WorkCounter::ItemsInspected, 1);
            verify_assembly(root, assembly)
        };

        if !assembled.dormant {
            assembly_findings.extend(part_duplicate_mints(root, assembly, run.owner()));
        }

        let fresh =
            !assembled.draft && assembled.text.is_some() && !assembly_findings.iter().any(is_stale);

        if write && assembled.draft && assembled.text.is_some() {
            assembly_findings.push(Finding::DraftAssemblyWrite {
                target: crate::pattern::display_path(assembly.target()),
                parts: crate::pattern::display_path(assembly.parts()),
                manifest: crate::pattern::display_path(assembly.manifest()),
            });
        }

        let written = write && !assembled.draft && !fresh && {
            let stage = crate::observation_span!("assemble.write").entered();
            let (written, failed) = write_one(
                root,
                assembly,
                assembled.text.as_deref(),
                &mut assembly_findings,
            );
            if failed {
                refuse(&stage, FailureClass::Mutation);
            }
            written
        };

        assemblies.push(AssembledDocument {
            parts: crate::pattern::display_path(assembly.parts()),
            manifest: crate::pattern::display_path(assembly.manifest()),
            target: crate::pattern::display_path(assembly.target()),
            dormant: assembled.dormant,
            draft: assembled.draft,
            assembled: assembled.parts,
            bytes: assembled.text.as_ref().map(String::len),
            fresh,
            written,
        });

        findings.extend(assembly_findings);
    }

    findings.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));

    let reported: Vec<ReportedFinding> = findings.into_iter().map(ReportedFinding::from).collect();
    let failures = reported
        .iter()
        .filter(|finding| finding.severity == Severity::Failure)
        .count();

    AssembleReport {
        root: root.to_string_lossy().into_owned(),
        write,
        assemblies,
        failures,
        findings: reported,
    }
}

const fn is_stale(finding: &Finding) -> bool {
    matches!(finding, Finding::StaleAssembly { .. })
}

pub(super) fn write_one(
    root: &Path,
    assembly: &Assembly,
    text: Option<&str>,
    findings: &mut Vec<Finding>,
) -> (bool, bool) {
    let Some(text) = text else {
        return (false, false);
    };

    match write_assembly(root, assembly, text) {
        Ok(()) => {
            findings.retain(|finding| !is_stale(finding));

            (true, false)
        }
        Err(message) => {
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(assembly.target()),
                message,
            });

            (false, true)
        }
    }
}
