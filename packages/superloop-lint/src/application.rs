// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Application orchestration behind the stable report protocol.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`two_policies_on_one_empty_owner_make_one_advisory`] |  | — |
//! | [`unused_capacity_location_selects_exact_row`] | report | Capacity points at the exact owner and subject row even when hand spacing differs. |
//! | [`prepared_test_facts_track_current_bytes`] | application | A compiled plan supplies source demand; unchanged bytes reuse one Rust parse and changed bytes replace it. A compiled plan supplies source demand; unchanged bytes reuse one Rust parse, changed bytes replace it, and failed reads remain visible. |
//! | [`declared_package_owners_select_profiles_and_cited_pairs`] | report | Declared package owners satisfy imported dependencies and select profile censuses, even when their names differ from the workspace crate names. A file-list partition attributes the member through its manifest; both fix profiles leave its bytes untouched while inactive and report its declared owner when an active sweep refuses a block documentation comment. |
//! | [`missing_cited_pairs_name_the_declared_root`] | report | Missing prerequisites retain the declared root and citing owner names. |
//! | [`a_finding_in_a_file_named_with_a_percent_is_attributed_to_its_pair`] | report | A near miss in a file whose name contains a literal percent is counted against its pair and prints the percent in the reversible display. |
//! | [`a_surface_reach_counts_the_paths_under_a_partial_opening`] | report | A declared surface opening inside a component counts every participating path under its containing directory, including a different file name, because reach locates the census rather than filtering it by admission. |
//! | [`typed_allowances_count_subjects_per_pair`] | report | Typed rows admit subject occurrences per owner-policy pair across files; legacy rows and maintenance findings admit none. |
//! | [`refused_maintenance_table`] | application | Typed refused subjects consume capacity per owner and remain stable on movement. |

mod assemble;
mod burn;
mod check;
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
use std::fs;
use std::path::{Path, PathBuf};

use crate::assembly::{Assembly, part_duplicate_mints, verify_assembly, write_assembly};
use crate::burn::{BurnCensus, BurnList, RegisterRow, census, census_domain_of_policy, verify};
use crate::census::take_planned_census;
use crate::claim::analyze_claims;
use crate::code::{CodeSurface, take_planned_code_citations};
use crate::constant::{
    CoveredConstant, analyze_constants, take_planned_constant_census, write_pins,
};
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
use crate::workspace::Package;

const fn policy_attribution(policy: &str) -> Attribution<'_> {
    Attribution {
        policy: Dimension::Name(policy),
        owner: Dimension::Clear,
    }
}

/// Keep source attribution beside each finding without adding it to its hash or JSON.
fn extend_findings(
    findings: &mut Vec<Finding>,
    producers: &mut Vec<Option<&'static str>>,
    segment: Vec<Finding>,
    producer: Option<&'static str>,
) {
    producers.extend(std::iter::repeat_n(producer, segment.len()));
    findings.extend(segment);
}

// Label resolution still needs code mints and their owned commentary places
// outside an activated inventory profile. Covering supplies that vocabulary;
// only the selected profile runs above judge or count inventory conformance.
fn label_code_surface_prepared(
    plan: &ExecutionPlan,
    facts: &mut crate::source_facts::SourceFacts,
) -> (CodeSurface, Vec<Finding>) {
    {
        let observation_span = crate::observation_span!("check.code.harvest");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        label_code_surface_unobserved(plan, facts)
    }
}

fn label_code_surface_unobserved(
    plan: &ExecutionPlan,
    facts: &mut crate::source_facts::SourceFacts,
) -> (CodeSurface, Vec<Finding>) {
    let packages = plan.workspace().packages();
    let (tests, mut findings) =
        crate::census::take_planned_census_prepared(plan.root(), plan.profiles().sources(), facts);
    let (assets, _) = cover(packages, &tests);
    let (todos, _) = take_planned_todo_census(plan.root(), plan.profiles().sources());
    let (notices, _) = cover_todos(packages, &todos);
    let (_, claims, _) = analyze_claims(&assets, &[]);
    let (citations, code_findings) =
        take_planned_code_citations(plan.root(), plan.profiles().sources(), &assets);
    findings.extend(code_findings);
    (
        CodeSurface::default()
            .with_tests(&assets)
            .with_notices(&notices)
            .with_claims(&claims)
            .with_citations(citations),
        findings,
    )
}

fn selected_claim_assets(plan: &ExecutionPlan, assets: &[CoveredAsset]) -> Vec<CoveredAsset> {
    let sources = plan.profiles().sources_for(
        "profile.claims-conform",
        plan.activations(),
        plan.labels().adoption(),
    );
    assets
        .iter()
        .filter(|asset| {
            sources
                .iter()
                .any(|source| source.path() == asset.test().path())
        })
        .cloned()
        .collect()
}

fn attribute_profile_owners(
    findings: &mut [Finding],
    packages: &[Package],
    adoption: &crate::adoption::Adoption,
) {
    for finding in findings {
        let (Finding::MissingInventoryLabel { owner, .. }
        | Finding::WrongInventoryLabel { owner, .. }
        | Finding::CollidingDerivation { owner, .. }
        | Finding::MisplacedInventoryLabel { owner, .. }
        | Finding::UnderivableAssetName { owner, .. }
        | Finding::UnfixableStandardPlace { owner, .. }
        | Finding::MissingClaimLabel { owner, .. }
        | Finding::DefectiveClaimLine { owner, .. }
        | Finding::DuplicateClaimMint { owner, .. }
        | Finding::UnresolvedClaimCitation { owner, .. }) = finding
        else {
            continue;
        };
        if let Some(package) = packages.iter().find(|package| package.name() == owner) {
            *owner = adoption.owner_of(package.directory()).as_str().to_owned();
        }
    }
}

pub fn harvest_citations(root: &Path) -> Vec<CitedEdge> {
    let Ok(plan) = ExecutionPlan::compile(root, configuration(root)) else {
        return Vec::new();
    };
    harvest_citations_with_plan(&plan)
}

pub fn harvest_citations_with_plan(plan: &ExecutionPlan) -> Vec<CitedEdge> {
    let root = plan.root();
    let adoption = plan.labels().adoption();
    let (sources, _carrier_findings) = plan.labels().read(root);
    let (analysis, _) = analyze_selected(plan, &sources, &CodeSurface::default());

    cited_edges(adoption, &analysis)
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

#[expect(
    clippy::too_many_lines,
    reason = "the configuration checks retain their execution order"
)]
pub fn verify_configuration_with_guard(
    plan: WriteGuardPlan<'_>,
    citations: &[CitedEdge],
) -> (Option<ConfigurationCounts>, Vec<crate::finding::Finding>) {
    let root = plan.root();
    let snapshot = plan.snapshot();

    let corpus = plan.topology().corpus();
    let universe = corpus.base();
    let mut findings = corpus.findings().to_vec();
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
            let header_findings = conform(root, snapshot.spdx(), governed, &tolerated(SPDX_POLICY));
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
            let envelope_findings =
                crate::interchange::conform(root, enveloped, &tolerated(INTERCHANGE_POLICY));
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
            let censused = crate::reference::census(root, &lexicon, governed);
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
        assert_eq!(counts.activations[2].family.as_deref(), Some("first"));
        assert_eq!(counts.activations[3].family.as_deref(), Some("second"));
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
/// One source is read at most once. The local and imported citation programmes
/// are told apart by how the occurrence is written, which is a fact about the
/// source; reading it per finding would read one file once per finding standing
/// in it.
pub struct EmittingPolicy<'a> {
    /// The root the located sources stand under.
    root: &'a Path,
    /// Each source read so far, absent where it could not be read.
    sources: BTreeMap<PathBuf, Option<String>>,
}

impl<'a> EmittingPolicy<'a> {
    /// Open the join over one repository root.
    pub const fn new(root: &'a Path) -> Self {
        Self {
            root,
            sources: BTreeMap::new(),
        }
    }

    /// Resolve a producer declared at emission, falling back to an unambiguous variant join.
    pub fn of_with_producer(
        &mut self,
        finding: &Finding,
        producer: Option<&'static str>,
    ) -> Option<&'static str> {
        producer.or_else(|| self.of(finding))
    }

    /// The programme that emitted this finding, where exactly one does.
    pub fn of(&mut self, finding: &Finding) -> Option<&'static str> {
        if finding.primary_location().is_some_and(Location::is_data) {
            return Some(crate::subscribe::DATA_CITATIONS_POLICY);
        }
        match finding {
            Finding::NearMiss { .. } | Finding::UnpairedBacktick { .. } => {
                Some("labels.mints-well-formed")
            }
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
            Finding::UnresolvedCitation { location, .. } => {
                if self.imported(location) {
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
            | Finding::UnclaimedHead { .. }
            | Finding::DoublyClaimedHead { .. }
            | Finding::UnknownOutlineEntry { .. }
            | Finding::UntrackableDocument { .. }
            | Finding::MalformedTrackingRow { .. }
            | Finding::ParticipatingTrackingCell { .. } => Some("labels.outlines-conform"),
            Finding::ReachDeclarationDivergence { .. }
            | Finding::ReachDeclarationOmission { .. } => Some("owners.reach-conform"),
            Finding::MissingInventoryLabel { .. } | Finding::MisplacedInventoryLabel { .. } => {
                Some("profile.tests-conform")
            }
            Finding::OrphanTodoLabel { .. } => Some("profile.todos-conform"),
            Finding::OrphanLegacyLabel { .. } => Some("profile.legacy-conform"),
            Finding::MissingClaimLabel { .. }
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

    /// Whether the occurrence at a location is written as an import.
    fn imported(&mut self, location: &Location) -> bool {
        let source = self
            .sources
            .entry(location.path().to_path_buf())
            .or_insert_with(|| fs::read_to_string(self.root.join(location.path())).ok());

        source
            .as_ref()
            .and_then(|text| text.get(location.offset()..))
            .and_then(|suffix| suffix.chars().nth(1))
            == Some('[')
    }
}

/// Count every finding against the pair that produced it and return the report
/// positions admitted by fingerprint allowances.
///
/// A finding belongs to a pair when the pair's policy is the programme that
/// emitted it and the pair's owner is the owner whose share it stands in. What
/// neither half answers is counted once as unattributed rather than dropped, so
/// the entries and that tally together are the findings the report carries.
///
/// The carrier's own findings travel beside the analysis's because the report
/// joins the two in that order, and a tally over one of them would report a
/// pair as quiet about defects the run is going to print. The returned
/// positions index that joined order, which `CheckReport::new` repeats.
#[expect(
    clippy::too_many_lines,
    reason = "attribution and capacity share one final finding order"
)]
fn attribute_findings(
    plan: &ExecutionPlan,
    analysis: &Analysis,
    raised: &mut Vec<Finding>,
    producers: &[Option<&'static str>],
    mut counts: Option<&mut ConfigurationCounts>,
) -> BTreeSet<usize> {
    let mut tolerated = BTreeSet::new();
    let mut seen = BTreeMap::<(Pair, crate::finding::AllowanceSubject), u64>::new();

    let partition = plan.topology().partition();
    let mut join = EmittingPolicy::new(plan.root());

    for (index, finding) in raised.iter().chain(analysis.findings()).enumerate() {
        let producer = producers.get(index).copied().flatten();
        let attributed = join
            .of_with_producer(finding, producer)
            .zip(governing_owner(partition, finding));
        let pair = attributed.and_then(|(policy, owner)| {
            plan.snapshot()
                .policies()
                .iter()
                .find(|pair| pair.family.is_none() && pair.policy == policy && pair.owner == owner)
        });
        let admitted = pair.is_some_and(|pair| {
            subject_is_tolerated(pair, finding, plan.snapshot().lists(), &mut seen)
        });
        if admitted {
            tolerated.insert(index);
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
    let lists_text = fs::read_to_string(plan.root().join(&lists_path)).unwrap_or_default();
    let mut unused = Vec::new();
    for (pair, rows) in plan.snapshot().lists() {
        let Rows::Allowances(rows) = rows else {
            continue;
        };
        let Some(route) = plan.control_write().observation(pair) else {
            continue;
        };
        if !crate::control::allowance_route_complete(
            &route,
            raised.iter().chain(analysis.findings()),
        ) {
            continue;
        }
        for row in rows {
            let observed = row
                .subject
                .as_ref()
                .and_then(|subject| seen.get(&(pair.clone(), subject.clone())).copied())
                .unwrap_or_default();
            if row.maximum <= observed {
                continue;
            }
            let offset = allowance_row_offset(&lists_text, pair, row);
            unused.push(Finding::UnusedAllowanceCapacity {
                root: plan.root().display().to_string(),
                owner: pair.owner.clone(),
                policy: pair.policy.clone(),
                subject: row.subject.clone(),
                fingerprint: row.subject.is_none().then(|| row.fingerprint.clone()),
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
    let carrier_len = raised.len();
    let unused_len = unused.len();
    raised.extend(unused);
    tolerated
        .into_iter()
        .map(|index| {
            if index >= carrier_len {
                index + unused_len
            } else {
                index
            }
        })
        .collect()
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
                let matches = row.subject.as_ref().map_or_else(
                    || {
                        fields.get("fingerprint").and_then(toml::Value::as_str)
                            == Some(row.fingerprint.as_str())
                    },
                    |subject| {
                        fields.get("finding").and_then(toml::Value::as_str)
                            == Some(subject.finding.as_str())
                            && subject.fields.iter().all(|(name, value)| {
                                toml::Value::try_from(value).ok().as_ref() == fields.get(name)
                            })
                    },
                );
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
    *occurrence += 1;
    let Some(Rows::Allowances(rows)) = lists.get(pair) else {
        return false;
    };
    rows.iter()
        .find(|row| row.subject.as_ref() == Some(&subject))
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
        Finding::SpdxMultiplyIncluded { owner, .. }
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
    let adoption = plan.labels().adoption();
    let (sources, _carrier_findings) = plan.labels().read(plan.root());
    let (data, _) = crate::data_citation::collect_guard(plan);
    let analysis = crate::engine::analyze_with_data_policy(
        adoption,
        &sources,
        &CodeSurface::default(),
        None,
        None,
        &data,
    );

    verify_configuration_with_guard(plan, &cited_edges(adoption, &analysis))
}

fn verify_assemblies(
    root: &Path,
    publications: &crate::plan::PublicationPlan,
) -> (AssemblyCounts, Vec<Finding>) {
    let mut counts = AssemblyCounts::default();
    let mut findings = Vec::new();

    for run in publications.runs() {
        let assembly = run.assembly();
        counts.declared += 1;

        let (assembled, assembly_findings) = verify_assembly(root, assembly);

        if assembled.dormant {
            counts.dormant += 1;
        } else {
            counts.verified += 1;
            counts.parts += assembled.parts;
        }

        findings.extend(assembly_findings);
    }

    (counts, findings)
}

fn verify_migrations(
    root: &Path,
    plan: &ExecutionPlan,
) -> (Vec<(BurnList, BurnCensus)>, Vec<Finding>) {
    let mut taken = Vec::new();
    let mut findings = plan.migrations().findings().to_vec();

    for run in plan.migrations().runs() {
        let (census, census_findings) = census(
            root,
            run.list(),
            plan.topology().corpus(),
            plan.topology().partition().attribution(),
        );
        findings.extend(census_findings);

        findings.extend(verify(run.list(), &census, run.declared()));

        taken.push((run.list().clone(), census));
    }

    (taken, findings)
}

#[cfg(test)]
pub fn adopted(packages: &[Package], plan: &ExecutionPlan) -> crate::adoption::Adoption {
    let declared = plan.snapshot();
    let names = declared.declared_owner_names();
    crate::adoption::index_adoption(
        packages,
        names.as_ref(),
        plan.publications().assemblies(),
        declared.kind_registry(),
        declared.root_owner(),
    )
    .with_declared_owners(declared.owners(), Some(declared.root_owner()))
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
) -> CodeSurface {
    let root = plan.root();
    let packages = plan.workspace().packages();
    let (todo_census, _census_findings) = take_planned_todo_census(root, plan.profiles().sources());
    let (notices, _cover_findings) = cover_todos(packages, &todo_census);
    let (legacy_census, _legacy_findings) =
        take_planned_legacy_census(root, plan.profiles().sources());
    let (legacy_sites, _legacy_findings) = cover_legacy(&legacy_census);
    // The wave closure is the check's verdict and no part of the surface: what is
    // taken here is the claims themselves, which stand where they were written
    // whether or not their package is held to writing them.
    let (_claim, claims, _claim_findings) = analyze_claims(assets, &[]);
    let (constant_census, _constant_findings) =
        crate::constant::take_planned_constant_census_prepared(
            root,
            plan.profiles().constant_sources(),
            facts,
        );
    let pins = plan
        .activations()
        .subscription(crate::subscribe::CONSTANT_PINS_POLICY);
    let (_constant, constants, _constant_defects) = analyze_constants(&constant_census, &pins);
    let (citations, _code_findings) =
        take_planned_code_citations(root, plan.profiles().sources(), assets);

    CodeSurface::default()
        .with_tests(assets)
        .with_notices(&notices)
        .with_legacy(&legacy_sites)
        .with_claims(&claims)
        .with_constants(&constants)
        .with_citations(citations)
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
        crate::layers::derive_reach(plan.root(), plan.workspace().packages(), adoption)
    };
    crate::engine::analyze_with_data_policy(
        adoption,
        sources,
        code,
        Some(plan.activations().subscription("labels.heads-conform")),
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

    use super::{EmittingPolicy, allowance_row_offset, check, subject_is_tolerated};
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
            fingerprint: String::new(),
            subject: Some(AllowanceSubject {
                finding: "duplicate_mint".into(),
                fields: BTreeMap::from([(
                    "label".into(),
                    SubjectField::Scalar("rule:transport:other".into()),
                )]),
            }),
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
            fingerprint: String::new(),
            subject: Some(AllowanceSubject {
                finding: "refused_word".into(),
                fields: BTreeMap::from([("text".into(), SubjectField::Scalar("cargo".into()))]),
            }),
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
                "[package]\nname = \"root-crate\"\nversion = \"0.1.0\"\n[workspace]\nmembers = [\"vendor/member\", \"packages/interchange\"]\n",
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

    /// A compiled plan supplies source demand; unchanged bytes reuse one Rust parse and changed bytes replace it.
    /// A compiled plan supplies source demand; unchanged bytes reuse one Rust parse, changed bytes replace it, and failed reads remain visible.
    ///
    /// # Panics
    /// Panics only if the fixed fixture cannot be prepared or its planned source is absent.
    ///
    /// ´claim:application:prepared-test-facts-track-current-bytes´
    /// ´test:unit:prepared-test-facts-track-current-bytes´
    #[test]
    fn prepared_test_facts_track_current_bytes() {
        let fixture =
            declared_package_fixture(&[Pair::singleton("VENDOR", "profile.tests-conform")], true);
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

    /// Declared package owners satisfy imported dependencies and select profile
    /// censuses, even when their names differ from the workspace crate names.
    /// A file-list partition attributes the member through its manifest; both
    /// fix profiles leave its bytes untouched while inactive and report its
    /// declared owner when an active sweep refuses a block documentation comment.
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
            "missing_claim_label",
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
                | Finding::MissingClaimLabel { owner, .. } => assert_eq!(owner, "VENDOR"),
                _ => {}
            }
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

    /// Typed rows admit subject occurrences per owner-policy pair across files; legacy rows and maintenance findings admit none.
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
        let subject = finding.allowance_subject().expect("subject");
        let pair = Pair::singleton("PROJECTA", "labels.citations-local-resolve");
        let other = Pair::singleton("PROJECTB", "labels.citations-local-resolve");
        let rows = Rows::Allowances(vec![Allowance {
            fingerprint: String::new(),
            subject: Some(subject.clone()),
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
        let legacy = BTreeMap::from([(
            pair.clone(),
            Rows::Allowances(vec![Allowance {
                fingerprint: format!("sha256:{}", "a".repeat(64)),
                subject: None,
                maximum: 2,
            }]),
        )]);
        assert!(!subject_is_tolerated(&pair, &moved, &legacy, &mut seen));
        let capacity = Finding::UnusedAllowanceCapacity {
            root: ".".into(),
            owner: pair.owner.clone(),
            policy: pair.policy.clone(),
            subject: Some(subject),
            fingerprint: None,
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
                fingerprint: String::new(),
                subject: finding.allowance_subject(),
                maximum: *maximum,
            })
            .collect();
        let lists = BTreeMap::from([
            (pair.clone(), Rows::Allowances(rows.clone())),
            (other.clone(), Rows::Allowances(rows)),
        ]);
        let mut seen = BTreeMap::new();
        let mut emitting = EmittingPolicy::new(std::path::Path::new("."));
        for (finding, maximum) in &cases {
            assert_eq!(emitting.of(finding), Some("labels.refused-patterns"));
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
