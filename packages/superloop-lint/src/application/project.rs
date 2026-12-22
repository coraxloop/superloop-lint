// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    BTreeMap, CoveredAsset, CoveredConstant, ExecutionPlan, Finding, MatrixFolder, OwnerNames,
    Path, PathBuf, ProjectReport, ProjectionOutcome, ProjectionWritePlan, ReportedFinding,
    Severity, Subscription, analyze_constants, assets_by_folder, by_source, committed_index, cover,
    fs, planned_folders, take_planned_census, take_planned_constant_census, verify_indexes,
    verify_planned_matrices, write_index, write_matrix, write_pins,
};
#[cfg(test)]
use super::{Configuration, execution_plan};
use crate::observation::{Counter, FailureClass, StageDescriptor, StageMode, add, refuse};

pub const PREVIEW_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "project-preview",
    stages: PREVIEW_STAGES,
};
pub const WRITE_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "project-write",
    stages: PROJECT_STAGES,
};
const PROJECT_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("project.census", StageMode::Read),
    StageDescriptor::new("project.admission", StageMode::Admit),
    StageDescriptor::new("project.cover", StageMode::Evaluate),
    StageDescriptor::new("project.index", StageMode::Verify),
    StageDescriptor::new("project.matrix", StageMode::Verify),
    StageDescriptor::new("project.constant", StageMode::Verify),
    StageDescriptor::new("project.index.read", StageMode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadDestinationAttempts,
        Counter::ReadDestinationBytes,
    ]),
    StageDescriptor::new("project.constant.read", StageMode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadDestinationAttempts,
        Counter::ReadDestinationBytes,
    ]),
    // Missing README files are expected while a matrix is bootstrapped; the
    // attempted acquisition still counts as a read failure.
    StageDescriptor::new("project.matrix.read", StageMode::Read).with_counters(&[
        Counter::ReadAttempts,
        Counter::FilesRead,
        Counter::BytesRead,
        Counter::ReadFailures,
        Counter::ReadDestinationAttempts,
        Counter::ReadDestinationBytes,
    ]),
    StageDescriptor::new("project.index.write", StageMode::Publish),
    StageDescriptor::new("project.matrix.write", StageMode::Publish),
    StageDescriptor::new("project.constant.write", StageMode::Publish),
];
const PREVIEW_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("project.census", StageMode::Read),
    StageDescriptor::new("project.cover", StageMode::Evaluate),
    StageDescriptor::new("project.index", StageMode::Verify),
    StageDescriptor::new("project.matrix", StageMode::Verify),
    StageDescriptor::new("project.constant", StageMode::Verify),
];

fn read_destination(path: &Path) -> std::io::Result<String> {
    add(Counter::ReadAttempts, 1);
    add(Counter::ReadDestinationAttempts, 1);
    let result = fs::read_to_string(path);
    match &result {
        Ok(text) => {
            add(Counter::FilesRead, 1);
            let bytes = u64::try_from(text.len()).unwrap_or(u64::MAX);
            add(Counter::BytesRead, bytes);
            add(Counter::ReadDestinationBytes, bytes);
        }
        Err(_) => add(Counter::ReadFailures, 1),
    }
    result
}

pub fn project_with_plan(plan: &ExecutionPlan, write: bool) -> ProjectReport {
    let writer = plan.projection_write();

    project_with_write_plan(&writer, write)
}

pub fn project_with_write_plan(plan: &ProjectionWritePlan<'_>, write: bool) -> ProjectReport {
    project_from_plan(plan, plan.names(), write)
}

#[cfg(test)]
pub fn project_with(
    root: &Path,
    names: Option<&crate::roster::OwnerNames>,
    _ignore: &[crate::universe::IgnoreRow],
    declared: Option<&crate::snapshot::Snapshot>,
    write: bool,
) -> ProjectReport {
    let snapshot = declared
        .cloned()
        .unwrap_or_else(crate::test_support::projection_snapshot);
    let configured = Configuration::Present(Box::new(snapshot));
    let plan = execution_plan(root, configured);
    let writer = plan.projection_write();

    project_from_plan(&writer, names, write)
}

pub(super) fn project_from_plan(
    plan: &ProjectionWritePlan<'_>,
    names: Option<&crate::roster::OwnerNames>,
    write: bool,
) -> ProjectReport {
    let root = plan.root();
    let packages = plan.workspace().packages().to_vec();
    let workspace_findings = plan.workspace().findings().to_vec();
    let (census, census_findings) = {
        let _stage = crate::observation_span!("project.census").entered();
        take_planned_census(root, plan.profiles().sources())
    };
    let runtime_check = if write {
        let span = crate::observation_span!("project.admission");
        let result = {
            let _stage = span.clone().entered();
            crate::output_policy::require_consistent_runtime()
        };
        if result.is_err() {
            refuse(&span, FailureClass::Reader);
        }
        result
    } else {
        Ok(())
    };
    if let Err(error) = runtime_check {
        tracing::error!(target: "superloop_lint::application", %error, "projection write refused");
        return ProjectReport {
            root: root.to_string_lossy().into_owned(),
            write,
            index: ProjectionOutcome::default(),
            matrix: ProjectionOutcome::default(),
            constant: ProjectionOutcome::default(),
            failures: 1,
            findings: workspace_findings
                .into_iter()
                .chain(census_findings)
                .map(ReportedFinding::from)
                .collect(),
        };
    }
    let (assets, cover_findings) = {
        let _stage = crate::observation_span!("project.cover").entered();
        cover(&packages, &census)
    };

    let mut findings: Vec<Finding> = workspace_findings
        .into_iter()
        .chain(census_findings)
        .chain(cover_findings)
        .collect();

    let indexes = plan
        .activations()
        .subscription(crate::subscribe::TEST_INDEXES_POLICY);
    let matrices = plan
        .activations()
        .subscription(crate::subscribe::TEST_MATRICES_POLICY);
    let pins = plan
        .activations()
        .subscription(crate::subscribe::CONSTANT_PINS_POLICY);

    let index = {
        let _stage = crate::observation_span!("project.index").entered();
        sweep_indexes(root, &assets, &indexes, write, &mut findings)
    };
    let matrix = {
        let _stage = crate::observation_span!("project.matrix").entered();
        sweep_matrices(plan, &assets, names, &matrices, write, &mut findings)
    };
    let constant = {
        let _stage = crate::observation_span!("project.constant").entered();
        sweep_constants(plan, &pins, write, &mut findings)
    };

    findings.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));

    let reported: Vec<ReportedFinding> = findings.into_iter().map(ReportedFinding::from).collect();
    let failures = reported
        .iter()
        .filter(|finding| finding.severity == Severity::Failure)
        .count();

    ProjectReport {
        root: root.to_string_lossy().into_owned(),
        write,
        index,
        matrix,
        constant,
        failures,
        findings: reported,
    }
}

pub(super) fn sweep_constants(
    plan: &ProjectionWritePlan<'_>,
    subscription: &Subscription<'_>,
    write: bool,
    findings: &mut Vec<Finding>,
) -> ProjectionOutcome {
    let root = plan.root();
    let mut outcome = ProjectionOutcome::default();
    let (census, census_findings) =
        take_planned_constant_census(root, plan.profiles().constant_sources());
    let (analysis, covered, constant_findings) = analyze_constants(&census, subscription);

    findings.extend(census_findings);

    let governed: Vec<&CoveredConstant> = covered
        .iter()
        .filter(|constant| subscription.governs(constant.path()))
        .collect();

    outcome.considered = governed.len();
    outcome.unchanged = analysis.pinned;
    outcome.rewritten = analysis.stale_pins;
    outcome.bootstrapped = analysis.missing_pins;

    if !write {
        findings.extend(constant_findings);

        return outcome;
    }

    findings.extend(constant_findings.into_iter().filter(|finding| {
        !matches!(
            finding,
            Finding::MissingConstantPin { .. } | Finding::WrongConstantPin { .. }
        )
    }));

    let mut by_source: BTreeMap<PathBuf, Vec<&CoveredConstant>> = BTreeMap::new();

    for constant in governed {
        by_source
            .entry(constant.path().to_path_buf())
            .or_default()
            .push(constant);
    }

    for (path, constants) in by_source {
        let read_result = {
            let _stage = crate::observation_span!("project.constant.read").entered();
            read_destination(&root.join(&path))
        };
        let text = match read_result {
            Ok(text) => text,
            Err(error) => {
                findings.push(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&path),
                    message: error.to_string(),
                });
                continue;
            }
        };

        let Some(rewritten) = write_pins(&text, &constants) else {
            continue;
        };

        let write_result = {
            let _stage = crate::observation_span!("project.constant.write").entered();
            crate::observation::destination::write(root.join(&path), rewritten)
        };
        if let Err(error) = write_result {
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(&path),
                message: error.to_string(),
            });
        }
    }

    outcome
}

pub(super) fn sweep_indexes(
    root: &Path,
    assets: &[CoveredAsset],
    subscription: &Subscription<'_>,
    write: bool,
    findings: &mut Vec<Finding>,
) -> ProjectionOutcome {
    let mut outcome = ProjectionOutcome::default();

    if !write {
        let (analysis, verification) = verify_indexes(root, assets, subscription);

        findings.extend(verification);
        outcome.considered = analysis.sources_covered;
        let absent_crate_roots = by_source(assets)
            .into_iter()
            .filter(|(path, _)| path.ends_with("src/lib.rs") && subscription.governs(path))
            .filter(|(path, _)| {
                read_destination(&root.join(path))
                    .is_ok_and(|text| committed_index(&text).is_none())
            })
            .count();
        outcome.unchanged = analysis.indexed - analysis.stale + absent_crate_roots;
        outcome.rewritten = analysis.stale;
        outcome.bootstrapped = analysis.unindexed - absent_crate_roots;

        return outcome;
    }

    for (path, sources) in by_source(assets) {
        if crate::python::is_python(&path) {
            continue;
        }
        if !subscription.governs(&path) {
            continue;
        }

        outcome.considered += 1;

        let read_result = {
            let _stage = crate::observation_span!("project.index.read").entered();
            read_destination(&root.join(&path))
        };
        let text = match read_result {
            Ok(text) => text,
            Err(error) => {
                findings.push(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&path),
                    message: error.to_string(),
                });
                continue;
            }
        };

        let had = committed_index(&text).is_some();

        let Some(rewritten) = write_index(&text, &sources) else {
            outcome.unchanged += 1;
            continue;
        };

        if had {
            outcome.rewritten += 1;
        } else {
            outcome.bootstrapped += 1;
        }

        let write_result = {
            let _stage = crate::observation_span!("project.index.write").entered();
            crate::observation::destination::write(root.join(&path), rewritten)
        };
        if let Err(error) = write_result {
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(&path),
                message: error.to_string(),
            });
        }
    }

    outcome
}

pub(super) fn sweep_matrices(
    plan: &ProjectionWritePlan<'_>,
    assets: &[CoveredAsset],
    names: Option<&OwnerNames>,
    subscription: &Subscription<'_>,
    write: bool,
    findings: &mut Vec<Finding>,
) -> ProjectionOutcome {
    let root = plan.root();
    let mut outcome = ProjectionOutcome::default();
    let (found, walk_findings) = planned_folders(plan.profiles().sources(), names, subscription);
    findings.extend(walk_findings);

    if !write {
        let (analysis, verification) = verify_planned_matrices(root, &found, assets);

        findings.extend(verification);
        outcome.considered = analysis.folders;
        outcome.unchanged = analysis.with_matrix - analysis.stale;
        outcome.rewritten = analysis.stale;
        outcome.bootstrapped = analysis.without_matrix;

        return outcome;
    }

    let by_folder = assets_by_folder(assets);

    for folder in &found {
        outcome.considered += 1;
        write_one_matrix(root, folder, &by_folder, &mut outcome, findings);
    }

    outcome
}

pub(super) fn write_one_matrix(
    root: &Path,
    folder: &MatrixFolder,
    by_folder: &BTreeMap<PathBuf, Vec<&CoveredAsset>>,
    outcome: &mut ProjectionOutcome,
    findings: &mut Vec<Finding>,
) {
    let readme = folder.readme();
    let existing = {
        let _stage = crate::observation_span!("project.matrix.read").entered();
        read_destination(&root.join(&readme)).ok()
    };
    let owned: Vec<&CoveredAsset> = by_folder
        .get(folder.directory())
        .map_or_else(Vec::new, Clone::clone);

    let Some(written) = write_matrix(existing.as_deref(), folder, &owned) else {
        outcome.unchanged += 1;
        return;
    };

    if existing.is_some() {
        outcome.rewritten += 1;
    } else {
        outcome.bootstrapped += 1;
    }

    let write_result = {
        let _stage = crate::observation_span!("project.matrix.write").entered();
        crate::observation::destination::write(root.join(&readme), written)
    };
    if let Err(error) = write_result {
        findings.push(Finding::TraversalFailure {
            path: crate::pattern::display_path(&readme),
            message: error.to_string(),
        });
    }
}
