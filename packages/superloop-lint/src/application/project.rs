// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    BTreeMap, CoveredAsset, CoveredConstant, ExecutionPlan, Finding, MatrixFolder, OwnerNames,
    Path, PathBuf, ProjectReport, ProjectionOutcome, ProjectionWritePlan, ReportedFinding,
    Severity, Subscription, assets_by_folder, by_source, committed_index, cover, planned_folders,
    take_planned_census, take_planned_constant_census, verify_indexes, verify_planned_matrices,
    write_index, write_matrix, write_pins,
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

fn read_destination(root: &Path, path: &Path) -> std::io::Result<String> {
    add(Counter::ReadAttempts, 1);
    add(Counter::ReadDestinationAttempts, 1);
    let result = crate::observation::destination::read_text(root, path);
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

fn name_skipped_matrix(findings: &mut [Finding], folder: &MatrixFolder, write: bool) {
    use std::fmt::Write as _;
    for finding in findings {
        let (Finding::TraversalFailure { path, message }
        | Finding::SourceParseFailure { path, message }) = finding
        else {
            continue;
        };
        if crate::pattern::BytePath::decode(path)
            .ok()
            .and_then(|bytes| crate::pattern::native_path(&bytes))
            .is_some_and(|source| {
                source == folder.directory() || source.parent() == Some(folder.directory())
            })
        {
            let outcome = if write {
                "left unchanged"
            } else {
                "not checked"
            };
            let readme = crate::pattern::display_path(&folder.readme());

            if !message.ends_with(['.', '?', '!']) {
                message.push('.');
            }
            let _written = write!(message, " The matrix in {readme} was {outcome}.");
            break;
        }
    }
}

fn refused_projection(root: &Path, findings: Vec<Finding>) -> ProjectReport {
    ProjectReport {
        root: root.to_string_lossy().into_owned(),
        write: true,
        index: ProjectionOutcome::default(),
        matrix: ProjectionOutcome::default(),
        constant: ProjectionOutcome::default(),
        failures: 1,
        findings: findings.into_iter().map(ReportedFinding::from).collect(),
    }
}

fn admit_projection(write: bool) -> std::io::Result<()> {
    if write {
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
    }
}

// Keep every input to the destination. A source defect belongs to the
// test profile of the file that contains the function.
fn projection_inputs(
    plan: &ProjectionWritePlan<'_>,
    census: &crate::census::Census,
) -> (Vec<CoveredAsset>, Vec<Finding>, BTreeMap<PathBuf, usize>) {
    let (assets, mut cover_findings) = {
        let _stage = crate::observation_span!("project.cover").entered();
        cover(plan.workspace().packages(), census)
    };

    let omissions = crate::matrix::omissions(&cover_findings);
    let tests = plan.activations().subscription("profile.tests-conform");
    cover_findings.retain(|finding| {
        finding
            .primary_location()
            .is_none_or(|location| tests.governs(location.path()))
    });
    super::attribute_profile_owners(&mut cover_findings, plan.guard().topology().partition());

    (assets, cover_findings, omissions)
}

pub(super) fn project_from_plan(
    plan: &ProjectionWritePlan<'_>,
    names: Option<&crate::roster::OwnerNames>,
    write: bool,
) -> ProjectReport {
    let root = plan.root();
    let mut workspace_findings = plan.guard().topology().corpus().listing_failures();
    workspace_findings.extend_from_slice(plan.workspace().findings());
    workspace_findings.extend_from_slice(&plan.profiles().failures);
    let (census, census_findings) = {
        let _stage = crate::observation_span!("project.census").entered();
        take_planned_census(root, plan.profiles().sources())
    };
    if let Err(error) = admit_projection(write) {
        tracing::error!(target: "superloop_lint::application", %error, "projection write refused");
        return refused_projection(
            root,
            workspace_findings
                .into_iter()
                .chain(census_findings)
                .collect(),
        );
    }
    let (assets, cover_findings, omissions) = projection_inputs(plan, &census);
    let mut incomplete = super::incomplete_folders(&census_findings);
    incomplete.extend(super::incomplete_folders(&plan.profiles().failures));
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
    let constant = {
        let _stage = crate::observation_span!("project.constant").entered();
        sweep_constants(plan, &pins, write, &mut findings)
    };

    let matrix = {
        let _stage = crate::observation_span!("project.matrix").entered();
        sweep_matrices(
            plan,
            (&assets, &omissions),
            names,
            &matrices,
            &incomplete,
            write,
            &mut findings,
        )
    };
    super::sort_findings(&mut findings);
    let review_projection = findings.iter().any(needs_review);
    let configuration_blocked = !write && !super::verify_write_guard(plan.guard()).1.is_empty();
    let reported: Vec<ReportedFinding> = findings
        .into_iter()
        .map(|finding| {
            let writable = !write
                && projection_writable(&finding, root, &indexes, &matrices, &pins, &incomplete);
            ReportedFinding::new(
                finding,
                false,
                &crate::repair::Context {
                    invocation: Some(crate::repair::Invocation {
                        root,
                        snapshot: plan.guard().snapshot(),
                    }),
                    writable,
                    configuration_blocked,
                    projection: crate::repair::Projection::admission(review_projection),
                    ..Default::default()
                },
            )
        })
        .collect();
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

pub(super) const fn needs_review(finding: &Finding) -> bool {
    matches!(
        finding,
        Finding::WrongConstantPin { .. }
            | Finding::WrongMatrixLevel { .. }
            | Finding::DanglingGeneratedCitation { .. }
    )
}

pub(super) fn projection_writable(
    finding: &Finding,
    root: &Path,
    indexes: &Subscription<'_>,
    matrices: &Subscription<'_>,
    pins: &Subscription<'_>,
    incomplete: &std::collections::BTreeSet<PathBuf>,
) -> bool {
    match finding {
        Finding::StaleFolderMatrix { path, .. } | Finding::WrongMatrixLevel { path, .. } => {
            crate::pattern::BytePath::decode(path)
                .ok()
                .and_then(|bytes| crate::pattern::native_path(&bytes))
                .is_some_and(|path| {
                    matrices.governs(&path) && !incomplete.contains(path.parent().unwrap_or(root))
                })
        }
        Finding::StaleTestIndex { path, .. } => crate::pattern::BytePath::decode(path)
            .ok()
            .and_then(|bytes| crate::pattern::native_path(&bytes))
            .is_some_and(|path| indexes.governs(&path)),
        Finding::MissingConstantPin { location, .. }
        | Finding::WrongConstantPin { location, .. } => pins.governs(location.path()),
        Finding::DanglingGeneratedCitation { location, .. } => {
            indexes.governs(location.path()) || matrices.governs(location.path())
        }
        _ => true,
    }
}

fn pin_counts(findings: &[Finding]) -> BTreeMap<PathBuf, (usize, usize)> {
    let mut edits = BTreeMap::<PathBuf, (usize, usize)>::new();
    for finding in findings {
        match finding {
            Finding::MissingConstantPin { location, .. } => {
                edits.entry(location.path().to_owned()).or_default().0 += 1;
            }
            Finding::WrongConstantPin { location, .. } => {
                edits.entry(location.path().to_owned()).or_default().1 += 1;
            }
            _ => {}
        }
    }
    edits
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
    let profile = plan.activations().subscription("profile.constants-conform");
    let (analysis, covered, constant_findings) =
        crate::constant::analyze_constants(&census, &profile, subscription);

    for failure in census_findings {
        if !findings.contains(&failure) {
            findings.push(failure);
        }
    }

    let governed: Vec<&CoveredConstant> = covered
        .iter()
        .filter(|constant| subscription.governs(constant.path()))
        .collect();

    outcome.considered = governed.len();
    outcome.unchanged = analysis.pinned;
    if !write {
        outcome.rewritten = analysis.stale_pins;
        outcome.bootstrapped = analysis.missing_pins;

        findings.extend(constant_findings);

        return outcome;
    }

    let mut edits = pin_counts(&constant_findings);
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
            read_destination(root, &root.join(&path))
        };
        let text = match read_result {
            Ok(text) => text,
            Err(error) => {
                findings.push(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&path),
                    message: error.to_string(),
                });
                edits.remove(&path);
                continue;
            }
        };

        let Some(rewritten) = write_pins(&text, &constants) else {
            edits.remove(&path);
            continue;
        };

        let write_result = {
            let _stage = crate::observation_span!("project.constant.write").entered();
            crate::observation::destination::write_project(
                root,
                &root.join(&path),
                Some(&text),
                &rewritten,
            )
        };
        if let Err(error) = write_result {
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(&path),
                message: error.to_string(),
            });
            edits.remove(&path);
        }
    }

    // Count only pins the reader can verify, even when a file changed.
    let (published, failures) =
        take_planned_constant_census(root, plan.profiles().constant_sources());
    for failure in failures {
        if !findings.contains(&failure) {
            edits.clear();
            findings.push(failure);
        }
    }
    let (_, _, remaining) = crate::constant::analyze_constants(&published, &profile, subscription);
    let outstanding = pin_counts(&remaining);
    findings.extend(remaining);
    for (path, (missing, stale)) in edits {
        let (absent, wrong) = outstanding.get(&path).copied().unwrap_or_default();
        outcome.bootstrapped += missing.saturating_sub(absent);
        outcome.rewritten += stale.saturating_sub(wrong);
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
                read_destination(root, &root.join(path))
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
            read_destination(root, &root.join(&path))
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

        let write_result = {
            let _stage = crate::observation_span!("project.index.write").entered();
            crate::observation::destination::write_project(
                root,
                &root.join(&path),
                Some(&text),
                &rewritten,
            )
        };
        if let Err(error) = write_result {
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(&path),
                message: error.to_string(),
            });
        } else if had {
            outcome.rewritten += 1;
        } else {
            outcome.bootstrapped += 1;
        }
    }

    outcome
}

pub(super) fn sweep_matrices(
    plan: &ProjectionWritePlan<'_>,
    inputs: (&[CoveredAsset], &BTreeMap<PathBuf, usize>),
    names: Option<&OwnerNames>,
    subscription: &Subscription<'_>,
    incomplete: &std::collections::BTreeSet<PathBuf>,
    write: bool,
    findings: &mut Vec<Finding>,
) -> ProjectionOutcome {
    let root = plan.root();
    let mut outcome = ProjectionOutcome::default();
    let (mut found, walk_findings) =
        planned_folders(plan.profiles().sources(), names, subscription);
    findings.extend(walk_findings);
    let (assets, omissions) = inputs;
    for folder in &mut found {
        folder.set_omissions(omissions);
    }

    super::sort_findings(findings);
    found.retain(|folder| {
        if !incomplete.contains(folder.directory()) {
            return true;
        }
        name_skipped_matrix(findings, folder, write);
        false
    });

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
        let path = root.join(&readme);
        match read_destination(root, &path) {
            Ok(text) => Some(text),
            Err(error) if crate::observation::destination::absent(&path, &error) => None,
            Err(error) => {
                findings.push(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&readme),
                    message: if error.kind() == std::io::ErrorKind::NotFound && path.is_symlink() {
                        format!("README link target is missing ({error})")
                    } else {
                        error.to_string()
                    },
                });
                return;
            }
        }
    };
    let owned: Vec<&CoveredAsset> = by_folder
        .get(folder.directory())
        .map_or_else(Vec::new, Clone::clone);

    let Some(written) = write_matrix(existing.as_deref(), folder, &owned) else {
        outcome.unchanged += 1;
        return;
    };

    let write_result = {
        let _stage = crate::observation_span!("project.matrix.write").entered();
        crate::observation::destination::write_project(
            root,
            &root.join(&readme),
            existing.as_deref(),
            &written,
        )
    };
    if let Err(error) = write_result {
        findings.push(Finding::TraversalFailure {
            path: crate::pattern::display_path(&readme),
            message: error.to_string(),
        });
    } else if existing.is_some() {
        outcome.rewritten += 1;
    } else {
        outcome.bootstrapped += 1;
    }
}
