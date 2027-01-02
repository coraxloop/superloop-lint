// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Application orchestration behind the stable report protocol.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`two_policies_on_one_empty_owner_make_one_advisory`] |  | An owner with no files gets one advisory naming each of its policies once, however many families are active; an owner with files gets none. |
//! | [`unused_capacity_location_selects_exact_row`] | report | Capacity points at the exact owner and subject row even when hand spacing differs. |
//! | [`prepared_test_facts_track_current_bytes`] | application | Serial and parallel reads agree on test order, failures and macro counts across 34 Rust files with 600 nested parentheses each. Unchanged bytes reuse one Rust parse and changed bytes replace it. |
//! | [`foreign_selection_failure_blocks_label_comparison`] |  | The definition owner depends on the completeness of foreign consumers. |
//! | [`notice_read_survives_a_later_success`] |  | The graph retains the failure when the notice pass alone loses its source. |
//! | [`a_matrix_keeps_tests_outside_the_profile`] | report | The matrix owner can publish a test whose source owner leaves test checks off. |
//! | [`the_table_owner_answers_for_missing_rows`] | report | Only the table owner can supply a missing row, even when the heading belongs to a different owner. |
//! | [`a_source_can_subscribe_without_its_package`] | report | Moving a test source across the partition changes who checks and repairs it while the manifest stays put. |
//! | [`declared_package_owners_select_profiles_and_cited_pairs`] | report | Manifest owners supply citation prerequisites. File owners select the profiles and appear in repair findings. |
//! | [`missing_cited_pairs_name_the_declared_root`] | report | Missing prerequisites retain the declared root and citing owner names. |
//! | [`a_finding_in_a_file_named_with_a_percent_is_attributed_to_its_pair`] | report | A near miss in a file whose name contains a literal percent is counted against its pair and prints the percent in the reversible display. |
//! | [`a_surface_reach_counts_the_paths_under_a_partial_opening`] | report | A declared surface opening inside a component counts every participating path under its containing directory, including a different file name, because reach locates the census rather than filtering it by admission. |
//! | [`typed_allowances_count_subjects_per_pair`] | report | Typed rows admit subject occurrences per owner-policy pair across files; maintenance findings admit none. |
//! | [`refused_maintenance_table`] | application | Typed refused subjects consume capacity per owner and remain stable on movement. |

mod assemble;
pub mod burn;
pub mod check;
mod fix;
mod inspect;
mod project;

/// Route a parsed command selector to the declaration owned by its implementation.
#[must_use]
pub fn observation_profile(selector: &str) -> &'static crate::observation::Profile {
    match selector {
        "check" => &check::OBSERVATION_PROFILE,
        "fmt-check" => &crate::fmt::CHECK_OBSERVATION_PROFILE,
        "fmt-write" => &crate::fmt::WRITE_OBSERVATION_PROFILE,
        "project-preview" => &project::PREVIEW_OBSERVATION_PROFILE,
        "project-write" => &project::WRITE_OBSERVATION_PROFILE,
        "fix-test-preview" => &fix::TEST_PREVIEW_OBSERVATION_PROFILE,
        "fix-test-write" => &fix::TEST_WRITE_OBSERVATION_PROFILE,
        "fix-todo-preview" => &fix::TODO_PREVIEW_OBSERVATION_PROFILE,
        "fix-todo-write" => &fix::TODO_WRITE_OBSERVATION_PROFILE,
        "assemble-verify" => &assemble::VERIFY_OBSERVATION_PROFILE,
        "assemble-write" => &assemble::WRITE_OBSERVATION_PROFILE,
        "burn-verify" => &burn::VERIFY_OBSERVATION_PROFILE,
        "burn-write" => &burn::WRITE_OBSERVATION_PROFILE,
        "burn-maintenance" => &burn::MAINTENANCE_OBSERVATION_PROFILE,
        "census" => &inspect::CENSUS_OBSERVATION_PROFILE,
        "public-set" => &inspect::PUBLIC_SET_OBSERVATION_PROFILE,
        "export" => &inspect::EXPORT_OBSERVATION_PROFILE,
        "citation-sites" => &inspect::CITATION_SITES_OBSERVATION_PROFILE,
        "report" => &inspect::REPORT_OBSERVATION_PROFILE,
        "coverage" => &inspect::COVERAGE_OBSERVATION_PROFILE,
        "shape" => &inspect::SHAPE_OBSERVATION_PROFILE,
        _ => &crate::observation::UNADMITTED_PROFILE,
    }
}
pub use self::assemble::{assemble_with_plan, assemble_with_write_plan};
pub use self::burn::{burn_with_plan, burn_with_write_plan};
pub use self::check::{check, check_with, check_with_plan};
pub use self::fix::{
    fix_todo_with_plan, fix_todo_with_write_plan, fix_with_plan, fix_with_write_plan,
};
pub use self::inspect::inspect_graph;
pub use self::inspect::inspect_surface;
pub use self::inspect::{
    coverage, coverage_with_plan, report, report_with_plan, shape, shape_with_plan,
};
#[cfg(test)]
pub use self::project::project_with;
pub use self::project::{project_with_plan, project_with_write_plan};

fn displayed(paths: &[crate::areas::Place]) -> Vec<String> {
    paths.iter().map(crate::areas::Place::display).collect()
}

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::assembly::{Assembly, part_duplicate_mints, write_assembly};
use crate::burn::{BurnCensus, BurnList, RegisterRow, census_domain_of_policy, census_in, verify};
use crate::census::take_planned_census;
use crate::claim::analyze_claims;
use crate::code::{CodeSurface, take_planned_code_citations};
use crate::constant::{CoveredConstant, take_planned_constant_census, write_pins};
use crate::coverage::{DEFAULT_UNCITED, summarise_coverage};
use crate::depend::{CitedEdge, cited_edges};
use crate::engine::Analysis;
use crate::finding::{Finding, Location, Severity, UngovernedCause};
use crate::fix::{fix_profile, fix_todos};
use crate::graph::{dangling, summarise};
use crate::index::{by_source, committed_index, verify_indexes, write_index};
use crate::label::Label;
use crate::layers::verify_layers;
use crate::legacy_profile::{analyze_legacy, cover_legacy, take_planned_legacy_census};
use crate::matrix::{
    MatrixFolder, assets_by_folder, planned_folders, verify_planned_matrices, write_matrix,
};
use crate::observation::{Attribution, Dimension};
use crate::plan::{
    AssemblyWritePlan, BurnWritePlan, CorpusPlan, ExecutionPlan, FixWritePlan, PartitionPlan,
    ProjectionWritePlan, WriteGuardPlan,
};
use crate::profile::{CoveredAsset, TEST_KIND, analyze_profile, cover};
use crate::report::{
    ActivationCounts, AssembleReport, AssembledDocument, AssemblyCounts, BurnCounts, BurnReport,
    BurnedFamily, CheckReport, ConfigurationCounts, CoverageReport, FixReport, GraphReport, Passes,
    ProjectReport, ProjectionOutcome, ReportedFinding, ShapeReport, Verdicts,
};
use crate::roster::OwnerNames;
use crate::shape::summarise_shape;
use crate::snapshot::{Configuration, Pair, Rows, Snapshot, configuration};
use crate::spdx::{carriers, conform};
use crate::subscribe::Subscription;
use crate::todo::{TODO_KIND, analyze_todos, cover_todos, take_planned_todo_census};

const fn policy_attribution(policy: &str) -> Attribution<'_> {
    Attribution {
        policy: Dimension::Name(policy),
        owner: Dimension::Clear,
    }
}

fn sort_findings(findings: &mut Vec<Finding>) {
    let mut seen = std::collections::BTreeSet::new();
    findings.retain(|finding| seen.insert(finding.to_string()));
    findings.sort_by(|left, right| left.sort_key().cmp(&right.sort_key()));
}

fn failed_sources(findings: &[Finding]) -> impl Iterator<Item = &str> {
    findings.iter().filter_map(|finding| match finding {
        Finding::MissingTrackedPath { path }
        | Finding::TraversalFailure { path, .. }
        | Finding::SourceParseFailure { path, .. } => Some(path.as_str()),
        _ => None,
    })
}

fn incomplete_folders(findings: &[Finding]) -> std::collections::BTreeSet<std::path::PathBuf> {
    let mut folders = std::collections::BTreeSet::new();
    for path in failed_sources(findings) {
        if let Ok(key) = crate::pattern::BytePath::decode(path)
            && let Some(source) = crate::pattern::native_path(&key)
        {
            if let Some(parent) = source.parent() {
                folders.insert(parent.to_owned());
            }
            folders.insert(source);
        }
    }
    folders
}

/// Keep source attribution beside each finding without adding it to its hash or JSON.
fn extend_findings(
    findings: &mut Vec<Finding>,
    producers: &mut Vec<Option<&'static str>>,
    segment: Vec<Finding>,
    producer: Option<&'static str>,
) {
    for finding in segment {
        producers.push(producer);
        findings.push(finding);
    }
}

// Label resolution still needs code mints and their owned commentary places
// outside an activated inventory profile. Covering supplies that vocabulary;
// only the selected profile runs above judge or count inventory conformance.
struct CodeInventory {
    surface: CodeSurface,
    findings: Vec<Finding>,
    omissions: BTreeMap<PathBuf, usize>,
    claims: Vec<crate::claim::CoveredClaim>,
}

fn label_code_surface_prepared(
    plan: &ExecutionPlan,
    facts: &mut crate::source_facts::SourceFacts,
) -> CodeInventory {
    {
        let observation_span = crate::observation_span!("check.code.harvest");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        label_code_surface_unobserved(plan, facts, || {
            take_planned_todo_census(plan.root(), plan.profiles().comments())
        })
    }
}

fn label_code_surface_unobserved(
    plan: &ExecutionPlan,
    facts: &mut crate::source_facts::SourceFacts,
    read_todos: impl FnOnce() -> (crate::todo::TodoCensus, Vec<Finding>),
) -> CodeInventory {
    let packages = plan.workspace().packages();
    let (tests, mut findings) =
        crate::census::take_planned_census_prepared(plan.root(), plan.profiles().sources(), facts);
    let (assets, skipped) = cover(packages, &tests);
    let (todos, todo_reads) = read_todos();
    findings.extend(
        todo_reads
            .into_iter()
            .filter(|finding| matches!(finding, Finding::TraversalFailure { .. })),
    );
    let (notices, _) = cover_todos(packages, &todos);
    let (_, claims, _) = analyze_claims(&assets, &[]);
    let (citations, code_findings) =
        take_planned_code_citations(plan.root(), plan.profiles().comments(), &assets);
    findings.extend(code_findings);
    let mut code = CodeSurface::default()
        .with_tests(&assets)
        .with_notices(&notices)
        .with_claims(&claims)
        .with_citations(citations);
    code.tests = assets;
    CodeInventory {
        surface: code,
        findings,
        omissions: crate::matrix::omissions(&skipped),
        claims,
    }
}

fn selected_claim_assets(plan: &ExecutionPlan, assets: &[CoveredAsset]) -> Vec<CoveredAsset> {
    let claims = plan.activations().subscription("profile.claims-conform");
    assets
        .iter()
        .filter(|asset| claims.governs(asset.test().path()))
        .cloned()
        .collect()
}

// The primary location is the edit site. For collisions the later occurrence
// needs a new name. The first occurrence explains why.
fn attribute_profile_owners(findings: &mut [Finding], partition: &PartitionPlan) {
    for finding in findings {
        let Some(file_owner) = finding
            .primary_location()
            .and_then(crate::finding::Location::byte_path)
            .and_then(|path| partition.owner(&path))
        else {
            continue;
        };
        let (Finding::MissingInventoryLabel { owner, .. }
        | Finding::WrongInventoryLabel { owner, .. }
        | Finding::CollidingDerivation { owner, .. }
        | Finding::MisplacedInventoryLabel { owner, .. }
        | Finding::UnderivableAssetName { owner, .. }
        | Finding::UnfixableStandardPlace { owner, .. }
        | Finding::MissingClaimStatement { owner, .. }
        | Finding::DefectiveClaimLine { owner, .. }
        | Finding::DuplicateClaimMint { owner, .. }
        | Finding::UnresolvedClaimCitation { owner, .. }) = finding
        else {
            continue;
        };
        file_owner.clone_into(owner);
    }
}

/// A root-based reader distinguishes a refused plan from failed inputs.
#[derive(Debug)]
pub enum ReadError {
    /// The declarations could not form an execution plan.
    Plan(crate::plan::PlanError),
    /// Addressed inputs that prevented a complete answer, in discovery order.
    Reads(Vec<Finding>),
}

impl std::fmt::Display for ReadError {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Plan(crate::plan::PlanError::Configuration(errors)) => {
                display_failures(out, errors)
            }
            Self::Reads(errors) => display_failures(out, errors),
        }
    }
}

impl std::error::Error for ReadError {}

pub fn display_failures(
    out: &mut std::fmt::Formatter<'_>,
    failures: &[impl std::fmt::Display],
) -> std::fmt::Result {
    for (index, failure) in failures.iter().enumerate() {
        if index != 0 {
            out.write_str("\n")?;
        }
        write!(out, "{failure}")?;
    }
    Ok(())
}

pub fn harvest_citations(root: &Path) -> Result<Vec<CitedEdge>, ReadError> {
    let plan = ExecutionPlan::compile(root, configuration(root)).map_err(ReadError::Plan)?;
    harvest_citations_with_plan(&plan).map_err(ReadError::Reads)
}

pub fn harvest_citations_with_plan(plan: &ExecutionPlan) -> Result<Vec<CitedEdge>, Vec<Finding>> {
    let (sources, carrier_reads) = plan.labels().read(plan.root());
    let (analysis, data) = analyze_selected(plan, &sources, &CodeSurface::default());
    require_complete(
        plan.workspace()
            .graph_failures()
            .iter()
            .cloned()
            .chain(listing_failures(plan, true))
            .chain(carrier_reads)
            .chain(data)
            .chain(analysis.findings().iter().cloned()),
    )?;
    Ok(cited_edges(plan.labels().adoption(), &analysis))
}

fn listing_failures(plan: &ExecutionPlan, graph: bool) -> Vec<Finding> {
    let corpus = plan.topology().corpus();
    let mut failures = corpus.listing_failures();
    if graph {
        failures.extend_from_slice(&plan.profiles().failures);
    }
    failures
}

pub fn failed_graph_input(finding: &Finding) -> Option<String> {
    match finding {
        Finding::MissingTrackedPath { path }
        | Finding::TraversalFailure { path, .. }
        | Finding::SourceParseFailure { path, .. } => Some(path.clone()),
        Finding::UnpairedBacktick { location } => {
            Some(crate::pattern::display_path(location.path()))
        }
        _ => None,
    }
}

/// Keep the first evidence from each reader even when another pass succeeds.
pub fn require_complete(findings: impl IntoIterator<Item = Finding>) -> Result<(), Vec<Finding>> {
    let mut failures = Vec::new();
    let mut seen = BTreeSet::new();
    for finding in findings {
        if crate::control::evaluation_failure(&finding) && seen.insert(finding.to_string()) {
            failures.push(finding);
        }
    }
    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}

pub fn verify_configuration(
    root: &Path,
    declared: &Configuration,
    citations: &[CitedEdge],
) -> (Option<ConfigurationCounts>, Vec<crate::finding::Finding>) {
    if declared.snapshot().is_none() {
        return (None, Vec::new());
    }

    let plan = execution_plan(root, declared.clone());
    verify_configuration_with_plan(&plan, citations)
}

pub fn verify_configuration_with_plan(
    plan: &ExecutionPlan,
    citations: &[CitedEdge],
) -> (Option<ConfigurationCounts>, Vec<crate::finding::Finding>) {
    verify_configuration_with_guard(plan.write_guard(), citations)
}

pub fn verify_configuration_with_guard(
    plan: WriteGuardPlan<'_>,
    citations: &[CitedEdge],
) -> (Option<ConfigurationCounts>, Vec<crate::finding::Finding>) {
    let mut reads = Vec::new();
    let (counts, mut findings) = verify_with_reads(plan, citations, &mut reads);
    merge_reads(&mut findings, reads);
    (counts, findings)
}

fn merge_reads(findings: &mut Vec<Finding>, reads: Vec<(&'static str, Finding)>) {
    let mut seen: std::collections::BTreeSet<_> =
        findings.iter().map(ToString::to_string).collect();
    for (_, failure) in reads {
        if seen.insert(failure.to_string()) {
            findings.push(failure);
        }
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "the configuration checks retain their execution order"
)]
fn verify_with_reads(
    plan: WriteGuardPlan<'_>,
    citations: &[CitedEdge],
    reads: &mut Vec<(&'static str, Finding)>,
) -> (Option<ConfigurationCounts>, Vec<crate::finding::Finding>) {
    let root = plan.root();
    let snapshot = plan.snapshot();

    let corpus = plan.topology().corpus();
    let universe = corpus.base();
    let mut findings = corpus.findings().to_vec();
    if corpus.base().is_empty() && findings.is_empty() {
        findings.extend(corpus.listing_failures());
    }
    findings.extend(
        plan.labels()
            .adoption()
            .inactive_prose()
            .iter()
            .map(|(owner, sources)| Finding::InactiveProseOwner {
                owner: owner.to_string(),
                sources: *sources,
            }),
    );
    let partition_plan = plan.topology().partition();
    let partition = partition_plan.counts().clone();
    let partition_findings = partition_plan.findings();
    let dependency_findings = {
        let observation_span = crate::observation_span!("guard.dependencies.check");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        plan.dependencies().verify(citations)
    };

    let counts = ConfigurationCounts {
        non_participating: snapshot.non_participating().to_vec(),
        nested: snapshot.nested().to_vec(),
        owners: snapshot.owners().len(),
        inclusions: snapshot.partitions().len(),
        excluded: snapshot.shape().ignore().len(),
        environments: snapshot.environments().len(),
        pairs: snapshot.policies().len(),
        rows: snapshot.lists().values().map(Rows::len).sum(),
        partition,
        missing_dependencies: dependency_findings.len(),
        activations: activation_counts(snapshot, snapshot.policies(), partition_plan, corpus),
        unattributed_findings: 0,
    };

    let tolerated = |policy: &str| -> BTreeSet<&crate::pattern::BytePath> {
        snapshot
            .lists()
            .iter()
            .filter(|(pair, _)| pair.policy == policy)
            .filter_map(|(_, rows)| match rows {
                Rows::Paths(paths) => Some(paths.iter()),
                Rows::Allowances(_) | Rows::PathCounts(_) => None,
            })
            .flatten()
            .collect()
    };

    let (section_findings, carrier_findings, header_findings) = {
        let observation_span = crate::observation_span!("guard.spdx.check");
        crate::observation::apply_attribution(&observation_span, policy_attribution(SPDX_POLICY));
        let _observation_guard = observation_span.entered();
        {
            let spdx_selection = plan.content().spdx();
            let governed = spdx_selection.governed();
            let section_findings = spdx_selection.findings();
            let carrier_findings = carriers(root, governed);
            let mut errors = Vec::new();
            let available = corpus.governed(governed.iter(), |entry| &entry.path, &mut errors);
            let header_findings = conform(
                root,
                snapshot.spdx(),
                &available,
                &tolerated(SPDX_POLICY),
                &mut errors,
            );
            reads.extend(errors.into_iter().map(|failure| (SPDX_POLICY, failure)));
            (section_findings, carrier_findings, header_findings)
        }
    };

    let (envelope_section_findings, envelope_carrier_findings, envelope_findings) = {
        let observation_span = crate::observation_span!("guard.interchange.check");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution(INTERCHANGE_POLICY),
        );
        let _observation_guard = observation_span.entered();
        {
            let interchange_selection = plan.content().interchange();
            let enveloped = interchange_selection.governed();
            let envelope_section_findings = interchange_selection.findings();
            let envelope_carrier_findings = crate::interchange::carriers(root, enveloped);
            let mut errors = Vec::new();
            let available = corpus.governed(enveloped.iter(), |entry| &entry.path, &mut errors);
            let envelope_findings = crate::interchange::conform(
                root,
                &available,
                &tolerated(INTERCHANGE_POLICY),
                &mut errors,
            );
            reads.extend(
                errors
                    .into_iter()
                    .map(|failure| (INTERCHANGE_POLICY, failure)),
            );
            (
                envelope_section_findings,
                envelope_carrier_findings,
                envelope_findings,
            )
        }
    };

    let names_findings = {
        let observation_span = crate::observation_span!("guard.names.check");
        crate::observation::apply_attribution(&observation_span, policy_attribution(NAMES_POLICY));
        let _observation_guard = observation_span.entered();
        {
            crate::names::conform(
                corpus.participating(),
                &partition_plan.attribution_view(),
                &snapshot
                    .policies()
                    .iter()
                    .filter(|pair| pair.policy == NAMES_POLICY)
                    .map(|pair| pair.owner.clone())
                    .collect(),
                snapshot.names(),
                &tolerated(NAMES_POLICY),
            )
        }
    };

    let (reference_gloss_findings, carrier_kind_findings, citation_findings) = {
        let observation_span = crate::observation_span!("guard.references.check");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution(REFERENCES_POLICY),
        );
        let _observation_guard = observation_span.entered();
        {
            let ceilings: BTreeMap<&crate::pattern::BytePath, u64> = snapshot
                .lists()
                .iter()
                .filter(|(pair, _)| pair.policy == REFERENCES_POLICY)
                .filter_map(|(_, rows)| match rows {
                    Rows::PathCounts(rows) => Some(rows.iter()),
                    Rows::Allowances(_) | Rows::Paths(_) => None,
                })
                .flatten()
                .map(|row| (&row.path, row.maximum))
                .collect();

            let reference_selection = plan.content().references();
            let governed = reference_selection.governed();
            let reference_gloss_findings = reference_selection.findings();
            let lexicon = crate::reference::Lexicon::from_tracked(universe);
            let mut errors = Vec::new();
            let available = corpus.governed(governed.iter(), |entry| &entry.path, &mut errors);
            let censused = crate::reference::census(root, &lexicon, &available, &mut errors);
            reads.extend(
                errors
                    .into_iter()
                    .map(|failure| (REFERENCES_POLICY, failure)),
            );
            let carrier_kind_findings = crate::reference::carriers(&censused);
            let citation_findings = crate::reference::conform(&censused, &ceilings);
            (
                reference_gloss_findings,
                carrier_kind_findings,
                citation_findings,
            )
        }
    };

    findings.extend_from_slice(partition_findings);
    findings.extend(dependency_findings);
    findings.extend_from_slice(section_findings);
    findings.extend(carrier_findings);
    findings.extend(header_findings);
    findings.extend_from_slice(envelope_section_findings);
    findings.extend(envelope_carrier_findings);
    findings.extend(envelope_findings);
    findings.extend(names_findings);
    findings.extend_from_slice(reference_gloss_findings);
    findings.extend(carrier_kind_findings);
    findings.extend(citation_findings);

    (Some(counts), findings)
}

/// List every activated pair beside the share its owner is attributed, and
/// beside what its policy's own declared surface reaches over the corpus.
///
/// The share is tallied once over the run's own attribution rather than walked
/// again per pair. The attribution admits a path exactly when one partition row
/// accounts it and names the owner, which is the test a subscription applies to
/// route a projection, so the two views cannot come to disagree; and it is a
/// relation between a path and an owner, so a pair naming one deployment of a
/// programme is attributed the same share as its owner's other pairs.
///
/// The list is sorted by owner, then policy, then deployment, because a report
/// read by a program is read twice, and two runs over one declaration must
/// print one list.
fn activation_counts(
    snapshot: &Snapshot,
    pairs: &[Pair],
    partition: &PartitionPlan,
    corpus: &CorpusPlan,
) -> Vec<ActivationCounts> {
    let mut governed: BTreeMap<&str, usize> = BTreeMap::new();

    for owner in partition.attribution().values() {
        *governed.entry(owner.as_str()).or_default() += 1;
    }

    // One tally per policy rather than per pair: a policy's surface is declared
    // once, by one owner, for every pair the policy stands at, so walking the
    // corpus again for a second pair of the same policy would answer the same
    // question twice.
    let mut reached: BTreeMap<&str, usize> = BTreeMap::new();

    for pair in pairs {
        let policy = pair.policy.as_str();

        if reached.contains_key(policy) {
            continue;
        }

        let Some(domain) = census_domain_of_policy(policy) else {
            continue;
        };

        let Some(surface) = snapshot.declared_surface(domain) else {
            continue;
        };

        let places: Vec<_> = surface.prose().iter().chain(surface.code()).collect();

        // The reach is taken over the participating corpus and is not
        // intersected with any owner's share, because the census the surface
        // governs is not either: it descends the declared trees over the
        // corpus, and one owner declares a policy's surface for every pair the
        // policy stands at. Intersecting here would report a restriction the
        // programme does not apply, which is the invented attribution the
        // declared relation exists to remove — and it would hide the case where
        // a surface reaches further than the share of the owner that activated
        // it, which the declaration is entitled to state.
        // A reach is a locator: a partial opening such as `docs/re` starts at
        // `docs`, so every participating path beneath that place is tallied.
        let count = corpus
            .participating()
            .iter()
            .filter(|key| places.iter().any(|place| place.under(key)))
            .count();

        reached.insert(policy, count);
    }

    let mut activations: Vec<ActivationCounts> = pairs
        .iter()
        .map(|pair| ActivationCounts {
            owner: pair.owner.clone(),
            policy: pair.policy.clone(),
            family: pair.family.clone(),
            paths: governed
                .get(pair.owner.as_str())
                .copied()
                .unwrap_or_default(),
            surface_paths: reached.get(pair.policy.as_str()).copied(),
            findings: 0,
            tolerated: 0,
        })
        .collect();

    activations.sort_by(|left, right| {
        (&left.owner, &left.policy, &left.family).cmp(&(&right.owner, &right.policy, &right.family))
    });

    activations
}

/// Report what an activation reaches nothing by: the check, pair, or surface.
///
/// The whole-check report and the per-owner one answer different questions and
/// neither subsumes the other. A declaration where every activation governs
/// nothing has measured no corpus at all, and the cause is what tells its reader
/// which document to open. A declaration where one pair governs nothing beside
/// others that do has measured a corpus, so it reports what it found and would
/// otherwise say nothing about the owner with no attributed file. The advisory
/// names all affected policies; structured activation counts retain each pair.
/// Both advise and neither fails: what is wrong is a declaration, and a
/// corpus that is mid-adoption is entitled to be told rather than refused.
///
/// A policy's declared surface can reach no participating path even while its
/// owner's share is populated. That is a third report, raised once for the
/// policy rather than once for each pair, because one owner declares its surface
/// for all of them. It names the census domain whose surface document to open.
/// The partition and surface warnings can stand together when both reach
/// nothing: each names a different declaration to repair, and both advise.
///
/// A configuration that was refused reports nothing here, because a declaration
/// nobody could read is a refusal the command has already made rather than a
/// corpus this binary measured and found it governed none of.
fn ungoverned_findings(counts: Option<&ConfigurationCounts>) -> Vec<Finding> {
    let Some(counts) = counts else {
        return Vec::new();
    };

    let mut findings = if counts.activations.iter().all(|entry| entry.paths == 0) {
        let cause = if counts.activations.is_empty() {
            UngovernedCause::NoActivation
        } else {
            UngovernedCause::NoAttribution
        };

        vec![Finding::NothingGoverned { cause }]
    } else {
        let mut by_owner: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for entry in counts.activations.iter().filter(|entry| entry.paths == 0) {
            by_owner
                .entry(entry.owner.clone())
                .or_default()
                .insert(entry.policy.clone());
        }
        by_owner
            .into_iter()
            .map(|(owner, policies)| Finding::UngovernedActivation {
                owner,
                policies: policies.into_iter().collect(),
            })
            .collect()
    };

    let mut named = BTreeSet::new();

    for entry in &counts.activations {
        if entry.surface_paths == Some(0) && named.insert(entry.policy.as_str()) {
            // The row's count was resolved through this same census domain.
            if let Some(domain) = census_domain_of_policy(&entry.policy) {
                findings.push(Finding::VacuousSurface {
                    policy: entry.policy.clone(),
                    domain: domain.to_owned(),
                });
            }
        }
    }

    findings
}

#[cfg(test)]
mod empty_owner_diagnostic_tests {
    use super::{ConfigurationCounts, Finding, ungoverned_findings};
    use crate::report::ActivationCounts;

    /// An owner with no files gets one advisory naming each of its policies once, however many families are active; an owner with files gets none.
    /// ´test:unit:two-policies-on-one-empty-owner-make-one-advisory´
    #[test]
    fn two_policies_on_one_empty_owner_make_one_advisory() {
        let counts = ConfigurationCounts {
            activations: vec![
                ActivationCounts {
                    owner: "FILLED".into(),
                    policy: "labels.mints-well-formed".into(),
                    paths: 1,
                    ..ActivationCounts::default()
                },
                ActivationCounts {
                    owner: "EMPTY".into(),
                    policy: "labels.mints-well-formed".into(),
                    ..ActivationCounts::default()
                },
                ActivationCounts {
                    owner: "EMPTY".into(),
                    policy: "legacy.todos".into(),
                    family: Some("first".into()),
                    ..ActivationCounts::default()
                },
                ActivationCounts {
                    owner: "EMPTY".into(),
                    policy: "legacy.todos".into(),
                    family: Some("second".into()),
                    ..ActivationCounts::default()
                },
            ],
            ..ConfigurationCounts::default()
        };
        let findings = ungoverned_findings(Some(&counts));
        assert!(
            matches!(findings.as_slice(), [Finding::UngovernedActivation { owner, policies }] if owner == "EMPTY" && policies == &["labels.mints-well-formed", "legacy.todos"])
        );
    }
}

/// The catalogued programme that emitted a finding, where the taxonomy names one.
///
/// A finding records what is wrong rather than which activation was asking, so
/// the programme is derived from the variant and the fields the variant carries.
/// The derivation is only made where it is unambiguous: where two catalogued
/// programmes raise one variant — the publication and specification assemblies,
/// the three inventory profiles that share the derived-label variants, the
/// reference recognizers whose findings name no family — nothing is returned,
/// because choosing between them here would be an attribution nobody declared.
///
pub struct EmittingPolicy;

impl EmittingPolicy {
    /// Resolve a producer declared at emission, falling back to an unambiguous variant join.
    pub fn of_with_producer(
        finding: &Finding,
        producer: Option<&'static str>,
    ) -> Option<&'static str> {
        producer.or_else(|| Self::of(finding))
    }

    /// The programme that emitted this finding, where exactly one does.
    #[expect(
        clippy::too_many_lines,
        reason = "one mapping from findings to their emitting policies"
    )]
    pub fn of(finding: &Finding) -> Option<&'static str> {
        if finding.primary_location().is_some_and(Location::is_data) {
            return Some(crate::subscribe::DATA_CITATIONS_POLICY);
        }
        match finding {
            Finding::MissingConstantPin { .. }
            | Finding::WrongConstantPin { .. }
            | Finding::UnwarrantedConstantPin { .. } => {
                Some(crate::subscribe::CONSTANT_PINS_POLICY)
            }
            Finding::UnclosedCommentaryFence { .. }
            | Finding::MalformedCommentaryCitation { .. }
            | Finding::UnwarrantedCommentaryMint { .. }
            | Finding::NearMiss { .. }
            | Finding::UnpairedBacktick { .. } => Some("labels.mints-well-formed"),
            Finding::UnwarrantedReservedKind { .. } => Some("labels.mints-kind-conform"),
            Finding::DuplicateMint { .. } => Some("labels.mints-unique"),
            Finding::MintlessHead { .. }
            | Finding::HeadlessMint { .. }
            | Finding::UncataloguedHead { .. }
            | Finding::MisclassifiedHead { .. } => Some("labels.heads-conform"),
            Finding::DeadUnpublishedLabel { .. }
            | Finding::UnresolvedCitationWantingImport { .. }
            | Finding::UnresolvedCitationBlockedImport { .. } => {
                Some("labels.citations-local-resolve")
            }
            Finding::UnresolvedCitation { imported, .. } => {
                if imported.is_some() {
                    Some("labels.citations-imported-resolve")
                } else {
                    Some("labels.citations-local-resolve")
                }
            }
            Finding::UnregisteredPrefix { .. } => Some("labels.citations-imported-resolve"),
            Finding::SelfQualifiedImport { .. } | Finding::NonParenthesizedImport { .. } => {
                Some("labels.citations-import-form")
            }
            Finding::UnreachedImport { .. } | Finding::PolicyImport { .. } => {
                Some("labels.citations-layer-conform")
            }
            Finding::DanglingGeneratedCitation { .. } | Finding::BareGeneratedOccurrence { .. } => {
                Some("labels.generated-regions-conform")
            }
            Finding::UnfulfilledOutlineEntry { .. }
            | Finding::UntrackedPart { .. }
            | Finding::StaleHeadTitle { .. }
            | Finding::UnclaimedHead { .. }
            | Finding::DoublyClaimedHead { .. }
            | Finding::UnknownOutlineEntry { .. }
            | Finding::UntrackableDocument { .. }
            | Finding::MalformedTrackingRow { .. }
            | Finding::ParticipatingTrackingCell { .. } => Some("labels.outlines-conform"),
            Finding::ReachDeclarationDivergence { .. }
            | Finding::ReachDeclarationOmission { .. } => Some("owners.reach-conform"),
            Finding::UnreadTests { .. }
            | Finding::MissingInventoryLabel { .. }
            | Finding::MisplacedInventoryLabel { .. } => Some("profile.tests-conform"),
            Finding::OrphanTodoLabel { .. } => Some("profile.todos-conform"),
            Finding::OrphanLegacyLabel { .. } => Some("profile.legacy-conform"),
            Finding::MissingClaimStatement { .. }
            | Finding::DefectiveClaimLine { .. }
            | Finding::DuplicateClaimMint { .. }
            | Finding::UnresolvedClaimCitation { .. } => Some("profile.claims-conform"),
            Finding::MalformedConstantIdentity { .. }
            | Finding::MissingConstantWarrant { .. }
            | Finding::UncataloguedPinningProgram { .. }
            | Finding::RefusedConstantValue { .. } => Some("profile.constants-conform"),
            Finding::StaleTestIndex { .. } => Some(crate::subscribe::TEST_INDEXES_POLICY),
            Finding::StaleFolderMatrix { .. }
            | Finding::UnderivablePackageName { .. }
            | Finding::UnderivableFolderMatrix { .. }
            | Finding::RepeatedFolderMatrix { .. }
            | Finding::WrongMatrixLevel { .. } => Some(crate::subscribe::TEST_MATRICES_POLICY),
            Finding::SpdxMultiplyIncluded { .. }
            | Finding::SpdxUngovernedPath { .. }
            | Finding::SpdxUncataloguedType { .. }
            | Finding::SpdxLinkedPath { .. }
            | Finding::SpdxIdleRow { .. }
            | Finding::SpdxMissingHeader { .. }
            | Finding::SpdxWrongIdentifier { .. }
            | Finding::SpdxRepeatedIdentifier { .. } => Some(SPDX_POLICY),
            Finding::InterchangeMultiplyIncluded { .. }
            | Finding::InterchangeGlossUncovered { .. }
            | Finding::InterchangeLinkedPath { .. }
            | Finding::InterchangeIdleRow { .. }
            | Finding::InterchangeEnvelope { .. } => Some(INTERCHANGE_POLICY),
            Finding::NonTextName { .. } => Some(NAMES_POLICY),
            Finding::FilePathCitation { .. }
            | Finding::FilePathCarrier { .. }
            | Finding::FilePathGlossUncovered { .. }
            | Finding::FilePathGlossMultiplyIncluded { .. }
            | Finding::FilePathIdleGlossRow { .. } => Some(REFERENCES_POLICY),
            Finding::RefusedDate { .. }
            | Finding::RefusedCommitId { .. }
            | Finding::RefusedPath { .. }
            | Finding::RefusedRelativeLink { .. }
            | Finding::RefusedWord { .. }
            | Finding::RefusedPattern { .. } => Some("labels.refused-patterns"),
            Finding::BurnListGrowth { family, .. }
            | Finding::StaleBurnEntry { family, .. }
            | Finding::UndeclaredBurnSurface { family, .. } => crate::burn::policy_of(family),
            _ => None,
        }
    }
}

/// Keep the original evidence available to readers that need a complete graph.
#[derive(Default)]
struct AttributionResult {
    withheld: BTreeSet<usize>,
    tolerated: BTreeSet<usize>,
}

impl AttributionResult {
    // Unused capacity goes between the producer and analysis findings.
    fn insert_unused(
        &mut self,
        raised: &mut Vec<Finding>,
        producers: &mut Vec<Option<&'static str>>,
        mut unused: Vec<Finding>,
        blocked: BTreeMap<std::path::PathBuf, (Location, Vec<String>)>,
        counts: Option<&mut ConfigurationCounts>,
    ) {
        if let Some(counts) = counts {
            counts.unattributed_findings += blocked.len();
        }
        unused.extend(blocked.into_values().map(|(location, pairs)| {
            Finding::IncompleteAllowanceComparison {
                location,
                pairs: pairs.join(", "),
            }
        }));
        let carrier_len = raised.len();
        let unused_len = unused.len();
        raised.extend(unused);
        producers.resize(raised.len(), None);
        for indices in [&mut self.tolerated, &mut self.withheld] {
            let tail = indices.split_off(&carrier_len);
            indices.extend(tail.into_iter().map(|index| index + unused_len));
        }
    }
}

// One owner declares these observations for the entire repository. Evidence
// can land in another share, including the lists file and the reach declaration.
const fn owner_selects(observer: crate::catalogue::Observer) -> bool {
    use crate::catalogue::Observer;
    match observer {
        Observer::BurnFamily(_)
        | Observer::OwnerReach
        | Observer::OwnerRoster
        | Observer::AssemblyPublications
        | Observer::ReferenceMigration => false,
        Observer::LabelGraph
        | Observer::TestProfile
        | Observer::TodoProfile
        | Observer::LegacyProfile
        | Observer::ClaimProfile
        | Observer::ConstantProfile
        | Observer::TestIndexes
        | Observer::TestMatrices
        | Observer::ConstantPins
        | Observer::SpdxHeaders
        | Observer::InterchangeEnvelopes
        | Observer::TextNames
        | Observer::FilePathCitations => true,
    }
}

fn applicable_pair<'a>(
    plan: &'a ExecutionPlan,
    finding: &Finding,
    producer: Option<&'static str>,
) -> Result<Option<&'a Pair>, ()> {
    let Some((policy, owner)) = EmittingPolicy::of_with_producer(finding, producer)
        .zip(governing_owner(plan.topology().partition(), finding))
    else {
        return Ok(None);
    };
    let pair = plan
        .snapshot()
        .policies()
        .iter()
        .find(|pair| pair.family.is_none() && pair.policy == policy && pair.owner == owner);
    if pair.is_none()
        && crate::catalogue::catalogued(policy).is_some_and(|entry| owner_selects(entry.observer))
    {
        return Err(());
    }
    Ok(pair)
}

/// A visible failure already explains a skipped comparison. When only
/// hidden fences prevent it, name each file once across all affected pairs.
fn comparison_complete<'a>(
    route: &crate::plan::ControlObservationPlan<'_>,
    findings: impl Iterator<Item = &'a Finding> + Clone,
    independent: &BTreeMap<String, &str>,
    withheld: &BTreeSet<usize>,
    blocked: &mut BTreeMap<std::path::PathBuf, (Location, Vec<String>)>,
) -> bool {
    let evidence = findings
        .enumerate()
        .filter(|(_, finding)| !independent.contains_key(&finding.to_string()));
    if crate::control::allowance_route_complete(route, evidence.clone().map(|(_, finding)| finding))
    {
        return true;
    }
    if crate::control::allowance_route_complete(
        route,
        evidence
            .clone()
            .filter(|(index, _)| !withheld.contains(index))
            .map(|(_, finding)| finding),
    ) {
        for (index, finding) in evidence {
            if withheld.contains(&index)
                && let Finding::UnclosedCommentaryFence { location } = finding
                && crate::control::prevents_comparison(route, finding)
            {
                let (_, pairs) = blocked
                    .entry(location.path().to_path_buf())
                    .or_insert_with(|| (location.clone(), Vec::new()));
                let pair = format!("{} ({})", route.owner(), route.policy());
                if pairs.last() != Some(&pair) {
                    pairs.push(pair);
                }
            }
        }
    }
    false
}

fn attribute_findings(
    plan: &ExecutionPlan,
    analysis: &Analysis,
    raised: &mut Vec<Finding>,
    producers: &mut Vec<Option<&'static str>>,
    independent: &BTreeMap<String, &str>,
    mut counts: Option<&mut ConfigurationCounts>,
) -> AttributionResult {
    let mut result = AttributionResult::default();
    let mut seen = BTreeMap::<(Pair, crate::finding::AllowanceSubject), u64>::new();

    for (index, finding) in raised.iter().chain(analysis.findings()).enumerate() {
        let producer = producers.get(index).copied().flatten();
        let Ok(pair) = applicable_pair(plan, finding, producer) else {
            result.withheld.insert(index);
            continue;
        };
        let admitted = pair.is_some_and(|pair| {
            subject_is_tolerated(pair, finding, plan.snapshot().lists(), &mut seen)
        });
        if admitted {
            result.tolerated.insert(index);
        }

        if let Some(counts) = counts.as_mut() {
            let entry = pair.and_then(|pair| {
                counts.activations.iter_mut().find(|entry| {
                    entry.family.is_none()
                        && entry.policy == pair.policy
                        && entry.owner == pair.owner
                })
            });

            match entry {
                Some(entry) => {
                    entry.findings += 1;
                    if admitted {
                        entry.tolerated += 1;
                    }
                }
                None => counts.unattributed_findings += 1,
            }
        }
    }

    let lists_path = format!(
        "{}/{}",
        crate::snapshot::DIRECTORY,
        crate::snapshot::LISTS_FILE
    );
    let lists_text =
        crate::observation::destination::read_text(plan.root(), &plan.root().join(&lists_path))
            .unwrap_or_default();
    let mut blocked = BTreeMap::new();
    let mut unused = Vec::new();
    for (pair, rows) in plan.snapshot().lists() {
        let Rows::Allowances(rows) = rows else {
            continue;
        };
        let Some(route) = plan.control_write().observation(pair) else {
            continue;
        };
        let unused_rows = rows.iter().filter_map(|row| {
            let observed = seen
                .get(&(pair.clone(), row.subject.clone()))
                .copied()
                .unwrap_or_default();
            (row.maximum > observed).then_some((row, observed))
        });
        let mut unused_rows = unused_rows.peekable();
        if unused_rows.peek().is_none()
            || !comparison_complete(
                &route,
                raised.iter().chain(analysis.findings()),
                independent,
                &result.withheld,
                &mut blocked,
            )
        {
            continue;
        }
        for (row, observed) in unused_rows {
            let offset = allowance_row_offset(&lists_text, pair, row);
            unused.push(Finding::UnusedAllowanceCapacity {
                root: plan.root().display().to_string(),
                owner: pair.owner.clone(),
                policy: pair.policy.clone(),
                subject: row.subject.clone(),
                maximum: row.maximum,
                observed,
                location: Location::new(&lists_path, &lists_text, offset),
            });
            if let Some(counts) = counts.as_mut()
                && let Some(entry) = counts.activations.iter_mut().find(|entry| {
                    entry.family == pair.family
                        && entry.policy == pair.policy
                        && entry.owner == pair.owner
                })
            {
                entry.findings += 1;
            }
        }
    }
    result.insert_unused(raised, producers, unused, blocked, counts);
    result
}

fn allowance_row_offset(text: &str, pair: &Pair, row: &crate::snapshot::Allowance) -> usize {
    let mut in_pair = false;
    let mut fallback = None;
    let mut offset = 0;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim();
        if trimmed.starts_with('[') && !trimmed.starts_with("[[") {
            let parsed = toml::from_str::<toml::Table>(trimmed).ok();
            let owner = parsed
                .as_ref()
                .and_then(|table| table.get(&pair.owner))
                .and_then(toml::Value::as_table);
            in_pair = owner.is_some_and(|table| table.contains_key(&pair.policy));
            if in_pair || owner.is_some_and(toml::Table::is_empty) {
                fallback = Some(offset);
            }
        } else if trimmed.strip_prefix(&pair.owner).is_some_and(|tail| {
            tail.trim_start().starts_with('=')
                || (tail.starts_with('.') && tail.contains(&pair.policy))
        }) {
            fallback = Some(offset);
        } else if in_pair {
            for (start, _) in line.match_indices('{') {
                let Some(end) = line[start..].find('}') else {
                    continue;
                };
                let candidate = format!("row = {}", &line[start..=start + end]);
                let Ok(table) = toml::from_str::<toml::Table>(&candidate) else {
                    continue;
                };
                let Some(fields) = table.get("row").and_then(toml::Value::as_table) else {
                    continue;
                };
                let subject = &row.subject;
                let matches = {
                    fields.get("finding").and_then(toml::Value::as_str)
                        == Some(subject.finding.as_str())
                        && subject.fields.iter().all(|(name, value)| {
                            toml::Value::try_from(value).ok().as_ref() == fields.get(name)
                        })
                };
                if matches {
                    return offset + start;
                }
            }
        }
        offset += line.len();
    }
    fallback.unwrap_or_default()
}

/// Apply one pair's typed subject ceiling to a raw occurrence.
fn subject_is_tolerated(
    pair: &Pair,
    finding: &Finding,
    lists: &BTreeMap<Pair, Rows>,
    seen: &mut BTreeMap<(Pair, crate::finding::AllowanceSubject), u64>,
) -> bool {
    if !crate::control::recognizes_fingerprints(&pair.policy) {
        return false;
    }
    let Some(subject) = finding.allowance_subject() else {
        return false;
    };
    let occurrence = seen.entry((pair.clone(), subject.clone())).or_default();
    *occurrence += finding.occurrences() as u64;
    let Some(Rows::Allowances(rows)) = lists.get(pair) else {
        return false;
    };
    rows.iter()
        .find(|row| row.subject == subject)
        .is_some_and(|row| *occurrence <= row.maximum)
}

/// The owner whose share a finding stands in.
///
/// A located finding is attributed exactly as its path is: by the declared
/// partition, and by nothing else, so a path the verdict has already named as
/// unaccounted or multiply accounted is attributed to nobody here either. A
/// content policy's findings carry no location — what is wrong is a relation
/// between a path and the section that governs it — and name their owner
/// outright, which is the same owner the partition attributed the path to.
pub fn governing_owner<'a>(partition: &'a PartitionPlan, finding: &'a Finding) -> Option<&'a str> {
    match finding {
        Finding::DataCitationAbsentFile { owner, .. }
        | Finding::DataCitationIgnoredFile { owner, .. }
        | Finding::DataCitationOwnerMismatch { owner, .. } => return Some(owner),
        _ => {}
    }
    let Some(location) = finding.primary_location() else {
        return named_owner(finding);
    };

    let path = location.byte_path()?;

    partition.owner(&path)
}

/// The owner a content policy's finding names, where it names one.
fn named_owner(finding: &Finding) -> Option<&str> {
    match finding {
        Finding::UnreadTests { owner, .. }
        | Finding::SpdxMultiplyIncluded { owner, .. }
        | Finding::SpdxUngovernedPath { owner, .. }
        | Finding::SpdxUncataloguedType { owner, .. }
        | Finding::SpdxLinkedPath { owner, .. }
        | Finding::SpdxIdleRow { owner, .. }
        | Finding::SpdxMissingHeader { owner, .. }
        | Finding::SpdxWrongIdentifier { owner, .. }
        | Finding::InterchangeMultiplyIncluded { owner, .. }
        | Finding::InterchangeGlossUncovered { owner, .. }
        | Finding::InterchangeLinkedPath { owner, .. }
        | Finding::InterchangeIdleRow { owner, .. }
        | Finding::NonTextName { owner, .. }
        | Finding::FilePathCarrier { owner, .. }
        | Finding::FilePathGlossUncovered { owner, .. }
        | Finding::FilePathGlossMultiplyIncluded { owner, .. }
        | Finding::FilePathIdleGlossRow { owner, .. }
        | Finding::UnderivablePackageName { owner, .. }
        | Finding::UnderivableFolderMatrix { owner, .. } => Some(owner),
        _ => None,
    }
}

pub fn verify_write_guard(
    plan: WriteGuardPlan<'_>,
) -> (Option<ConfigurationCounts>, Vec<crate::finding::Finding>) {
    let mut failures = Vec::new();
    let (counts, mut findings) = maintenance_guard(plan, &mut Vec::new(), &mut failures);
    findings.extend(failures);
    (counts, findings)
}

/// Leave policy reads with their observers so other lists can still be maintained.
pub fn maintenance_guard(
    plan: WriteGuardPlan<'_>,
    reads: &mut Vec<(&'static str, Finding)>,
    citation_failures: &mut Vec<Finding>,
) -> (Option<ConfigurationCounts>, Vec<Finding>) {
    // Only cited-owner prerequisites depend on the citation harvest. Other
    // policy reads belong to their observers and can skip an individual pair.
    if !plan.dependencies().needs_citations(None) {
        return verify_with_reads(plan, &[], reads);
    }
    let adoption = plan.labels().adoption();
    let (sources, carriers) = plan.labels().read(plan.root());
    let (data, data_reads) = crate::data_citation::collect_guard(plan);
    let analysis = crate::engine::analyze_with_data_policy(
        adoption,
        &sources,
        &CodeSurface::default(),
        None,
        None,
        None,
        &data,
    );

    let (counts, findings) = verify_with_reads(plan, &cited_edges(adoption, &analysis), reads);
    let mut seen = BTreeSet::new();
    for failure in carriers
        .into_iter()
        .chain(data_reads)
        .chain(analysis.findings().iter().cloned())
        .filter(crate::control::evaluation_failure)
    {
        let owner = governing_owner(plan.topology().partition(), &failure);
        if plan.dependencies().needs_citations(owner) && seen.insert(failure.to_string()) {
            citation_failures.push(failure);
        }
    }
    (counts, findings)
}

fn verify_assemblies(
    root: &Path,
    publications: &crate::plan::PublicationPlan,
    corpus: &crate::plan::CorpusPlan,
    analysis: &Analysis,
) -> (AssemblyCounts, Vec<Finding>) {
    let mut counts = AssemblyCounts::default();
    let mut findings = Vec::new();

    for run in publications.runs() {
        let assembly = run.assembly();
        counts.declared += 1;

        let (assembled, assembly_findings) =
            crate::assembly::verify_in_corpus(root, assembly, Some(corpus));

        if assembled.dormant {
            counts.dormant += 1;
        } else {
            counts.verified += 1;
            counts.parts += assembled.parts;
        }

        analysis.check_parts(assembly.manifest(), &assembled.rows, &mut findings);
        findings.extend(assembly_findings);
    }

    (counts, findings)
}

fn verify_migrations(
    root: &Path,
    plan: &ExecutionPlan,
    reads: &mut Vec<(&'static str, Finding)>,
) -> (Vec<(BurnList, BurnCensus)>, Vec<Finding>) {
    let mut taken = Vec::new();
    let mut findings = plan.migrations().findings().to_vec();
    let listing = plan.topology().corpus().listing_failures();

    for run in plan.migrations().runs() {
        let (census, mut census_findings) = census_in(
            root,
            plan.workspace(),
            run.list(),
            plan.topology().corpus(),
            plan.topology().partition().attribution(),
        );
        census_findings.extend_from_slice(&listing);
        findings.extend(
            verify(run.list(), &census, run.declared())
                .into_iter()
                .filter(|finding| crate::burn::observed_path(finding, &census_findings)),
        );
        reads.extend(census_findings.into_iter().map(|finding| ("burn", finding)));

        taken.push((run.list().clone(), census));
    }

    (taken, findings)
}

const SPDX_POLICY: &str = "spdx.headers-conform";
const INTERCHANGE_POLICY: &str = "interchange.envelope-conform";
const NAMES_POLICY: &str = "paths.names-well-formed";
const REFERENCES_POLICY: &str = "references.file-paths-absent";

fn burn_counts(plan: &ExecutionPlan, censused: &[(BurnList, BurnCensus)]) -> BurnCounts {
    let families: Vec<_> = censused
        .iter()
        .map(|(list, census)| {
            let declared = plan
                .migrations()
                .runs()
                .iter()
                .find(|run| run.list().family() == list.family())
                .map_or(&[][..], |run| run.declared());

            reported_burn_family(list, census, declared)
        })
        .collect();

    BurnCounts {
        declared: censused.len(),
        files_scanned: censused
            .iter()
            .map(|(_list, census)| census.files_scanned())
            .sum(),
        occurrences: censused.iter().map(|(_list, census)| census.total()).sum(),
        kept: families.iter().map(|family| family.kept).sum(),
        owed: families.iter().map(|family| family.owed).sum(),
        families,
    }
}

/// Project one census into the stable per-family report shape.
fn reported_burn_family(
    list: &BurnList,
    census: &BurnCensus,
    declared: &[RegisterRow],
) -> BurnedFamily {
    let external = list.external_values();
    let registered: usize = declared.iter().map(RegisterRow::count).sum();
    let kept: usize = declared
        .iter()
        .filter(|row| row.kept().is_some())
        .map(RegisterRow::count)
        .sum();

    BurnedFamily {
        family: list.family().to_owned(),
        declared: external.map(|values| values.values().len()),
        mode: external.map(crate::burn::ExternalBurn::mode_counts),
        source: external.map(|values| values.source().to_owned()),
        source_kind: external.map(crate::burn::ExternalBurn::source_kind),
        prose: displayed(list.prose()),
        code: displayed(list.code()),
        excluded: list
            .excluded()
            .iter()
            .map(crate::burn::Exclusion::display)
            .collect(),
        files_scanned: census.files_scanned(),
        occurrences: census.total(),
        files_holding: census.rows().len(),
        registered,
        kept,
        owed: registered - kept,
        rows: census.rows().to_vec(),
    }
}

pub fn code_surface_prepared(
    plan: &ExecutionPlan,
    assets: &[CoveredAsset],
    facts: &mut crate::source_facts::SourceFacts,
) -> (CodeSurface, Vec<Finding>) {
    let root = plan.root();
    let packages = plan.workspace().packages();
    let (todo_census, mut reads) = take_planned_todo_census(root, plan.profiles().comments());
    let (notices, _cover_findings) = cover_todos(packages, &todo_census);
    let (legacy_census, legacy_reads) =
        take_planned_legacy_census(root, plan.profiles().comments());
    let (legacy_sites, _legacy_findings) = cover_legacy(&legacy_census);
    // Coverage includes authored claims even where the file owner skips the check.
    let (_claim, claims, _claim_findings) = analyze_claims(assets, &[]);
    let (constant_census, constant_reads) = crate::constant::take_planned_constant_census_prepared(
        root,
        plan.profiles().constant_sources(),
        facts,
    );
    let (constants, _) = crate::constant::cover_constants(&constant_census);
    let (citations, code_reads) =
        take_planned_code_citations(root, plan.profiles().comments(), assets);

    reads.extend(legacy_reads);
    reads.extend(constant_reads);
    reads.extend(code_reads);
    let code = CodeSurface::default()
        .with_tests(assets)
        .with_notices(&notices)
        .with_legacy(&legacy_sites)
        .with_claims(&claims)
        .with_constants(&constants)
        .with_citations(citations);
    (code, reads)
}

/// Analyze every selected carrier through the plan's policy and reach facts.
pub fn analyze_selected(
    plan: &ExecutionPlan,
    sources: &[crate::carrier::Source],
    code: &CodeSurface,
) -> (Analysis, Vec<Finding>) {
    let (data, findings) = crate::data_citation::collect(plan);
    (analyze_for_plan_data(plan, sources, code, &data), findings)
}

fn analyze_for_plan_data(
    plan: &ExecutionPlan,
    sources: &[crate::carrier::Source],
    code: &CodeSurface,
    data: &[crate::data_citation::Site],
) -> Analysis {
    {
        let observation_span = crate::observation_span!("analysis.labels");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        analyze_for_plan_unobserved(plan, sources, code, data)
    }
}

fn analyze_for_plan_unobserved(
    plan: &ExecutionPlan,
    sources: &[crate::carrier::Source],
    code: &CodeSurface,
    data: &[crate::data_citation::Site],
) -> Analysis {
    let adoption = plan.labels().adoption();
    let reach = {
        let observation_span = crate::observation_span!("labels.reach");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        crate::layers::derive_reach(plan.workspace(), adoption)
    };
    crate::engine::analyze_with_data_policy(
        adoption,
        sources,
        code,
        Some(plan.activations().subscription("labels.heads-conform")),
        Some(plan.activations().subscription("labels.outlines-conform")),
        Some((&reach, plan.snapshot().may_cite())),
        data,
    )
}

fn execution_plan(root: &Path, configuration: Configuration) -> ExecutionPlan {
    ExecutionPlan::compile(root, configuration)
        .unwrap_or_else(|error| panic!("the execution plan did not compile: {error:?}"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fs;

    use super::{allowance_row_offset, check, subject_is_tolerated};
    use crate::declaration::AbnfPattern;
    use crate::finding::{AllowanceSubject, Finding, Location, SubjectField};
    use crate::snapshot::{Allowance, OwnerRow, Pair, Rows};
    use crate::test_support::{declare_surface, initialise_and_track};

    /// Capacity points at the exact owner and subject row even when hand spacing differs.
    ///
    ///
    /// ´claim:report:unused-capacity-location-selects-exact-row´
    /// ´test:unit:unused-capacity-location-selects-exact-row´
    #[test]
    fn unused_capacity_location_selects_exact_row() {
        let text = "[ALPHA.\"labels.mints-well-formed\"]\nallowances = [\n { finding = \"duplicate_mint\", label = \"rule:transport:framing\", maximum = 1 },\n]\n[BETA.\"labels.mints-well-formed\"]\nallowances = [\n { finding    = \"duplicate_mint\", label = \"rule:transport:other\", maximum = 2 },\n]\n";
        let row = Allowance {
            subject: AllowanceSubject {
                finding: "duplicate_mint".into(),
                fields: BTreeMap::from([(
                    "label".into(),
                    SubjectField::Scalar("rule:transport:other".into()),
                )]),
            },
            maximum: 2,
        };
        let offset = allowance_row_offset(
            text,
            &Pair::singleton("BETA", "labels.mints-well-formed"),
            &row,
        );
        assert_eq!(offset, text.rfind("{ finding").expect("second row"));

        let quoted = "[\"DEMO-CONCEPT\".\"labels.refused-patterns\"]\nallowances = [\n  { finding = \"refused_word\", text = \"cargo\", maximum = 2 },\n]\n";
        let refused_row = Allowance {
            subject: AllowanceSubject {
                finding: "refused_word".into(),
                fields: BTreeMap::from([("text".into(), SubjectField::Scalar("cargo".into()))]),
            },
            maximum: 2,
        };
        assert_eq!(
            allowance_row_offset(
                quoted,
                &Pair::singleton("DEMO-CONCEPT", "labels.refused-patterns"),
                &refused_row,
            ),
            quoted.find("{ finding").expect("quoted row")
        );

        for text in [
            "# preface\nBETA = { 'labels.mints-well-formed' = { allowances = [] } }\n",
            "# preface\nBETA.'labels.mints-well-formed'.allowances = []\n",
        ] {
            assert_eq!(
                allowance_row_offset(
                    text,
                    &Pair::singleton("BETA", "labels.mints-well-formed"),
                    &row
                ),
                text.find("BETA").expect("owner location")
            );
        }
    }

    fn declared_package_fixture(extra: &[Pair], root_unique: bool) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("temporary directory");
        for (path, text) in [
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"vendor/member\", \"packages/interchange\"]\n",
            ),
            ("src/lib.rs", "pub fn root() {}\n"),
            ("README.md", "## Root · `sec:demo:root`\n"),
            (
                "vendor/member/Cargo.toml",
                "[package]\nname = \"member-crate\"\nversion = \"0.1.0\"\n",
            ),
            (
                "vendor/member/src/lib.rs",
                "// ´todo:unit:orphan´\n// TODO keep vendor code unchanged\n// TODO !!!\n/** vendor test\nacross two lines */\n#[test]\nfn bare() {}\nmod nested { #[test] fn bare() {} }\n",
            ),
            (
                "packages/interchange/Cargo.toml",
                "[package]\nname = \"interchange-crate\"\nversion = \"0.1.0\"\n",
            ),
            (
                "packages/interchange/src/lib.rs",
                "// (´[ROOT-sec:demo:root]´)\npub fn cite() {}\n",
            ),
        ] {
            let file = root.path().join(path);
            fs::create_dir_all(file.parent().expect("fixture parent")).expect("fixture directory");
            fs::write(file, text).expect("fixture source");
        }
        let partitions: Vec<_> = [
            ("root", "ROOT", "( %s\"Cargo.toml\" / %s\"README.md\" / %s\"src\" [ \"/\" *VCHAR ] / %s\".linter\" [ \"/\" *VCHAR ] )"),
            ("vendor", "VENDOR", "( %s\"vendor/member/Cargo.toml\" / %s\"vendor/member/src/lib.rs\" )"),
            ("interchange", "INTERCHANGE", "%s\"packages/interchange\" [ \"/\" *VCHAR ]"),
        ].into_iter().map(|(name, owner, pattern)| OwnerRow {
            name: name.to_owned(), owner: owner.to_owned(),
            pattern: AbnfPattern::parse(pattern).expect("partition pattern"),
        }).collect();
        let mut policies = Vec::new();
        for owner in ["ROOT", "VENDOR", "INTERCHANGE"] {
            policies.push(Pair::singleton(owner, "labels.mints-well-formed"));
            if owner != "ROOT" || root_unique {
                policies.push(Pair::singleton(owner, "labels.mints-unique"));
                policies.push(Pair::singleton(owner, "labels.citations-local-resolve"));
            }
        }
        policies.push(Pair::singleton(
            "INTERCHANGE",
            "labels.citations-import-form",
        ));
        policies.push(Pair::singleton(
            "INTERCHANGE",
            "labels.citations-imported-resolve",
        ));
        policies.extend_from_slice(extra);
        declare_surface(root.path(), &partitions, &policies);
        fs::write(root.path().join(".linter/environments.toml"),
            "namespace = \"org.example.linter.environments\"\nversion = [1, 0, 0]\nenvironments = [{ environment = \"Section\", kind = \"sec\" }]\n")
            .expect("section environment");
        let owners_path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&owners_path).expect("owners document");
        fs::write(
            owners_path,
            owners.replace(
                "may_cite = []",
                "may_cite = [{ owner = \"INTERCHANGE\", target = \"ROOT\" }]",
            ),
        )
        .expect("citation reach");
        initialise_and_track(root.path());
        root
    }

    /// Serial and parallel reads agree on test order, failures and macro counts across 34 Rust files with 600 nested parentheses each.
    /// Unchanged bytes reuse one Rust parse and changed bytes replace it.
    ///
    /// # Panics
    /// Panics only if the fixed fixture cannot be prepared or its planned source is absent.
    ///
    /// ´claim:application:prepared-test-facts-track-current-bytes´
    /// ´test:unit:prepared-test-facts-track-current-bytes´
    #[test]
    fn prepared_test_facts_track_current_bytes() {
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(compare_prepared_reads)
            .expect("start the caller with the ordinary main stack")
            .join()
            .expect("complete both schedules");
    }

    fn write_nested_inputs(root: &std::path::Path) {
        let nested = format!(
            "cases! {{ #[test] fn sample() {{ {}1{} }} }}",
            "(".repeat(600),
            ")".repeat(600)
        );
        for number in 0..34 {
            let path = format!("vendor/member/src/input{number}.rs");
            fs::write(root.join(path), &nested).expect("write source");
        }
    }

    fn compare_prepared_reads() {
        let fixture =
            declared_package_fixture(&[Pair::singleton("VENDOR", "profile.tests-conform")], true);
        write_nested_inputs(fixture.path());
        crate::test_support::track_all(fixture.path());
        let plan = super::execution_plan(
            fixture.path(),
            crate::snapshot::configuration(fixture.path()),
        );
        let sources = plan.profiles().sources();
        let source = sources
            .iter()
            .find(|source| source.path().ends_with("vendor/member/src/lib.rs"))
            .expect("planned vendor source");
        let path = source.path();
        let compare = |workers| {
            let mut facts =
                crate::source_facts::SourceFacts::new(sources, plan.profiles().constant_sources());
            facts.workers = workers;
            let recorded = crate::observation::record_operation(
                super::observation_profile("check"),
                crate::observation::Entry::LibraryPlan,
                |_| {
                    crate::census::take_planned_census_prepared(fixture.path(), sources, &mut facts)
                },
            );
            let (census, findings) = recorded.value;
            let stages = &recorded.observation.stages;
            let batches = stages
                .iter()
                .filter(|stage| stage.name == "reader.rust.batch")
                .count();
            assert_eq!(batches, usize::from(workers > 1));
            assert!(
                recorded.observation.detail_complete,
                "{workers} threads: {:?}",
                recorded.observation.loss
            );
            let attempts: u64 = stages
                .iter()
                .filter_map(|stage| {
                    stage
                        .counts
                        .get(&crate::observation::WorkCounter::ParseRustAttempts)
                })
                .sum();
            assert_eq!(attempts, facts.parse_count() as u64 + 32);

            (census.tests().to_vec(), findings, facts.parse_count())
        };
        let missing = fixture.path().join("vendor/member/src/input0.rs");
        let broken = fixture.path().join("vendor/member/src/input1.rs");
        fs::remove_file(&missing).expect("remove one input");
        fs::write(&broken, "fn incomplete(").expect("break another input");
        let serial = compare(1);
        assert!(serial.0.len() >= 32);
        assert_eq!(serial.1.len(), 2);
        assert_eq!(compare(4), serial);
        fs::write(&missing, "").expect("restore input");
        fs::write(&broken, "").expect("repair input");
        let original = fs::read_to_string(fixture.path().join(path)).expect("fixture source");
        let mut facts =
            crate::source_facts::SourceFacts::new(sources, plan.profiles().constant_sources());
        assert_eq!(
            facts
                .tests(source.package(), path, &original)
                .expect("first extraction")
                .len(),
            2
        );
        assert_eq!(
            facts
                .tests(source.package(), path, &original)
                .expect("reused extraction")
                .len(),
            2
        );
        assert_eq!(facts.parse_count(), 1);
        let changed = format!("{original}\n// changed\n");
        assert_eq!(
            facts
                .tests(source.package(), path, &changed)
                .expect("changed extraction")
                .len(),
            2
        );
        assert_eq!(facts.parse_count(), 2);
        fs::remove_file(fixture.path().join(path)).expect("remove fixture source");
        let (census, findings) = crate::census::take_planned_census_prepared(
            fixture.path(),
            std::slice::from_ref(source),
            &mut facts,
        );
        assert_eq!(census.files_scanned(), 0);
        assert!(matches!(
            findings.as_slice(),
            [crate::finding::Finding::TraversalFailure { .. }]
        ));
        assert_eq!(facts.parse_count(), 2);
    }

    /// The definition owner depends on the completeness of foreign consumers.
    ///
    /// # Panics
    /// Panics if a missing foreign source permits a graph judgment.
    /// ´test:unit:foreign-selection-failure-blocks-label-comparison´
    #[test]
    fn foreign_selection_failure_blocks_label_comparison() {
        let root = declared_package_fixture(&[], true);
        let plan = super::execution_plan(root.path(), crate::snapshot::configuration(root.path()));
        let pair = Pair::singleton("ROOT", "labels.citations-local-resolve");
        let route = plan.control_write().observation(&pair).expect("graph");
        let failure = Finding::DataCitationAbsentFile {
            path: "vendor/lost.toml".into(),
            owner: "VENDOR".into(),
            entry: "edges".into(),
            location: crate::finding::Location::new(".linter/policy-data-citations.toml", "", 0),
        };
        assert!(!crate::control::allowance_route_complete(
            &route,
            std::iter::once(&failure)
        ));
    }

    /// The graph retains the failure when the notice pass alone loses its source.
    ///
    /// # Panics
    /// Panics if the fixture cannot be prepared or the failed read is lost.
    /// ´test:unit:notice-read-survives-a-later-success´
    #[test]
    fn notice_read_survives_a_later_success() {
        let root =
            declared_package_fixture(&[Pair::singleton("VENDOR", "profile.tests-conform")], true);
        let plan = super::execution_plan(root.path(), crate::snapshot::configuration(root.path()));
        let path = root.path().join("vendor/member/src/lib.rs");
        let bytes = fs::read(&path).expect("source");
        let mut facts = crate::source_facts::SourceFacts::new(
            plan.profiles().sources(),
            plan.profiles().constant_sources(),
        );
        let super::CodeInventory {
            findings: failures, ..
        } = super::label_code_surface_unobserved(&plan, &mut facts, || {
            fs::remove_file(&path).expect("interrupt read");
            let result = super::take_planned_todo_census(root.path(), plan.profiles().comments());
            fs::write(&path, bytes).expect("restore before citation read");
            result
        });
        assert!(
            matches!(failures.as_slice(), [crate::finding::Finding::TraversalFailure { path, .. }] if path.ends_with("lib.rs")),
            "{failures:?}"
        );
    }

    /// The matrix owner can publish a test whose source owner leaves test checks off.
    ///
    /// # Panics
    /// Panics if the fixture fails or the generated matrix fails its own check.
    ///
    /// ´claim:report:a-matrix-keeps-tests-outside-the-profile´
    /// ´test:unit:a-matrix-keeps-tests-outside-the-profile´
    #[test]
    fn a_matrix_keeps_tests_outside_the_profile() {
        let root = declared_package_fixture(
            &[
                Pair::singleton("ROOT", "profile.tests-conform"),
                Pair::singleton("ROOT", "projection.test-matrices-current"),
            ],
            true,
        );
        let path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&path).expect("owners");
        let directory = "vendor/member/src";
        let owners = owners.replace(
            "README.md",
            &format!(r#"README.md\" / %s\"{directory}/README.md"#),
        );
        fs::write(path, owners).expect("split the package");
        fs::write(
            root.path().join(directory).join("lib.rs"),
            "/// It works.\n/// ´test:unit:works´\n#[test]\nfn works() {}\n\n#[test]\nfn parses_URL() {}\n",
        )
        .expect("tests");
        let plan = super::execution_plan(root.path(), crate::snapshot::configuration(root.path()));
        let written = super::project_with_plan(&plan, true);
        assert_eq!(written.failures, 0, "{:?}", written.findings);
        let matrix = fs::read_to_string(root.path().join(directory).join("README.md"))
            .expect("written matrix");
        assert!(matrix.contains("test:unit:works"));
        let omission = "1 test omitted because its name gives no label.";
        assert!(matrix.contains(omission), "{matrix}");
        let report = check(root.path());
        assert!(report.findings.is_empty(), "{:?}", report.findings);

        let readme = root.path().join(directory).join("README.md");
        fs::write(
            root.path().join(directory).join("lib.rs"),
            "#[test]\nfn parses_URL() {}\n",
        )
        .expect("only omitted");
        assert!(!check(root.path()).findings.is_empty());
        for _ in 0..2 {
            let plan =
                super::execution_plan(root.path(), crate::snapshot::configuration(root.path()));
            let written = super::project_with_plan(&plan, true);
            assert_eq!(written.failures, 0, "{:?}", written.findings);
            let text = fs::read_to_string(&readme).expect("matrix");
            assert!(text.ends_with(&format!("\n{omission}\n")), "{text}");
            assert!(check(root.path()).findings.is_empty());
        }
    }

    /// Only the table owner can supply a missing row, even when the heading
    /// belongs to a different owner.
    ///
    /// # Panics
    /// Panics if the fixture fails or the document decides the outline check.
    ///
    /// ´claim:report:the-table-owner-answers-for-missing-rows´
    /// ´test:unit:the-table-owner-answers-for-missing-rows´
    #[test]
    fn the_table_owner_answers_for_missing_rows() {
        for active in ["VENDOR", "ROOT"] {
            let root = declared_package_fixture(
                &[
                    Pair::singleton(active, "labels.mints-kind-conform"),
                    Pair::singleton(active, "labels.heads-conform"),
                    Pair::singleton(active, "labels.outlines-conform"),
                ],
                true,
            );
            let path = root.path().join(".linter/owners.toml");
            let owners = fs::read_to_string(&path).expect("owners");
            let owners = owners.replace(
                "vendor/member/src/lib.rs",
                r#"vendor/member/src/lib.rs\" / %s\"doc.md"#,
            );
            fs::write(path, owners).expect("document partition");
            fs::write(
                root.path().join("doc.md"),
                "# First · `sec:a:first`\n\n## Next · `sec:a:next`\n",
            )
            .expect("document");
            fs::write(
                root.path().join("README.md"),
                "| Head | Document | Head title |\n|---|---|---|\n\
                 | ``sec:a:first`` | ``doc.md`` | Wrong |\n| bad | bad | bad |\n",
            )
            .expect("outline");
            initialise_and_track(root.path());
            let report = check(root.path());
            for code in [
                "unclaimed_head",
                "stale_head_title",
                "malformed_tracking_row",
            ] {
                let found = report
                    .findings
                    .iter()
                    .find(|item| item.finding.code() == code);
                assert_eq!(found.is_some(), active == "ROOT", "{code} for {active}");
                if let Some(item) = found {
                    let location = item.finding.primary_location().expect("table row");
                    assert_eq!(location.path(), std::path::Path::new("README.md"));
                }
            }
        }
    }

    /// Moving a test source across the partition changes who checks and
    /// repairs it while the manifest stays put.
    ///
    /// # Panics
    /// Panics if the fixture cannot be prepared or the wrong owner checks the file.
    ///
    /// ´claim:report:a-file-selects-its-own-profiles´
    /// ´test:unit:a-source-can-subscribe-without-its-package´
    #[test]
    fn a_source_can_subscribe_without_its_package() {
        for active in ["VENDOR", "ROOT"] {
            let root = declared_package_fixture(
                &[
                    Pair::singleton(active, "profile.tests-conform"),
                    Pair::singleton(active, "profile.todos-conform"),
                    Pair::singleton(active, "profile.claims-conform"),
                ],
                true,
            );
            let path = root.path().join(".linter/owners.toml");
            let owners = fs::read_to_string(&path).expect("owners");
            let file = "vendor/member/src/lib.rs";
            let owners = owners.replace(file, "vendor/member/unused.rs");
            let owners = owners.replace("README.md", &format!(r#"README.md\" / %s\"{file}"#));
            fs::write(path, owners).expect("split the package");
            let plan =
                super::execution_plan(root.path(), crate::snapshot::configuration(root.path()));
            let report = super::check_with_plan(&plan);
            let selected = active == "ROOT";
            assert_eq!(report.profile.covered, if selected { 2 } else { 0 });
            assert_eq!(report.claim.covered, report.profile.covered);
            for code in [
                "missing_inventory_label",
                "missing_claim_statement",
                "orphan_todo_label",
            ] {
                assert_eq!(
                    report
                        .findings
                        .iter()
                        .any(|item| item.finding.code() == code),
                    selected,
                    "{code} for {active}"
                );
            }
            let preview = super::fix_with_plan(&plan, true);
            assert_eq!(preview.outcome.covered, report.profile.covered);
            assert!(preview.findings.iter().all(|item| matches!(
                &item.finding,
                Finding::UnfixableStandardPlace { owner, .. } if owner == "ROOT"
            )));
        }
    }

    /// Manifest owners supply citation prerequisites. File owners select the
    /// profiles and appear in repair findings.
    ///
    /// # Panics
    ///
    /// Panics only if the fixed fixture cannot be written or its check fails.
    ///
    /// ´claim:report:declared-package-owners-select-profiles-and-cited-pairs´
    /// ´test:unit:declared-package-owners-select-profiles-and-cited-pairs´
    #[test]
    fn declared_package_owners_select_profiles_and_cited_pairs() {
        let root = declared_package_fixture(&[], true);
        let report = check(root.path());
        assert!(report.findings.is_empty(), "{:#?}", report.findings);
        assert_eq!(report.profile.files_scanned, 0);
        assert_eq!(report.todo.files_scanned, 0);
        assert_eq!(report.legacy.files_scanned, 0);
        assert_eq!(report.constant.files_scanned, 0);
        assert_eq!(report.claim.covered, 0);
        let plan = super::execution_plan(root.path(), crate::snapshot::configuration(root.path()));
        let adoption = plan.labels().adoption();
        let vendor = root.path().join("vendor/member/src/lib.rs");
        let before = fs::read(&vendor).expect("vendor bytes");
        for fixed in [
            super::fix_with_plan(&plan, false),
            super::fix_todo_with_plan(&plan, false),
        ] {
            assert_eq!(fixed.outcome.covered, 0);
            assert_eq!(fixed.outcome.files_changed, 0);
            assert!(fixed.findings.is_empty(), "{:#?}", fixed.findings);
        }
        assert_eq!(fs::read(&vendor).expect("vendor bytes"), before);
        assert_eq!(adoption.owner_of(std::path::Path::new("")).as_str(), "ROOT");
        assert_eq!(
            adoption
                .owner_of(std::path::Path::new("vendor/member"))
                .as_str(),
            "VENDOR"
        );

        let root =
            declared_package_fixture(&[Pair::singleton("VENDOR", "profile.tests-conform")], true);
        let report = check(root.path());
        assert_eq!(report.profile.covered, 2);
        assert_eq!(report.todo.files_scanned, 0);
        assert_eq!(report.legacy.files_scanned, 0);
        assert_eq!(report.constant.files_scanned, 0);
        assert_eq!(report.claim.covered, 0);

        let plan = super::execution_plan(root.path(), crate::snapshot::configuration(root.path()));
        let fixed = super::fix_with_plan(&plan, true);
        assert_eq!(fixed.outcome.covered, 2);
        assert_eq!(super::fix_todo_with_plan(&plan, true).outcome.covered, 0);
        assert!(fixed.findings.iter().any(|item| matches!(&item.finding,
            Finding::UnfixableStandardPlace { owner, .. } if owner == "VENDOR")));

        let root = declared_package_fixture(
            &[
                Pair::singleton("VENDOR", "profile.tests-conform"),
                Pair::singleton("VENDOR", "profile.todos-conform"),
                Pair::singleton("VENDOR", "profile.claims-conform"),
            ],
            true,
        );
        let report = check(root.path());
        let plan = super::execution_plan(root.path(), crate::snapshot::configuration(root.path()));
        let fixed = super::fix_todo_with_plan(&plan, true);
        assert_eq!(fixed.outcome.covered, 1);
        assert!(fixed.findings.iter().any(|item| matches!(&item.finding,
            Finding::UnderivableAssetName { owner, .. } if owner == "VENDOR")));
        for code in [
            "missing_inventory_label",
            "colliding_derivation",
            "missing_claim_statement",
            "orphan_todo_label",
        ] {
            assert!(
                report
                    .findings
                    .iter()
                    .any(|item| item.finding.code() == code),
                "missing {code}: {:#?}",
                report.findings
            );
        }
        for item in &report.findings {
            match &item.finding {
                Finding::MissingInventoryLabel { owner, .. }
                | Finding::CollidingDerivation { owner, .. }
                | Finding::MissingClaimStatement { owner, .. } => assert_eq!(owner, "VENDOR"),
                _ => {}
            }
        }
        for code in ["missing_inventory_label", "missing_claim_statement"] {
            assert!(
                report.findings.iter().any(|item| {
                    item.finding.code() == code
                        && !item.message.contains("burn --append")
                        && matches!(item.repair, crate::Repair::Edit { .. })
                }),
                "check offers a repair before any allowance for {code}"
            );
        }
    }

    /// Missing prerequisites retain the declared root and citing owner names.
    ///
    /// # Panics
    ///
    /// Panics only if the fixed fixture cannot be written or its assertion fails.
    ///
    /// ´claim:report:missing-cited-pairs-name-the-declared-root´
    /// ´test:unit:missing-cited-pairs-name-the-declared-root´
    #[test]
    fn missing_cited_pairs_name_the_declared_root() {
        let root = declared_package_fixture(&[], false);
        let report = check(root.path());
        let messages: Vec<_> = report
            .findings
            .iter()
            .map(|item| item.finding.to_string())
            .collect();
        assert!(messages.iter().any(|message| message.contains("INTERCHANGE : labels.citations-imported-resolve: missing cited-owner pair ROOT : labels.mints-unique")), "{messages:#?}");
        assert!(
            messages
                .iter()
                .all(|message| !message.contains("pair index")),
            "{messages:#?}"
        );
    }

    /// A near miss in a file whose name contains a literal percent is counted
    /// against its pair and prints the percent in the reversible display.
    ///
    /// # Panics
    ///
    /// Panics only if the fixed temporary fixture cannot be written or read.
    ///
    /// ´claim:report:a-finding-in-a-file-named-with-a-percent-is-attributed-to-its-pair´
    /// ´test:unit:a-finding-in-a-file-named-with-a-percent-is-attributed-to-its-pair´
    #[test]
    fn a_finding_in_a_file_named_with_a_percent_is_attributed_to_its_pair() {
        let root = tempfile::tempdir().expect("temporary directory");
        for (path, text) in [
            ("packages/orchard/a%41.md", "Nearly (`Sec:demo:head`).\n"),
            ("packages/quince/plain.md", "Nothing stands here.\n"),
        ] {
            let file = root.path().join(path);
            fs::create_dir_all(file.parent().expect("a parent directory"))
                .expect("fixture directory");
            fs::write(file, text).expect("fixture source");
        }
        initialise_and_track(root.path());

        let partitions = [
            OwnerRow {
                name: "orchard-package".to_owned(),
                owner: "ORCHARD".to_owned(),
                pattern: AbnfPattern::parse("%s\"packages/orchard\" [ \"/\" *VCHAR ]")
                    .expect("orchard pattern"),
            },
            OwnerRow {
                name: "quince-package".to_owned(),
                owner: "QUINCE".to_owned(),
                pattern: AbnfPattern::parse("%s\"packages/quince\" [ \"/\" *VCHAR ]")
                    .expect("quince pattern"),
            },
        ];
        let policies = [
            Pair::singleton("ORCHARD", "labels.mints-well-formed"),
            Pair::singleton("QUINCE", "labels.mints-well-formed"),
        ];
        declare_surface(root.path(), &partitions, &policies);

        let report = check(root.path());
        let near_misses: Vec<_> = report
            .findings
            .iter()
            .filter_map(|reported| match &reported.finding {
                Finding::NearMiss { location, .. } => Some(location),
                _ => None,
            })
            .collect();
        assert_eq!(near_misses.len(), 1);
        assert!(
            near_misses[0]
                .to_string()
                .starts_with("packages/orchard/a%2541.md:")
        );

        let json = serde_json::to_value(&report).expect("serializable report");
        let activations = &json["configuration"]["activations"];
        assert_eq!(activations[0]["owner"], "ORCHARD");
        assert_eq!(activations[0]["findings"], 1);
        assert_eq!(activations[1]["owner"], "QUINCE");
        assert_eq!(activations[1]["findings"], 0);
    }

    /// A declared surface opening inside a component counts every participating
    /// path under its containing directory, including a different file name,
    /// because reach locates the census rather than filtering it by admission.
    ///
    /// # Panics
    ///
    /// Panics only if the fixed temporary fixture cannot be written or read.
    ///
    /// ´claim:report:a-surface-reach-counts-the-paths-under-a-partial-opening´
    /// ´test:unit:a-surface-reach-counts-the-paths-under-a-partial-opening´
    #[test]
    fn a_surface_reach_counts_the_paths_under_a_partial_opening() {
        let root = tempfile::tempdir().expect("temporary directory");
        fs::create_dir(root.path().join("docs")).expect("docs directory");
        for name in ["readme.md", "reader.md", "other.md"] {
            fs::write(root.path().join("docs").join(name), "A source.\n").expect("fixture source");
        }

        let partitions = [OwnerRow {
            name: "all".to_owned(),
            owner: "PROJECTA".to_owned(),
            pattern: AbnfPattern::parse("*PATHCHAR").expect("partition pattern"),
        }];
        let policies = [Pair::singleton("PROJECTA", "legacy.section-references")];
        declare_surface(root.path(), &partitions, &policies);
        fs::write(
            root.path().join(".linter/lists.toml"),
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"legacy.section-references\"]\npath_counts = []\n",
        )
        .expect("list document");
        fs::write(
            root.path()
                .join(".linter/policy-legacy-section-references.toml"),
            "namespace = \"class.linter.policy.legacy.section-references\"\nversion = [1, 0, 0]\n\n[owners.PROJECTA]\nprose = '%s\"docs/re\" *VCHAR'\n",
        )
        .expect("surface document");
        initialise_and_track(root.path());

        let report = check(root.path());
        let json = serde_json::to_value(&report).expect("serializable report");
        let activations = &json["configuration"]["activations"];
        assert_eq!(activations[0]["policy"], "legacy.section-references");
        assert_eq!(activations[0]["surface_paths"], 3);
    }

    /// Typed rows admit subject occurrences per owner-policy pair across files; maintenance findings admit none.
    ///
    /// ´claim:report:typed-allowances-count-subjects-per-pair´
    /// ´test:unit:typed-allowances-count-subjects-per-pair´
    #[test]
    fn typed_allowances_count_subjects_per_pair() {
        let finding = Finding::UnresolvedCitation {
            label: crate::Label::parse("rule:transport:framing").expect("label"),
            location: Location::new("one.md", "A citation.\n", 0),
            imported: None,
            inactive_prose: false,
        };
        let mut external = finding.clone();
        if let Finding::UnresolvedCitation { imported, .. } = &mut external {
            *imported = Some((
                "VENDOR".into(),
                crate::label::Prefix::parse("VENDOR").expect("prefix"),
            ));
        }
        assert_eq!(
            super::EmittingPolicy::of(&external),
            Some("labels.citations-imported-resolve")
        );
        let subject = finding.allowance_subject().expect("subject");
        let pair = Pair::singleton("PROJECTA", "labels.citations-local-resolve");
        let other = Pair::singleton("PROJECTB", "labels.citations-local-resolve");
        let rows = Rows::Allowances(vec![Allowance {
            subject: subject.clone(),
            maximum: 2,
        }]);
        let lists = BTreeMap::from([(pair.clone(), rows.clone()), (other.clone(), rows)]);
        let mut seen = BTreeMap::new();
        let dispositions: Vec<_> = (0..3)
            .map(|_| subject_is_tolerated(&pair, &finding, &lists, &mut seen))
            .collect();
        assert_eq!(dispositions, [true, true, false]);
        assert!(subject_is_tolerated(&other, &finding, &lists, &mut seen));
        let moved = Finding::UnresolvedCitation {
            label: crate::Label::parse("rule:transport:framing").expect("label"),
            location: Location::new("other.md", "A citation.\n", 0),
            imported: None,
            inactive_prose: false,
        };
        assert_eq!(moved.allowance_subject(), Some(subject.clone()));
        let capacity = Finding::UnusedAllowanceCapacity {
            root: ".".into(),
            owner: pair.owner.clone(),
            policy: pair.policy.clone(),
            subject,
            maximum: 2,
            observed: 1,
            location: Location::new(".linter/lists.toml", "allowances = []\n", 0),
        };
        assert!(!subject_is_tolerated(&pair, &capacity, &lists, &mut seen));
    }

    /// Typed refused subjects consume capacity per owner and remain stable on movement.
    ///
    /// ´claim:application:refused-maintenance-table´
    /// ´test:unit:refused-maintenance-table´
    #[test]
    fn refused_maintenance_table() {
        let pair = Pair::singleton("PROJECTA", "labels.refused-patterns");
        let other = Pair::singleton("PROJECTB", "labels.refused-patterns");
        let cases = [
            (
                Finding::RefusedWord {
                    text: "commit".into(),
                    location: Location::new("one.md", "commit", 0),
                },
                3,
            ),
            (
                Finding::RefusedWord {
                    text: "workspace".into(),
                    location: Location::new("one.md", "workspace", 0),
                },
                1,
            ),
            (
                Finding::RefusedWord {
                    text: "upstream".into(),
                    location: Location::new("one.md", "upstream", 0),
                },
                5,
            ),
            (
                Finding::RefusedPath {
                    text: "target/name".into(),
                    location: Location::new("one.md", "target/name", 0),
                },
                1,
            ),
            (
                Finding::RefusedDate {
                    text: "October 2021".into(),
                    location: Location::new("one.md", "October 2021", 0),
                },
                1,
            ),
            (
                Finding::RefusedPattern {
                    pattern: "compiler-code".into(),
                    text: "E0123".into(),
                    location: Location::new("one.md", "E0123", 0),
                },
                1,
            ),
        ];
        let rows: Vec<_> = cases
            .iter()
            .map(|(finding, maximum)| Allowance {
                subject: finding.allowance_subject().expect("typed subject"),
                maximum: *maximum,
            })
            .collect();
        let lists = BTreeMap::from([
            (pair.clone(), Rows::Allowances(rows.clone())),
            (other.clone(), Rows::Allowances(rows)),
        ]);
        let mut seen = BTreeMap::new();
        for (finding, maximum) in &cases {
            assert_eq!(
                super::EmittingPolicy::of(finding),
                Some("labels.refused-patterns")
            );
            for _ in 0..*maximum {
                assert!(subject_is_tolerated(&pair, finding, &lists, &mut seen));
            }
            assert!(!subject_is_tolerated(&pair, finding, &lists, &mut seen));
            assert!(subject_is_tolerated(&other, finding, &lists, &mut seen));
        }
        let moved = Finding::RefusedWord {
            text: "commit".into(),
            location: Location::new("elsewhere.md", "commit", 0),
        };
        assert_eq!(moved.allowance_subject(), cases[0].0.allowance_subject());
    }
}
