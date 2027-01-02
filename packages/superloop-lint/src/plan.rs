// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Immutable execution topology compiled before any analyzer runs.
//!
//! The declared surface answers what the corpus is and which programmes it
//! activates. This module turns those answers, together with generic workspace
//! and filesystem facts, into one value. Consumers receive a typed projection
//! from that value; they do not enumerate the corpus, remove ignore rows, reopen
//! declarations, or reconstruct attribution for themselves.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`prepared_facts_share_demand_and_isolate_extraction`] | plan | Overlapping Rust facts share one parse, while test-only demand, package identity and extraction failure remain independent. Overlapping test and constant demand shares one parse; test-only fallback, package identity and independent extraction remain complete. Shared demand parses once, while an unplanned constant request remains complete. A test walker failure does not erase independently extracted constants. |
//! | [`matrix_activation_without_owner_names_plans_folders`] |  | An activated matrix policy plans the package's folders without an optional prefix-stripping document. |
//! | [`one_owner_plans_matrices_for_multiple_packages`] |  | One policy owner can publish matrices for several workspace packages without a prefix-stripping document. |
//! | [`underivable_package_name_reports_a_matrix_finding`] |  | A governed package whose name cannot become a label owner reports the gap instead of making the activated matrix policy look clean. |
//! | [`underivable_folder_name_reports_a_matrix_finding`] |  | The production folder projection credits an invalid folder name to its matrix pair and owner. |
//! | [`a_refused_record_is_named_in_the_reversible_display`] | plan | A refused record is the path a reader most needs exactly: the reversible display preserves its bytes, while lossy text `docs/../opaque�.md` names a file the repository does not carry. |
//! | [`materializes_both_universe_kinds_without_following_links`] | plan | The declared universe kind alone selects tracked or as-written enumeration, and the as-written walk treats a symbolic link as one entry rather than following it. |
//! | [`a_tracked_exclusive_universe_holds_the_checkout_to_version_control`] | plan | A tracked-exclusive corpus keeps the tracked base, reports a missing tracked path and an untracked checkout path, and lets a declared ignore row remove an untracked path without tallying it or walking version control's own store. An absent or untracked lock counts no ignore; a tracked lock counts one. |
//! | [`a_missing_tracked_path_is_read_by_no_reader`] | plan | A missing tracked path remains selected. Its iterator returns the corpus failure and gives readers no native path to open. |
//! | [`distinguishes_an_ignored_path_from_one_that_was_absent`] | plan | Ignore is removed once while its membership remains inspectable, so an ignored path participates in no projection and is distinguishable from a path the base never held. |
//! | [`admits_one_non_text_path_into_the_corpus`] | plan | A path is the bytes version control recorded, and the grammar decides those bytes. The corpus therefore retains a non-text path instead of turning the path away, with its native form for content readers wherever the platform has one. |
//! | [`bounds_selection_by_owner_before_subtracting_exclusions`] | plan | Generic selection begins inside one owner share, admits by the inclusion union, and subtracts the exclusion union. |
//! | [`detects_prefix_overlap_only_over_shared_membership`] | plan | Prefix domains overlap only where both their recognizers and resolved source memberships intersect. |
//! | [`reads_the_tracked_corpus`] | plan | The tracked corpus contains the staged source. |
//! | [`removes_the_declared_draft`] | plan | Only the declared draft leaves the corpus. |
//! | [`attributes_the_matching_path`] | plan | One partition row accounts for the matching file and attributes it to its owner. |
//! | [`orders_members_and_reports_a_missing_manifest`] | plan | Workspace members sort by crate name and a missing member has a finding. |
//! | [`keeps_literal_workspace_members_unchanged`] | plan | A literal workspace member still reads exactly the directory it names, preserving the behavior from before glob expansion. |
//! | [`expands_workspace_member_globs_in_path_order`] | plan | A member glob expands to manifest-bearing directories in deterministic lexicographic path order. |
//! | [`matches_one_character_in_workspace_member_globs`] | plan | The `?` member glob matches exactly one character within one component, never an empty string or multiple characters. |
//! | [`reports_a_workspace_member_glob_that_matches_nothing`] | plan | A member glob that finds no manifest-bearing directory reports the pattern at the workspace manifest instead of silently shrinking owners. |
//! | [`deduplicates_literal_and_glob_workspace_members`] | plan | A member selected by both a literal and a glob joins the owner partition once, without reading or reporting its manifest twice. |
//! | [`skips_globbed_directories_without_manifests`] | plan | A directory whose name matches a glob but which carries no `Cargo.toml` is skipped while manifest-bearing matches still join the workspace. |
//! | [`keeps_unsupported_member_glob_syntax_literal`] | plan | Bracket and brace forms keep literal treatment even when their entries also contain supported metacharacters. |
//! | [`projects_the_declared_publication`] | plan | A publication keeps the manifest directory, owner and emitted target together. |
//! | [`orders_prerequisites_before_dependants`] | plan | A citation requires the target policy and prerequisites run before their dependants. |
//! | [`reads_activated_prose_in_path_order`] | plan | DEMO owns the ordered prose sources and the citation in its guide resolves. |
//! | [`literal_members_can_have_untracked_manifests`] |  | A literal member can have an unstaged manifest while its sources are tracked. Dropping it would cast its correct labels into doubt. |
//! | [`recursive_members_name_the_unsupported_pattern`] |  | Recursive patterns need a remedy before a partial match hides tests. |
//! | [`standalone_dependencies_stay_outside_the_package_list`] |  | A standalone path dependency supplies no workspace test tree. |
//! | [`literal_members_protect_path_dependencies`] |  | A glob alone cannot protect an excluded path dependency. A literal member protects its descendants even when reached indirectly. |
//! | [`implicit_members_keep_their_own_direct_edges`] |  | Inherited paths start at the root and a cycle must close without inventing a direct edge from the first package to the last. |
//! | [`projects_the_owner_and_package_of_the_rust_source`] | plan | One package source supplies the test, notice, constant and matrix folder. |
//! | [`selects_content_for_each_policy`] | plan | The three selections retain their own governed rows, omissions and named exclusions. |
//! | [`counts_the_declared_family_and_assembles_the_parts`] | plan | The declared ceiling covers one occurrence and the manifest determines the published bytes. |

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::adoption::{Adoption, Owner, index_signature, owner_of_package};
use crate::assembly::{Assembly, PublicationDefect, Publications};
use crate::burn::{BurnList, RegisterRow, declared_rows, index_burn_lists, undeclared_surfaces};
use crate::carrier::Source;
use crate::catalogue::{Observer, Scope, catalogued};
use crate::declaration::AbnfPattern;
use crate::depend::CitedEdge;
use crate::finding::{Finding, Location};
use crate::label::Prefix;
use crate::partition::PartitionCounts;
use crate::pattern::BytePath;
use crate::program::PrefixNumbers;
use crate::snapshot::{Configuration, OwnerRow, Pair, Refusal, Snapshot};
use crate::subscribe::Subscription;
use crate::universe::{IgnoreRow, UniverseKind};
use crate::workspace::Package;

/// A fully compiled, immutable command input.
#[derive(Debug)]
pub struct ExecutionPlan {
    root: PathBuf,
    snapshot: Box<Snapshot>,
    topology: TopologyPlan,
    workspace: WorkspacePlan,
    activations: ActivationPlan,
    publications: PublicationPlan,
    labels: LabelPlan,
    profiles: ProfilePlan,
    content: ContentPlan,
    migrations: MigrationPlan,
    dependencies: DependencyPlan,
}

/// Root reach can be classified only after workspace ownership is compiled.
fn refuse_structural_root_rows(
    snapshot: &Snapshot,
    workspace: &WorkspacePlan,
    adoption: &Adoption,
) -> Result<(), PlanError> {
    let rows: Vec<_> = snapshot
        .may_cite()
        .iter()
        .filter(|row| row.target == snapshot.root_owner())
        .collect();
    if rows.is_empty()
        || crate::layers::derive_reach(workspace, adoption)
            .structural_root()
            .is_none()
    {
        return Ok(());
    }
    Err(PlanError::Configuration(
        rows.into_iter()
            .map(|row| Refusal::StructuralRootReach {
                owner: row.owner.clone(),
                root: row.target.clone(),
            })
            .collect(),
    ))
}

impl ExecutionPlan {
    /// Compile every topology projection from one already-loaded configuration.
    ///
    /// # Errors
    ///
    /// Returns declaration refusals without reading the corpus. Every
    /// materialized path enters the corpus over its bytes.
    pub fn compile(root: &Path, configuration: Configuration) -> Result<Self, PlanError> {
        let stage = crate::observation_span!("plan.compile").entered();
        let result = Self::compile_unobserved(root, configuration);
        if result.is_err() {
            crate::observation::refuse(&stage, crate::observation::FailureClass::Plan);
        }
        result
    }

    fn compile_unobserved(root: &Path, configuration: Configuration) -> Result<Self, PlanError> {
        let snapshot = match configuration {
            Configuration::Refused(refusals) => return Err(PlanError::Configuration(refusals)),
            Configuration::Present(snapshot) => snapshot,
        };

        let universe = snapshot.shape().universe();
        let ignore = snapshot.shape().ignore();
        let corpus = CorpusPlan::compile(root, universe, ignore);
        let partition = PartitionPlan::compile(snapshot.partitions(), &corpus);
        let topology = TopologyPlan { corpus, partition };
        let workspace =
            WorkspacePlan::discover(root, topology.corpus().base(), Some(topology.corpus()));
        let activations = ActivationPlan::compile(&snapshot);
        let publications = PublicationPlan::compile(&snapshot);
        let labels = LabelPlan::compile(
            &snapshot,
            &topology,
            &workspace,
            &activations,
            &publications,
        );
        refuse_structural_root_rows(&snapshot, &workspace, labels.adoption())?;
        let names = snapshot.declared_owner_names();
        let imported_packages: Vec<_> = snapshot
            .normalized_imports()
            .keys()
            .filter_map(|name| {
                workspace
                    .packages()
                    .iter()
                    .find(|package| {
                        crate::roster::effective_owner(names.as_ref(), package.name())
                            .is_some_and(|prefix| prefix.as_str() == *name)
                    })
                    .map(|package| Refusal::ImportedPackage {
                        owner: name.clone(),
                        package: package.name().to_owned(),
                        without_naming: names.is_none(),
                    })
            })
            .collect();
        if !imported_packages.is_empty() {
            return Err(PlanError::Configuration(imported_packages));
        }
        let profiles = ProfilePlan::compile(&topology, &workspace);
        let content = ContentPlan::compile(&snapshot, &topology);
        let migrations = MigrationPlan::compile(&snapshot);
        let dependencies = DependencyPlan::compile(&snapshot);

        Ok(Self {
            root: root.to_path_buf(),
            snapshot,
            topology,
            workspace,
            activations,
            publications,
            labels,
            profiles,
            content,
            migrations,
            dependencies,
        })
    }

    /// The root every path in the plan is relative to.
    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The single declared snapshot the plan was compiled from.
    #[must_use]
    pub const fn snapshot(&self) -> &Snapshot {
        &self.snapshot
    }

    /// The resolved corpus and owner partition.
    #[must_use]
    pub const fn topology(&self) -> &TopologyPlan {
        &self.topology
    }

    /// The generic workspace discovery result.
    #[must_use]
    pub const fn workspace(&self) -> &WorkspacePlan {
        &self.workspace
    }

    /// The compiled activation projections.
    #[must_use]
    pub const fn activations(&self) -> &ActivationPlan {
        &self.activations
    }

    /// The compiled publication relation and its derived containment facts.
    #[must_use]
    pub const fn publications(&self) -> &PublicationPlan {
        &self.publications
    }

    /// The compiled label-calculus run.
    #[must_use]
    pub const fn labels(&self) -> &LabelPlan {
        &self.labels
    }

    /// The finite Rust source projections consumed by profiles and projections.
    #[must_use]
    pub const fn profiles(&self) -> &ProfilePlan {
        &self.profiles
    }

    /// The three typed content-policy selections compiled over the partition.
    #[must_use]
    pub const fn content(&self) -> &ContentPlan {
        &self.content
    }

    /// The typed burn-family runs compiled from the declaration.
    #[must_use]
    pub const fn migrations(&self) -> &MigrationPlan {
        &self.migrations
    }

    /// The compiled dependency templates and stable schedule.
    #[must_use]
    pub const fn dependencies(&self) -> &DependencyPlan {
        &self.dependencies
    }

    /// The configuration and topology needed to guard a write.
    #[must_use]
    pub fn write_guard(&self) -> WriteGuardPlan<'_> {
        WriteGuardPlan {
            root: &self.root,
            snapshot: &self.snapshot,
            topology: &self.topology,
            labels: &self.labels,
            content: &self.content,
            dependencies: &self.dependencies,
        }
    }

    /// The declared lists and typed observation routes used by control writes.
    #[must_use]
    pub fn control_write(&self) -> ControlWritePlan<'_> {
        ControlWritePlan {
            execution: self,
            root: &self.root,
            snapshot: &self.snapshot,
            topology: &self.topology,
            content: &self.content,
            migrations: &self.migrations,
            guard: self.write_guard(),
        }
    }

    /// The migration schedule and lowering plan used by burn writes.
    #[must_use]
    pub fn burn_write(&self) -> BurnWritePlan<'_> {
        BurnWritePlan {
            root: &self.root,
            migrations: &self.migrations,
            control: self.control_write(),
            guard: self.write_guard(),
        }
    }

    /// The finite source and activation projections used by projection writes.
    #[must_use]
    pub fn projection_write(&self) -> ProjectionWritePlan<'_> {
        ProjectionWritePlan {
            root: &self.root,
            workspace: &self.workspace,
            profiles: &self.profiles,
            activations: &self.activations,
            names: self.snapshot.declared_owner_names(),
            guard: self.write_guard(),
        }
    }

    /// The publication schedule used by assembly writes.
    #[must_use]
    pub fn assembly_write(&self) -> AssemblyWritePlan<'_> {
        AssemblyWritePlan {
            root: &self.root,
            publications: &self.publications,
            guard: self.write_guard(),
        }
    }

    /// The finite source projections used by both fix profiles.
    #[must_use]
    pub fn fix_write(&self) -> FixWritePlan<'_> {
        FixWritePlan {
            root: &self.root,
            workspace: &self.workspace,
            profiles: &self.profiles,
            activations: &self.activations,
            guard: self.write_guard(),
        }
    }
}

/// The already-compiled facts every writing mode checks before mutation.
#[derive(Debug, Clone, Copy)]
pub struct WriteGuardPlan<'a> {
    root: &'a Path,
    snapshot: &'a Snapshot,
    topology: &'a TopologyPlan,
    labels: &'a LabelPlan,
    content: &'a ContentPlan,
    dependencies: &'a DependencyPlan,
}

impl<'a> WriteGuardPlan<'a> {
    /// The root whose files a writer may mutate.
    #[must_use]
    pub const fn root(self) -> &'a Path {
        self.root
    }

    /// The single declared snapshot.
    #[must_use]
    pub const fn snapshot(self) -> &'a Snapshot {
        self.snapshot
    }

    /// The resolved corpus and owner partition.
    #[must_use]
    pub const fn topology(self) -> &'a TopologyPlan {
        self.topology
    }

    /// The finite label run used to instantiate cited-owner dependencies.
    #[must_use]
    pub const fn labels(self) -> &'a LabelPlan {
        self.labels
    }

    /// The typed content selections used by configuration judgment.
    #[must_use]
    pub const fn content(self) -> &'a ContentPlan {
        self.content
    }

    /// The compiled dependency schedule.
    #[must_use]
    pub const fn dependencies(self) -> &'a DependencyPlan {
        self.dependencies
    }
}

/// One control observation with catalogue dispatch and plan inputs resolved.
#[derive(Debug, Clone)]
pub struct ControlObservationPlan<'a> {
    execution: Option<&'a ExecutionPlan>,
    observer: Option<Observer>,
    policy: String,
    owner: String,
    snapshot: &'a Snapshot,
    corpus: &'a CorpusPlan,
    partition: &'a PartitionPlan,
    content: Option<&'a ContentPlan>,
    migrations: Option<&'a MigrationPlan>,
}

impl<'a> ControlObservationPlan<'a> {
    pub(crate) fn compatibility(
        snapshot: &'a Snapshot,
        pair: &Pair,
        corpus: &'a CorpusPlan,
        partition: &'a PartitionPlan,
    ) -> Self {
        Self {
            execution: None,
            observer: snapshot
                .program(pair)
                .and_then(catalogued)
                .map(|policy| policy.observer),
            policy: snapshot.program(pair).unwrap_or(&pair.policy).to_owned(),
            owner: pair.owner.clone(),
            snapshot,
            corpus,
            partition,
            content: None,
            migrations: None,
        }
    }

    pub(crate) const fn observer(&self) -> Option<Observer> {
        self.observer
    }

    pub(crate) const fn execution(&self) -> Option<&'a ExecutionPlan> {
        self.execution
    }

    pub(crate) fn policy(&self) -> &str {
        &self.policy
    }

    pub(crate) fn owner(&self) -> &str {
        &self.owner
    }

    pub(crate) const fn snapshot(&self) -> &'a Snapshot {
        self.snapshot
    }

    pub(crate) const fn corpus(&self) -> &'a CorpusPlan {
        self.corpus
    }

    pub(crate) const fn partition(&self) -> &'a PartitionPlan {
        self.partition
    }

    pub(crate) const fn content(&self) -> Option<&'a ContentPlan> {
        self.content
    }

    pub(crate) const fn migrations(&self) -> Option<&'a MigrationPlan> {
        self.migrations
    }
}

/// The narrow plan consumed by audit, append, and list lowering.
#[derive(Debug, Clone, Copy)]
pub struct ControlWritePlan<'a> {
    execution: &'a ExecutionPlan,
    root: &'a Path,
    snapshot: &'a Snapshot,
    topology: &'a TopologyPlan,
    content: &'a ContentPlan,
    migrations: &'a MigrationPlan,
    guard: WriteGuardPlan<'a>,
}

impl<'a> ControlWritePlan<'a> {
    /// The compiled plan already available for a maintenance census.
    pub(crate) const fn execution(self) -> &'a ExecutionPlan {
        self.execution
    }

    /// The root whose list file is maintained.
    #[must_use]
    pub const fn root(self) -> &'a Path {
        self.root
    }

    /// The snapshot whose list syntax was read once.
    #[must_use]
    pub const fn snapshot(self) -> &'a Snapshot {
        self.snapshot
    }

    /// The resolved corpus and owner partition.
    #[must_use]
    pub const fn topology(self) -> &'a TopologyPlan {
        self.topology
    }

    /// The common pre-write configuration guard.
    #[must_use]
    pub const fn guard(self) -> WriteGuardPlan<'a> {
        self.guard
    }

    /// Resolve one activated pair to its typed observation route.
    #[must_use]
    pub fn observation(self, pair: &Pair) -> Option<ControlObservationPlan<'a>> {
        let snapshot = self.snapshot();
        let partition = self.topology.partition();

        Some(ControlObservationPlan {
            execution: Some(self.execution),
            observer: snapshot
                .program(pair)
                .and_then(catalogued)
                .map(|policy| policy.observer),
            policy: snapshot.program(pair).unwrap_or(&pair.policy).to_owned(),
            owner: pair.owner.clone(),
            snapshot,
            corpus: self.topology.corpus(),
            partition,
            content: Some(self.content),
            migrations: Some(self.migrations),
        })
    }
}

/// The narrow plan consumed by burn census and lowering writes.
#[derive(Debug, Clone, Copy)]
pub struct BurnWritePlan<'a> {
    root: &'a Path,
    migrations: &'a MigrationPlan,
    control: ControlWritePlan<'a>,
    guard: WriteGuardPlan<'a>,
}

impl<'a> BurnWritePlan<'a> {
    /// The root whose ratchets are maintained.
    #[must_use]
    pub const fn root(self) -> &'a Path {
        self.root
    }

    /// The typed burn-family schedule.
    #[must_use]
    pub const fn migrations(self) -> &'a MigrationPlan {
        self.migrations
    }

    /// The declared-list lowering plan.
    #[must_use]
    pub const fn control(self) -> ControlWritePlan<'a> {
        self.control
    }

    /// The common pre-write configuration guard.
    #[must_use]
    pub const fn guard(self) -> WriteGuardPlan<'a> {
        self.guard
    }
}

/// The narrow plan consumed by the three generated projections.
#[derive(Debug, Clone)]
pub struct ProjectionWritePlan<'a> {
    root: &'a Path,
    workspace: &'a WorkspacePlan,
    profiles: &'a ProfilePlan,
    activations: &'a ActivationPlan,
    names: Option<crate::roster::OwnerNames>,
    guard: WriteGuardPlan<'a>,
}

impl<'a> ProjectionWritePlan<'a> {
    /// The root whose projections are maintained.
    #[must_use]
    pub const fn root(&self) -> &'a Path {
        self.root
    }

    /// The workspace packages owning projected sources.
    #[must_use]
    pub const fn workspace(&self) -> &'a WorkspacePlan {
        self.workspace
    }

    /// The finite source lists consumed by projection analyzers.
    #[must_use]
    pub const fn profiles(&self) -> &'a ProfilePlan {
        self.profiles
    }

    /// The compiled projection subscriptions.
    #[must_use]
    pub const fn activations(&self) -> &'a ActivationPlan {
        self.activations
    }

    /// The declared owner-name reconciliation.
    #[must_use]
    pub const fn names(&self) -> Option<&crate::roster::OwnerNames> {
        self.names.as_ref()
    }

    /// The common pre-write configuration guard.
    #[must_use]
    pub const fn guard(&self) -> WriteGuardPlan<'a> {
        self.guard
    }
}

/// The narrow plan consumed by publication assembly writes.
#[derive(Debug, Clone, Copy)]
pub struct AssemblyWritePlan<'a> {
    root: &'a Path,
    publications: &'a PublicationPlan,
    guard: WriteGuardPlan<'a>,
}

impl<'a> AssemblyWritePlan<'a> {
    /// The root whose publications are maintained.
    #[must_use]
    pub const fn root(self) -> &'a Path {
        self.root
    }

    /// The typed publication schedule.
    #[must_use]
    pub const fn publications(self) -> &'a PublicationPlan {
        self.publications
    }

    /// The common pre-write configuration guard.
    #[must_use]
    pub const fn guard(self) -> WriteGuardPlan<'a> {
        self.guard
    }
}

/// The narrow plan consumed by both label-fix profiles.
#[derive(Debug, Clone, Copy)]
pub struct FixWritePlan<'a> {
    root: &'a Path,
    workspace: &'a WorkspacePlan,
    profiles: &'a ProfilePlan,
    activations: &'a ActivationPlan,
    guard: WriteGuardPlan<'a>,
}

impl<'a> FixWritePlan<'a> {
    /// The owner-policy pairs selecting the fix inputs.
    #[must_use]
    pub const fn activations(self) -> &'a ActivationPlan {
        self.activations
    }

    /// The root whose labels are maintained.
    #[must_use]
    pub const fn root(self) -> &'a Path {
        self.root
    }

    /// The workspace packages owning the fix inputs.
    #[must_use]
    pub const fn workspace(self) -> &'a WorkspacePlan {
        self.workspace
    }

    /// The finite source lists consumed by the fix analyzers.
    #[must_use]
    pub const fn profiles(self) -> &'a ProfilePlan {
        self.profiles
    }

    /// The common pre-write configuration guard.
    #[must_use]
    pub const fn guard(self) -> WriteGuardPlan<'a> {
        self.guard
    }
}

/// Why an execution plan could not be formed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    /// The declared surface was not a configuration.
    Configuration(Vec<Refusal>),
}

/// The corpus after universe materialization and ignore removal, beside its partition.
#[derive(Debug)]
pub struct TopologyPlan {
    corpus: CorpusPlan,
    partition: PartitionPlan,
}

impl TopologyPlan {
    /// The materialized corpus projection.
    #[must_use]
    pub const fn corpus(&self) -> &CorpusPlan {
        &self.corpus
    }

    /// The declared owner partition.
    #[must_use]
    pub const fn partition(&self) -> &PartitionPlan {
        &self.partition
    }

    /// Select paths inside one owner share, then subtract the exclusion union.
    #[must_use]
    pub fn select(
        &self,
        owner: &str,
        include: &[AbnfPattern],
        exclude: &[AbnfPattern],
    ) -> BTreeSet<BytePath> {
        self.corpus
            .participating()
            .iter()
            .filter(|path| self.partition.owner(path) == Some(owner))
            .filter(|path| include.iter().any(|pattern| pattern.admits_path(path)))
            .filter(|path| !exclude.iter().any(|pattern| pattern.admits_path(path)))
            .cloned()
            .collect()
    }

    /// Whether two prefix domains can read an occurrence from one resolved source.
    #[must_use]
    pub fn prefix_domains_overlap(
        one: &PrefixNumbers,
        one_sources: &BTreeSet<BytePath>,
        other: &PrefixNumbers,
        other_sources: &BTreeSet<BytePath>,
    ) -> bool {
        one.overlaps(other) && one_sources.intersection(other_sources).next().is_some()
    }
}

/// A path's relation to the compiled corpus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathParticipation {
    /// The declared base universe never held the path.
    Absent,
    /// The base held the path and the declared ignore union removed it.
    Ignored,
    /// The path survived and may enter further projections.
    Participating,
}

/// One universe materialization with ignore removed exactly once.
/// Every materialized path enters the corpus over its bytes.
#[derive(Debug)]
pub struct CorpusPlan {
    skip_worktree: BTreeSet<BytePath>,
    universe: UniverseKind,
    base: Vec<BytePath>,
    missing: BTreeSet<BytePath>,
    ignored: BTreeSet<BytePath>,
    participating: BTreeSet<BytePath>,
    natives: BTreeMap<BytePath, PathBuf>,
    ignored_by: BTreeMap<String, usize>,
    findings: Vec<Finding>,
}

impl CorpusPlan {
    /// A preview can use the readable subset, but must carry listing failures.
    pub(crate) fn listing_failures(&self) -> Vec<Finding> {
        let mut failures: Vec<_> = self
            .findings
            .iter()
            // Git supplied the name. A sparse checkout can omit its bytes even
            // when the inventory itself is complete.
            .filter(|finding| {
                matches!(finding, Finding::TraversalFailure { path, .. }
                if !BytePath::decode(path).is_ok_and(|key| self.skips_worktree(&key)))
            })
            .cloned()
            .collect();
        if failures.is_empty()
            && self.base().is_empty()
            && self.universe() != UniverseKind::AsWritten
        {
            failures.push(Finding::TraversalFailure {
                path: ".".to_owned(),
                message: "Git lists no tracked file here. Stage the project files and retry."
                    .to_owned(),
            });
        }
        failures
    }

    pub(crate) fn compile(root: &Path, universe: UniverseKind, ignore: &[IgnoreRow]) -> Self {
        let mut skip_worktree = BTreeSet::new();
        let (base, missing, findings) = materialize(root, universe, ignore, &mut skip_worktree);
        let mut ignored = BTreeSet::new();
        let mut participating = BTreeSet::new();
        let mut natives = BTreeMap::new();
        let mut ignored_by = BTreeMap::new();

        for path in &base {
            let matching: Vec<&IgnoreRow> = ignore
                .iter()
                .filter(|row| row.pattern().admits_path(path))
                .collect();

            if matching.is_empty() {
                participating.insert(path.clone());
                if !missing.contains(path)
                    && let Some(native) = crate::pattern::native_path(path)
                {
                    if skip_worktree.contains(path) {
                        if root.join(&native).symlink_metadata().is_err() {
                            continue;
                        }
                        skip_worktree.remove(path);
                    }
                    natives.insert(path.clone(), native);
                }
            } else {
                ignored.insert(path.clone());

                for row in matching {
                    *ignored_by.entry(row.name().to_owned()).or_default() += 1;
                }
            }
        }

        Self {
            skip_worktree,
            universe,
            base,
            missing,
            ignored,
            participating,
            natives,
            ignored_by,
            findings,
        }
    }

    pub(crate) fn skips_worktree(&self, path: &BytePath) -> bool {
        self.skip_worktree.contains(path)
    }

    pub(crate) fn missing_indexed_member(&self, name: &Path) -> Option<Finding> {
        if self.universe == UniverseKind::AsWritten {
            return None;
        }
        let key = BytePath::decode(&crate::pattern::display_path(name)).ok()?;
        self.base.binary_search(&key).ok()?;
        Some(self.indexed_absence(&key))
    }

    /// The declared universe authority.
    #[must_use]
    pub const fn universe(&self) -> UniverseKind {
        self.universe
    }

    /// Every entry the selected universe authority materialized, in byte order.
    #[must_use]
    pub fn base(&self) -> &[BytePath] {
        &self.base
    }

    /// Tracked base paths the checkout does not carry. The corpus already
    /// names each repair once; excluding these paths from content readers
    /// prevents a second failure under a code that does not name the absence.
    #[must_use]
    pub const fn missing(&self) -> &BTreeSet<BytePath> {
        &self.missing
    }

    /// The entries removed by the declared ignore union.
    #[must_use]
    pub const fn ignored(&self) -> &BTreeSet<BytePath> {
        &self.ignored
    }

    /// The entries every higher projection ranges over.
    #[must_use]
    pub const fn participating(&self) -> &BTreeSet<BytePath> {
        &self.participating
    }

    /// Match names before consulting the checkout so an unavailable input
    /// reaches every census that selected it.
    pub(crate) fn selected<'a>(
        &'a self,
        accepts: impl Fn(&BytePath, &Path) -> bool + 'a,
    ) -> impl Iterator<Item = (&'a BytePath, Result<&'a Path, Box<Finding>>)> {
        self.participating.iter().filter_map(move |key| {
            let native = self.natives.get(key);
            let logical = native
                .is_none()
                .then(|| crate::pattern::native_path(key))
                .flatten();
            let name = native.or(logical.as_ref());
            if name.is_some_and(|path| !accepts(key, path)) {
                return None;
            }
            let input = self.available(key);
            Some((key, input))
        })
    }

    fn available(&self, key: &BytePath) -> Result<&Path, Box<Finding>> {
        self.natives
            .get(key)
            .map(PathBuf::as_path)
            .ok_or_else(|| Box::new(self.unavailable(key)))
    }

    fn indexed_absence(&self, key: &BytePath) -> Finding {
        folder_failure(key, &self.findings)
            .cloned()
            .unwrap_or_else(|| indexed_absence(key, &self.skip_worktree))
    }

    fn unavailable(&self, key: &BytePath) -> Finding {
        if self.skips_worktree(key) || self.missing.contains(key) {
            self.indexed_absence(key)
        } else {
            Finding::TraversalFailure {
                path: key.display(),
                message: "This name cannot be opened here. Rename the file and retry.".into(),
            }
        }
    }

    /// Keep a policy's existing name order and record its failed selections.
    pub fn governed<'a, T>(
        &self,
        paths: impl Iterator<Item = &'a T>,
        key: impl Fn(&T) -> &BytePath,
        errors: &mut Vec<Finding>,
    ) -> Vec<T>
    where
        T: Clone + 'a,
    {
        paths
            .filter(|entry| {
                let path = key(entry);
                crate::burn::visit(self.available(path), errors).is_some()
            })
            .cloned()
            .collect()
    }

    fn planned_paths(
        &self,
        accepts: impl Fn(&BytePath, &Path) -> bool,
        errors: &mut Vec<Finding>,
    ) -> Vec<PathBuf> {
        self.selected(accepts)
            .filter_map(|(_, input)| match input {
                Ok(path) => Some(path.to_owned()),
                Err(error) => {
                    errors.push(*error);
                    None
                }
            })
            .collect()
    }

    /// Per-row ignore reach, where overlapping rows each receive their tally.
    #[must_use]
    pub const fn ignored_by(&self) -> &BTreeMap<String, usize> {
        &self.ignored_by
    }

    /// Failures encountered while materializing the selected universe.
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }

    /// Whether a path was absent, ignored, or retained for participation.
    #[must_use]
    pub fn participation(&self, path: &BytePath) -> PathParticipation {
        if self.participating.contains(path) {
            PathParticipation::Participating
        } else if self.ignored.contains(path) {
            PathParticipation::Ignored
        } else {
            PathParticipation::Absent
        }
    }
}

/// One owner partition compiled over the post-ignore corpus.
#[derive(Debug)]
pub struct PartitionPlan {
    counts: PartitionCounts,
    attribution: BTreeMap<BytePath, String>,
    findings: Vec<Finding>,
}

impl PartitionPlan {
    pub(crate) fn compile(rows: &[OwnerRow], corpus: &CorpusPlan) -> Self {
        let mut counts = PartitionCounts {
            universe: corpus.base.len(),
            excluded: corpus.ignored.len(),
            excluded_by: corpus.ignored_by.clone(),
            surviving: corpus.participating.len(),
            ..PartitionCounts::default()
        };
        let mut attribution = BTreeMap::new();
        let mut findings = Vec::new();

        for path in &corpus.participating {
            let accounting: Vec<&OwnerRow> = rows
                .iter()
                .filter(|row| row.pattern.admits_path(path))
                .collect();

            match accounting.as_slice() {
                [row] => {
                    counts.accounted += 1;
                    attribution.insert(path.clone(), row.owner.clone());
                }
                [] => {
                    counts.unaccounted += 1;
                    findings.push(Finding::UnaccountedPath {
                        path: path.display(),
                    });
                }
                rows => {
                    counts.multiply_accounted += 1;
                    let mut matches: Vec<String> = rows.iter().map(ToString::to_string).collect();
                    matches.sort();
                    findings.push(Finding::MultiplyAccountedPath {
                        path: path.display(),
                        count: rows.len(),
                        matches,
                    });
                }
            }
        }

        Self {
            counts,
            attribution,
            findings,
        }
    }

    /// Partition accounting over the one compiled corpus.
    #[must_use]
    pub const fn counts(&self) -> &PartitionCounts {
        &self.counts
    }

    /// The unambiguous owner of a participating path.
    #[must_use]
    pub fn owner(&self, path: &BytePath) -> Option<&str> {
        self.attribution.get(path).map(String::as_str)
    }

    /// Every unambiguous path-to-owner attribution.
    #[must_use]
    pub const fn attribution(&self) -> &BTreeMap<BytePath, String> {
        &self.attribution
    }

    /// The attribution view consumed by the existing policy analyzers.
    #[must_use]
    pub fn attribution_view(&self) -> BTreeMap<&BytePath, &str> {
        self.attribution
            .iter()
            .map(|(path, owner)| (path, owner.as_str()))
            .collect()
    }

    /// Totality and exclusivity findings from the partition.
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }
}

/// The dependency tables a manifest may declare a reach edge in.
///
/// All three, and the enumeration is the convention's own: reach is declared
/// "in any dependency table — ordinary, development, or build"
/// (´rule:lintcontracts:ownership´). A dependency declared for tests
/// warrants a citation exactly as one declared for the build does, because what
/// the edge records is that the citing corpus has taken on the cited one, not
/// when it does so.
///
/// ´const:indexlinter:reach-dependency-tables´ (´[ORCHESTRATION-alg:const:form]´)
/// ´const:indexlinter:reach-dependency-tables-form-x84d920a9´
const DEPENDENCY_TABLES: [&str; 3] = ["dependencies", "dev-dependencies", "build-dependencies"];

/// Workspace packages and the findings made while discovering them.
#[derive(Debug, Default)]
pub struct WorkspacePlan {
    targets: BTreeSet<PathBuf>,
    packages: Vec<Package>,
    findings: Vec<Finding>,
    graph_failures: Vec<Finding>,
    manifests: BTreeMap<PathBuf, toml::Table>,
    dependencies: BTreeMap<PathBuf, BTreeSet<PathBuf>>,
}

impl WorkspacePlan {
    pub(crate) fn dependencies(&self, directory: &Path) -> impl Iterator<Item = &PathBuf> {
        self.dependencies.get(directory).into_iter().flatten()
    }

    fn local_paths(
        manifests: &BTreeMap<PathBuf, toml::Table>,
        directory: &Path,
    ) -> BTreeSet<PathBuf> {
        let manifest = &manifests[directory];
        let mut paths = BTreeSet::new();
        let workspace_dependencies = manifests
            .get(Path::new(""))
            .and_then(|manifest| manifest.get("workspace"))
            .and_then(|workspace| workspace.get("dependencies"))
            .and_then(toml::Value::as_table);

        let targets = manifest
            .get("target")
            .and_then(toml::Value::as_table)
            .into_iter()
            .flat_map(|table| table.values());
        // Take the union so every host sees the same edges.
        for group in std::iter::once(manifest).chain(targets.filter_map(toml::Value::as_table)) {
            for (dependency_name, dependency) in DEPENDENCY_TABLES
                .into_iter()
                .filter_map(|name| group.get(name).and_then(toml::Value::as_table))
                .flatten()
            {
                let (base, dependency) =
                    if dependency.get("workspace").and_then(toml::Value::as_bool) == Some(true) {
                        let Some(dependency) =
                            workspace_dependencies.and_then(|table| table.get(dependency_name))
                        else {
                            continue;
                        };
                        (Path::new(""), dependency)
                    } else {
                        (directory, dependency)
                    };

                let Some(path) = dependency.get("path").and_then(toml::Value::as_str) else {
                    continue;
                };

                let Some(directory) = crate::layers::join_relative(base, Path::new(path)) else {
                    continue;
                };
                paths.insert(directory);
            }
        }
        paths
    }

    #[cfg(test)]
    pub(crate) fn compile(root: &Path) -> Self {
        Self::discover(root, &[], None)
    }

    fn members(manifest: &toml::Table) -> Vec<toml::Value> {
        manifest
            .get("workspace")
            .and_then(|workspace| workspace.get("members"))
            .and_then(toml::Value::as_array)
            .cloned()
            .unwrap_or_default()
    }

    fn directories(
        root: &Path,
        tracked: &[BytePath],
        members: &[toml::Value],
        findings: &mut Vec<Finding>,
        graph_failures: &mut Vec<Finding>,
    ) -> Vec<PathBuf> {
        let mut pending = Vec::new();
        for member in members {
            let Some(member) = member.as_str() else {
                findings.push(Finding::TraversalFailure {
                    path: "Cargo.toml".to_owned(),
                    message: "a workspace member is not a string".to_owned(),
                });
                continue;
            };

            if member.split('/').any(|part| part == "**") {
                let failure = Finding::TraversalFailure {
                    path: "Cargo.toml".into(),
                    message: format!(
                        "Recursive workspace pattern {member} is unsupported. List the directories or use one * per level."
                    ),
                };
                findings.push(failure.clone());
                graph_failures.push(failure);
                continue;
            }
            let Some(normalized) = Self::normalize(Path::new(member)) else {
                let failure = Finding::TraversalFailure {
                    path: "Cargo.toml".into(),
                    message: format!(
                        "Workspace member {member} leaves the project. Use a project-relative directory."
                    ),
                };
                findings.push(failure.clone());
                graph_failures.push(failure);
                continue;
            };
            let member = normalized.to_str().unwrap_or(member);
            let directories = if Self::is_member_glob(member) {
                let previous = graph_failures.len();
                let directories = Self::expand_member_glob(
                    root,
                    &member.replace(std::path::MAIN_SEPARATOR, "/"),
                    graph_failures,
                );
                Self::missing_members(member, tracked, &directories, graph_failures);
                findings.extend_from_slice(&graph_failures[previous..]);
                if directories.is_empty() {
                    findings.push(Finding::TraversalFailure {
                        path: "Cargo.toml".to_owned(),
                        message: format!(
                            "the workspace member pattern `{member}` matches no directories containing Cargo.toml"
                        ),
                    });
                }
                directories
            } else {
                vec![PathBuf::from(member)]
            };

            pending.extend(directories);
        }

        pending
    }

    fn collect_targets(manifest: &toml::Table, directory: &Path, targets: &mut BTreeSet<PathBuf>) {
        let build = manifest
            .get("package")
            .and_then(|package| package.get("build"));
        let library = manifest.get("lib").and_then(|lib| lib.get("path"));
        let declared = ["bin", "test", "example", "bench"]
            .into_iter()
            .filter_map(|kind| manifest.get(kind).and_then(toml::Value::as_array))
            .flatten()
            .filter_map(|target| target.get("path"));
        for path in declared
            .chain(library)
            .chain(build)
            .filter_map(toml::Value::as_str)
        {
            if let Some(target) = crate::layers::join_relative(directory, Path::new(path)) {
                targets.insert(target);
            }
        }
    }

    fn discover(root: &Path, tracked: &[BytePath], corpus: Option<&CorpusPlan>) -> Self {
        if matches!(root.join("Cargo.toml").symlink_metadata(), Err(error) if error.kind() == std::io::ErrorKind::NotFound)
            && !tracked
                .iter()
                .any(|entry| entry.as_bytes() == b"Cargo.toml")
        {
            return Self::default();
        }

        let mut plan = Self::default();
        let Self {
            targets,
            packages,
            findings,
            manifests,
            graph_failures,
            dependencies,
        } = &mut plan;
        let mut seen_directories = BTreeSet::new();

        let Some(manifest) = Self::read_manifest(root, Path::new(""), findings, graph_failures)
        else {
            return plan;
        };

        manifests.insert(PathBuf::new(), manifest);
        let members = Self::members(&manifests[Path::new("")]);
        let root_manifest = &manifests[Path::new("")];
        let workspace = root_manifest.get("workspace");
        let expand = workspace.is_some();
        let excluded = workspace
            .and_then(|table| table.get("exclude"))
            .and_then(toml::Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(toml::Value::as_str)
            .map(|prefix| root.join(prefix))
            .collect::<Vec<_>>();
        let literal = members
            .iter()
            .filter_map(toml::Value::as_str)
            .filter(|path| !Self::is_member_glob(path))
            .map(|path| root.join(path))
            .collect::<Vec<_>>();
        let mut pending = Self::directories(root, tracked, &members, findings, graph_failures);

        if root_manifest.contains_key("package") {
            pending.push(PathBuf::new());
        }

        // Test the literal prefixes before opening a directory. A glob hit
        // does not give the directory the protection of a literal member.
        pending.reverse();
        while let Some(directory) = pending.pop() {
            if !seen_directories.insert(directory.clone()) {
                continue;
            }
            if !directory.as_os_str().is_empty() {
                let manifest = Self::manifest_path(&directory);
                let absolute = root.join(&directory);
                let named = literal.contains(&absolute);
                if excluded.iter().any(|prefix| absolute.starts_with(prefix))
                    && !literal.iter().any(|prefix| absolute.starts_with(prefix))
                {
                    continue;
                }
                if !named
                    && let Some(corpus) = corpus
                    && let Ok(key) = byte_path(&manifest)
                    && !corpus.participating().contains(&key)
                {
                    continue;
                }
            }
            if let std::collections::btree_map::Entry::Vacant(slot) =
                manifests.entry(directory.clone())
            {
                let Some(member) = Self::read_manifest(root, &directory, findings, graph_failures)
                else {
                    continue;
                };
                slot.insert(member);
            }
            Self::collect_targets(&manifests[&directory], &directory, targets);
            let paths = Self::local_paths(manifests, &directory);
            if expand {
                pending.extend(paths.iter().rev().cloned());
            }
            dependencies.insert(directory.clone(), paths);
            let name = manifests[&directory]
                .get("package")
                .and_then(|package| package.get("name"))
                .and_then(toml::Value::as_str);

            match name {
                Some(name) => packages.push(Package::new(name, directory)),
                None => findings.push(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&Self::manifest_path(&directory)),
                    message: "the manifest declares no package name".to_owned(),
                }),
            }
        }

        packages.sort();
        plan
    }

    // Directory iteration cannot see tracked packages omitted by a sparse checkout.
    fn missing_members(
        member: &str,
        tracked: &[BytePath],
        directories: &[PathBuf],
        graph_failures: &mut Vec<Finding>,
    ) {
        for path in tracked {
            let Some(native) = crate::pattern::native_path(path) else {
                continue;
            };
            if native.file_name().is_none_or(|name| name != "Cargo.toml") {
                continue;
            }
            let Some(parent) = native.parent() else {
                continue;
            };
            if !directories.iter().any(|directory| directory == parent)
                && parent.components().count() == Path::new(member).components().count()
                && Path::new(member)
                    .iter()
                    .zip(parent.iter())
                    .all(|(component, name)| {
                        name.to_str().is_some_and(|value| {
                            component
                                .to_str()
                                .is_some_and(|pattern| Self::glob_component_matches(pattern, value))
                        })
                    })
            {
                graph_failures.push(Finding::TraversalFailure {
                    path: path.display(),
                    message: format!(
                        "tracked manifest matching {member} is absent or not a regular file"
                    ),
                });
            }
        }
    }

    /// Whether a member uses only the supported `*` and `?` glob syntax.
    fn is_member_glob(member: &str) -> bool {
        (member.contains('*') || member.contains('?'))
            && !member
                .chars()
                .any(|character| matches!(character, '[' | ']' | '{' | '}'))
    }

    /// Expand a supported member glob to manifest-bearing directories.
    fn expand_member_glob(root: &Path, pattern: &str, failures: &mut Vec<Finding>) -> Vec<PathBuf> {
        let mut directories = vec![PathBuf::new()];
        let mut failed = |path: &Path, error: std::io::Error| {
            failures.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(path),
                message: error.to_string(),
            });
        };
        for component in pattern.split('/') {
            if component.contains('*') || component.contains('?') {
                let mut next = Vec::new();
                for directory in &directories {
                    let entries = match crate::observation::destination::read_path(
                        root,
                        &root.join(directory),
                    )
                    .and_then(std::fs::read_dir)
                    {
                        Ok(entries) => entries,
                        Err(error) => {
                            failed(directory, error);
                            continue;
                        }
                    };
                    for entry in entries {
                        let entry = match entry {
                            Ok(entry) => entry,
                            Err(error) => {
                                failed(directory, error);
                                continue;
                            }
                        };
                        let name = entry.file_name();
                        let Some(name) = name.to_str() else { continue };
                        if !name.eq_ignore_ascii_case(".git")
                            && Self::glob_component_matches(component, name)
                        {
                            let path = directory.join(name);
                            match entry.metadata() {
                                Ok(meta) if meta.is_dir() => next.push(path),
                                Err(error) => failed(&path, error),
                                Ok(_) => {}
                            }
                        }
                    }
                }
                directories = next;
            } else {
                for directory in &mut directories {
                    directory.push(component);
                }
            }
        }
        directories.retain(|directory| {
            let path = directory.join("Cargo.toml");
            match crate::observation::destination::read_file(root, &root.join(&path)) {
                Ok(_) => true,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => false,
                Err(error) => {
                    failed(&path, error);
                    false
                }
            }
        });
        directories.sort();
        directories.dedup();
        directories
    }

    /// Match one path component without allowing wildcards to cross `/`.
    fn glob_component_matches(pattern: &str, candidate: &str) -> bool {
        let candidate: Vec<_> = candidate.chars().collect();
        let mut previous = vec![false; candidate.len() + 1];
        previous[0] = true;

        for pattern_character in pattern.chars() {
            previous = if pattern_character == '*' {
                let mut matched = false;
                previous
                    .iter()
                    .map(|previously_matched| {
                        matched |= *previously_matched;
                        matched
                    })
                    .collect()
            } else {
                std::iter::once(false)
                    .chain(candidate.iter().zip(previous.iter()).map(
                        |(candidate_character, previously_matched)| {
                            *previously_matched
                                && (pattern_character == '?'
                                    || pattern_character == *candidate_character)
                        },
                    ))
                    .collect()
            };
        }

        previous.last().copied().unwrap_or_default()
    }

    fn read_manifest(
        root: &Path,
        directory: &Path,
        findings: &mut Vec<Finding>,
        graph_failures: &mut Vec<Finding>,
    ) -> Option<toml::Table> {
        use crate::observation::{WorkCounter as Counter, add_work};
        let _stage = crate::observation_span!("reader.manifest").entered();
        let relative = Self::manifest_path(directory);
        let mut failed = |finding: Finding| {
            graph_failures.push(finding.clone());
            findings.push(finding);
        };
        add_work(Counter::ReadAttempts, 1);
        add_work(Counter::ReadConfigurationAttempts, 1);
        let text = match crate::observation::destination::read_text(root, &root.join(&relative)) {
            Ok(text) => text,
            Err(error) => {
                add_work(Counter::ReadFailures, 1);
                failed(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&relative),
                    message: error.to_string(),
                });
                return None;
            }
        };
        add_work(Counter::FilesRead, 1);
        let bytes = u64::try_from(text.len()).unwrap_or(u64::MAX);
        add_work(Counter::BytesRead, bytes);
        add_work(Counter::ReadConfigurationBytes, bytes);
        add_work(Counter::ParseAttempts, 1);
        add_work(Counter::ParseTomlAttempts, 1);

        match toml::from_str::<toml::Table>(&text) {
            Ok(table) => Some(table),
            Err(error) => {
                add_work(Counter::ParseFailures, 1);
                add_work(Counter::ParseTomlFailures, 1);
                failed(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&relative),
                    message: error.to_string(),
                });
                None
            }
        }
    }

    fn manifest_path(directory: &Path) -> PathBuf {
        directory.join("Cargo.toml")
    }

    fn normalize(directory: &Path) -> Option<PathBuf> {
        crate::layers::join_relative(Path::new(""), directory)
    }

    // Only failed reads and parses cost the graph a manifest. Workspace
    // shape belongs to discovery, including an empty workspace table.
    pub(crate) fn graph_failures(&self) -> &[Finding] {
        &self.graph_failures
    }

    pub(crate) fn manifest(&self, directory: &Path) -> Option<&toml::Table> {
        self.manifests.get(directory)
    }

    /// Workspace members ordered by crate name.
    #[must_use]
    pub fn packages(&self) -> &[Package] {
        &self.packages
    }

    pub(crate) fn is_rust(&self, path: &Path) -> bool {
        path.extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("rs"))
            || self.targets.contains(path)
    }

    pub(crate) fn is_code(&self, path: &Path) -> bool {
        self.source_package(path).is_none_or(|package| {
            crate::legacy_profile::is_production_source(package.directory(), path)
        })
    }

    pub(crate) fn source_package(&self, path: &Path) -> Option<&Package> {
        self.packages()
            .iter()
            .filter(|package| path.starts_with(package.directory()))
            .max_by_key(|package| package.directory().components().count())
    }

    /// Failures encountered during generic manifest discovery.
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }
}

/// Owner activations indexed once for every policy projection.
#[derive(Debug)]
pub struct ActivationPlan {
    partitions: Vec<OwnerRow>,
    pairs: Vec<Pair>,
    owners_by_policy: BTreeMap<String, BTreeSet<String>>,
}

impl ActivationPlan {
    fn compile(snapshot: &Snapshot) -> Self {
        Self::from_parts(snapshot.partitions(), snapshot.policies())
    }

    pub(crate) fn from_parts(partitions: &[OwnerRow], pairs: &[Pair]) -> Self {
        let mut owners_by_policy: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

        for pair in pairs {
            if pair.family.is_none() {
                owners_by_policy
                    .entry(pair.policy.clone())
                    .or_default()
                    .insert(pair.owner.clone());
            }
        }

        Self {
            partitions: partitions.to_vec(),
            pairs: pairs.to_vec(),
            owners_by_policy,
        }
    }

    /// Activated owner-and-policy pairs in declaration order.
    #[must_use]
    pub fn pairs(&self) -> &[Pair] {
        &self.pairs
    }

    /// Owners activating one singleton policy.
    #[must_use]
    pub fn owners(&self, policy: &str) -> Option<&BTreeSet<String>> {
        self.owners_by_policy.get(policy)
    }

    /// The compiled routing view for one policy projection.
    #[must_use]
    pub fn subscription(&self, policy: &str) -> Subscription<'_> {
        Subscription::planned(&self.partitions, self.owners(policy))
    }
}

/// The exact ownership and finite prose surface of one label-calculus run.
#[derive(Debug)]
pub struct LabelPlan {
    adoption: Adoption,
    pub(crate) failures: Vec<Finding>,
    sources: Vec<PathBuf>,
}

impl LabelPlan {
    fn compile(
        snapshot: &Snapshot,
        topology: &TopologyPlan,
        workspace: &WorkspacePlan,
        activations: &ActivationPlan,
        publications: &PublicationPlan,
    ) -> Self {
        let mut adoption = index_signature(
            &[],
            None,
            publications.assemblies(),
            snapshot.kind_registry(),
            snapshot.root_owner(),
        )
        .with_declared_owners(snapshot.owners(), Some(snapshot.root_owner()))
        .with_imported(snapshot.normalized_imports())
        .with_unpublished(snapshot.unpublished());

        let mut path_owners: BTreeMap<_, _> = topology
            .partition()
            .attribution()
            .iter()
            .filter_map(|(path, owner)| {
                let prefix = Prefix::parse(owner)?;
                let owner = adoption.owner_of_prefix(&prefix)?.clone();
                let path = crate::pattern::native_path(path)?;
                Some((path, owner))
            })
            .collect();

        for package in workspace.packages() {
            let owner = (|| {
                if package.directory().as_os_str().is_empty() {
                    return Owner::new(snapshot.root_owner());
                }
                // A file-list partition need not admit the bare directory.
                // Use the partition's unique attribution, not row order.
                let declared = byte_path(&package.directory().join("Cargo.toml"))
                    .ok()
                    .and_then(|path| topology.partition().owner(&path));
                declared.map_or_else(
                    || owner_of_package(package, snapshot.root_owner()),
                    Owner::new,
                )
            })();
            path_owners.insert(package.directory().to_path_buf(), owner);
        }

        let mut inactive_prose = BTreeMap::new();
        for path in topology.corpus().participating() {
            let Some(native) = crate::pattern::native_path(path) else {
                continue;
            };
            let native = &native;
            if !is_markdown(native) {
                continue;
            }
            let Some(owner) = topology.partition().owner(path) else {
                continue;
            };
            if snapshot
                .non_participating()
                .iter()
                .any(|row| row.owner == owner)
            {
                continue;
            }
            if snapshot
                .nested()
                .iter()
                .any(|nested| nested.owner == owner && native.starts_with(&nested.root))
            {
                continue;
            }
            if !activations
                .owners("labels.mints-well-formed")
                .is_some_and(|owners| owners.contains(owner))
            {
                *inactive_prose.entry(Owner::new(owner)).or_insert(0) += 1;
            }
        }
        adoption = adoption
            .with_path_owners(path_owners)
            .with_inactive_prose(inactive_prose);

        let mut failures = Vec::new();
        let sources =
            activations
                .owners("labels.mints-well-formed")
                .map_or_else(Vec::new, |owners| {
                    topology.corpus().planned_paths(
                        |path, native| {
                            is_markdown(native)
                                && topology
                                    .partition()
                                    .owner(path)
                                    .is_some_and(|owner| owners.contains(owner))
                        },
                        &mut failures,
                    )
                });

        Self {
            adoption,
            failures,
            sources,
        }
    }

    /// The exact adoption relation consumed by the label engine.
    #[must_use]
    pub const fn adoption(&self) -> &Adoption {
        &self.adoption
    }

    /// Participating prose paths in corpus byte order.
    #[must_use]
    pub fn source_paths(&self) -> &[PathBuf] {
        &self.sources
    }

    /// Report unavailable names alongside failures from opening the other prose.
    #[must_use]
    pub fn read(&self, root: &Path) -> (Vec<Source>, Vec<Finding>) {
        use crate::observation::{WorkCounter as Counter, add_work};
        let _stage = crate::observation_span!("labels.read").entered();
        let mut findings = self.failures.clone();
        let sources = self
            .sources
            .iter()
            .filter_map(|path| {
                add_work(Counter::ReadAttempts, 1);
                add_work(Counter::ReadOriginalAttempts, 1);
                match crate::observation::destination::read_text(root, &root.join(path)) {
                    Ok(text) => {
                        add_work(Counter::FilesRead, 1);
                        let bytes = u64::try_from(text.len()).unwrap_or(u64::MAX);
                        add_work(Counter::BytesRead, bytes);
                        add_work(Counter::ReadOriginalBytes, bytes);
                        Some(Source::new(path.clone(), text))
                    }
                    Err(error) => {
                        add_work(Counter::ReadFailures, 1);
                        findings.push(Finding::input_failure(path, &error));
                        None
                    }
                }
            })
            .collect();

        (sources, findings)
    }
}

pub fn is_markdown(path: &Path) -> bool {
    path.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("md"))
}

/// One finite source attributed to its package or declared Python owner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileSource {
    package: String,
    owner: String,
    package_directory: PathBuf,
    path: PathBuf,
}

impl ProfileSource {
    pub(crate) fn new(package: &Package, path: PathBuf) -> Self {
        Self {
            package: package.name().to_owned(),
            owner: package.name().to_owned(),
            package_directory: package.directory().to_path_buf(),
            path,
        }
    }

    /// The workspace package owning the source.
    #[must_use]
    pub fn package(&self) -> &str {
        &self.package
    }

    /// The partition owner used by the claim and test-label registries.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The package root used by profile classification.
    #[must_use]
    pub fn package_directory(&self) -> &Path {
        &self.package_directory
    }

    pub(crate) fn area(&self) -> Option<crate::profile::Area> {
        crate::profile::classify(self.package_directory(), self.path())
    }

    /// The repository-relative source path.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.path
    }
}

/// The finite Rust surfaces used by the census and projection family.
#[derive(Debug)]
pub struct ProfilePlan {
    pub(crate) failures: Vec<Finding>,
    // The readers take ordered slices. One list would need a filtered copy for each.
    sources: Vec<ProfileSource>,
    comments: Vec<ProfileSource>,
    constant_sources: Vec<ProfileSource>,
}

impl ProfilePlan {
    fn compile(topology: &TopologyPlan, workspace: &WorkspacePlan) -> Self {
        let mut failures = Vec::new();
        let mut sources = Vec::new();
        let mut comments = Vec::new();
        let mut constant_sources = Vec::new();
        for path in topology
            .corpus()
            .planned_paths(|_, path| workspace.is_rust(path), &mut failures)
        {
            let package = workspace.source_package(&path);
            let mut source = package.map_or_else(
                || ProfileSource {
                    package: String::new(),
                    owner: String::new(),
                    package_directory: path.clone(),
                    path: path.clone(),
                },
                |package| ProfileSource::new(package, path.clone()),
            );
            let area = source.area();
            if area == Some(crate::profile::Area::Unit) {
                // Constants use the package identity even in a split partition.
                constant_sources.push(source.clone());
            }
            if let Ok(key) = byte_path(&path)
                && let Some(owner) = topology.partition().owner(&key)
            {
                owner.clone_into(&mut source.owner);
            }
            if area.is_some() {
                sources.push(source.clone());
            }
            comments.push(source);
        }
        // Keep the package and path order used by the writers.
        let order = |a: &ProfileSource, b: &ProfileSource| {
            (a.package(), a.path()).cmp(&(b.package(), b.path()))
        };
        sources.sort_by(order);
        constant_sources.sort_by(order);

        for native in topology.corpus().planned_paths(
            |key, path| {
                let relative = workspace
                    .source_package(path)
                    .and_then(|package| path.strip_prefix(package.directory()).ok())
                    .unwrap_or(path);
                topology.partition().owner(key).is_some() && crate::python::is_test_path(relative)
            },
            &mut failures,
        ) {
            let package = workspace.source_package(&native);
            let Some(owner) = byte_path(&native)
                .ok()
                .and_then(|path| topology.partition().owner(&path))
            else {
                continue;
            };
            let owner = owner.to_owned();
            sources.push(ProfileSource {
                package: package.map_or_else(|| owner.clone(), |package| package.name().to_owned()),
                owner,
                package_directory: native.clone(),
                path: native,
            });
        }

        comments.extend(
            sources
                .iter()
                .filter(|source| crate::python::is_python(source.path()))
                .cloned(),
        );
        Self {
            failures,
            sources,
            comments,
            constant_sources,
        }
    }

    /// Rust files selected for commentary, including those outside packages.
    #[must_use]
    pub fn comments(&self) -> &[ProfileSource] {
        &self.comments
    }

    /// Sources shared by the test and matrix passes.
    #[must_use]
    pub fn sources(&self) -> &[ProfileSource] {
        &self.sources
    }

    /// Census sources whose file owner activates this profile.
    #[must_use]
    pub fn sources_for(&self, policy: &str, activations: &ActivationPlan) -> Vec<ProfileSource> {
        let subscription = activations.subscription(policy);
        let inputs = if policy == "profile.todos-conform" {
            &self.comments
        } else {
            &self.sources
        };
        inputs
            .iter()
            .filter(|source| {
                subscription.governs(source.path())
                    && (policy != "profile.todos-conform"
                        || !crate::python::is_python(source.path()))
            })
            .cloned()
            .collect()
    }

    /// Production sources read by the constant profile.
    #[must_use]
    pub fn constant_sources(&self) -> &[ProfileSource] {
        &self.constant_sources
    }
}

/// Typed selections for the three content policies.
#[derive(Debug)]
pub struct ContentPlan {
    spdx: crate::spdx::SelectionPlan,
    interchange: crate::interchange::SelectionPlan,
    references: crate::reference::SelectionPlan,
}

impl ContentPlan {
    fn compile(snapshot: &Snapshot, topology: &TopologyPlan) -> Self {
        let attribution = topology.partition().attribution_view();

        Self {
            spdx: crate::spdx::selection_plan(snapshot.spdx(), &attribution),
            interchange: crate::interchange::selection_plan(snapshot.interchange(), &attribution),
            references: crate::reference::selection_plan(snapshot.references(), &attribution),
        }
    }

    /// The constitutive SPDX selection.
    #[must_use]
    pub const fn spdx(&self) -> &crate::spdx::SelectionPlan {
        &self.spdx
    }

    /// The interchange exclusion-and-gloss selection.
    #[must_use]
    pub const fn interchange(&self) -> &crate::interchange::SelectionPlan {
        &self.interchange
    }

    /// The file-path exclusion-and-gloss selection.
    #[must_use]
    pub const fn references(&self) -> &crate::reference::SelectionPlan {
        &self.references
    }
}

/// One migration census paired with the ratchet rows it is judged against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BurnRun {
    list: BurnList,
    declared: Vec<RegisterRow>,
}

impl BurnRun {
    /// The family and finite surfaces the census reads.
    #[must_use]
    pub const fn list(&self) -> &BurnList {
        &self.list
    }

    /// The declared ratchet rows for this family.
    #[must_use]
    pub fn declared(&self) -> &[RegisterRow] {
        &self.declared
    }
}

/// The finite migration schedule compiled once from the declared snapshot.
#[derive(Debug)]
pub struct MigrationPlan {
    runs: Vec<BurnRun>,
    findings: Vec<Finding>,
}

impl MigrationPlan {
    fn compile(snapshot: &Snapshot) -> Self {
        let runs = index_burn_lists(snapshot)
            .into_iter()
            .map(|list| BurnRun {
                declared: declared_rows(snapshot, list.family()),
                list,
            })
            .collect();
        let findings = undeclared_surfaces(snapshot);

        Self { runs, findings }
    }

    /// Burn-family runs in the catalog's stable order.
    #[must_use]
    pub fn runs(&self) -> &[BurnRun] {
        &self.runs
    }

    /// Findings formed while compiling the migration schedule.
    #[must_use]
    pub fn findings(&self) -> &[Finding] {
        &self.findings
    }
}

/// One publication programme run, carrying both owner and assembly.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AssemblyRun {
    owner: String,
    assembly: Assembly,
}

impl AssemblyRun {
    /// The owner declaring the publication.
    #[must_use]
    pub fn owner(&self) -> &str {
        &self.owner
    }

    /// The assembly to verify or publish.
    #[must_use]
    pub const fn assembly(&self) -> &Assembly {
        &self.assembly
    }
}

/// Publication rows with their derived targets and containment defects.
#[derive(Debug)]
pub struct PublicationPlan {
    runs: Vec<AssemblyRun>,
    assemblies: Vec<Assembly>,
    generated_targets: Vec<PathBuf>,
    defects: Vec<PublicationDefect>,
}

impl PublicationPlan {
    fn compile(snapshot: &Snapshot) -> Self {
        let publications = Publications::new(snapshot.declared_publications());
        let runs = publications
            .rows()
            .iter()
            .map(|publication| AssemblyRun {
                owner: publication.owner().to_owned(),
                assembly: publication.assembly().clone(),
            })
            .collect();
        let assemblies = publications
            .rows()
            .iter()
            .map(|publication| publication.assembly().clone())
            .collect();
        let generated_targets = publications.generated_targets();
        let defects = publications.defects();

        Self {
            runs,
            assemblies,
            generated_targets,
            defects,
        }
    }

    /// Typed publication runs in declaration order.
    #[must_use]
    pub fn runs(&self) -> &[AssemblyRun] {
        &self.runs
    }

    /// Assemblies in publication declaration order.
    #[must_use]
    pub fn assemblies(&self) -> &[Assembly] {
        &self.assemblies
    }

    /// Generated targets derived once from the publication rows.
    #[must_use]
    pub fn generated_targets(&self) -> &[PathBuf] {
        &self.generated_targets
    }

    /// Generator uniqueness and self-containment defects.
    #[must_use]
    pub fn defects(&self) -> &[PublicationDefect] {
        &self.defects
    }
}

/// Activated dependency templates and their deterministic run order.
#[derive(Debug)]
pub struct DependencyPlan {
    pairs: Vec<Pair>,
    requirements: Vec<DependencyRequirement>,
    schedule: Vec<Pair>,
}

#[derive(Debug)]
struct DependencyRequirement {
    requiring: Pair,
    scope: Scope,
    owner: RequiredOwner,
    policy: &'static str,
}

#[derive(Debug)]
enum RequiredOwner {
    Exact(String),
    Cited,
}

impl DependencyPlan {
    fn compile(snapshot: &Snapshot) -> Self {
        Self::from_parts(snapshot.policies(), Some(snapshot.root_owner()))
    }

    pub(crate) fn from_parts(pairs: &[Pair], root_owner: Option<&str>) -> Self {
        let mut requirements = Vec::new();

        for pair in pairs {
            let Some(policy) = catalogued(&pair.policy) else {
                continue;
            };

            for dependency in policy.dependencies {
                let owner = match dependency.scope {
                    Scope::SameOwner => RequiredOwner::Exact(pair.owner.clone()),
                    Scope::FixedOwner => {
                        let Some(root_owner) = root_owner else {
                            continue;
                        };
                        RequiredOwner::Exact(root_owner.to_owned())
                    }
                    Scope::CitedOwner => RequiredOwner::Cited,
                };
                requirements.push(DependencyRequirement {
                    requiring: pair.clone(),
                    scope: dependency.scope,
                    owner,
                    policy: dependency.policy,
                });
            }
        }

        let schedule = dependency_schedule(pairs, &requirements);

        Self {
            pairs: pairs.to_vec(),
            requirements,
            schedule,
        }
    }

    /// Only a cited-owner prerequisite needs edges from the selected owner.
    pub(crate) fn needs_citations(&self, owner: Option<&str>) -> bool {
        self.requirements.iter().any(|edge| {
            matches!(edge.owner, RequiredOwner::Cited)
                && owner.is_none_or(|name| name == edge.requiring.owner)
        })
    }

    /// Dependency findings instantiated by the cited-owner relation.
    #[must_use]
    pub fn verify(&self, citations: &[CitedEdge]) -> Vec<Finding> {
        let declared: BTreeSet<&Pair> = self.pairs.iter().collect();
        let cited = first_citations(citations);
        let mut findings = Vec::new();

        for requirement in &self.requirements {
            match &requirement.owner {
                RequiredOwner::Exact(owner) => {
                    record_missing(&declared, requirement, owner, None, &mut findings);
                }
                RequiredOwner::Cited => {
                    for ((owner, target), location) in &cited {
                        if owner == &requirement.requiring.owner {
                            record_missing(
                                &declared,
                                requirement,
                                target,
                                Some(location),
                                &mut findings,
                            );
                        }
                    }
                }
            }
        }

        findings.sort_by(|left, right| dependency_sort_key(left).cmp(&dependency_sort_key(right)));
        findings
    }

    /// A stable prerequisite-before-dependent schedule over activated pairs.
    #[must_use]
    pub fn schedule(&self) -> &[Pair] {
        &self.schedule
    }
}

fn first_citations(citations: &[CitedEdge]) -> BTreeMap<(String, String), Location> {
    let mut first: BTreeMap<(String, String), Location> = BTreeMap::new();

    for edge in citations {
        let key = (edge.owner.clone(), edge.target.clone());
        first
            .entry(key)
            .and_modify(|held| {
                if edge.location < *held {
                    *held = edge.location.clone();
                }
            })
            .or_insert_with(|| edge.location.clone());
    }

    first
}

fn record_missing(
    declared: &BTreeSet<&Pair>,
    requirement: &DependencyRequirement,
    owner: &str,
    location: Option<&Location>,
    findings: &mut Vec<Finding>,
) {
    let required = Pair::singleton(owner, requirement.policy);

    if !declared.contains(&required) {
        findings.push(Finding::MissingPolicyDependency {
            owner: requirement.requiring.owner.clone(),
            policy: requirement.requiring.policy.clone(),
            scope: requirement.scope.as_str(),
            required_owner: required.owner,
            required_policy: required.policy,
            location: location.cloned(),
        });
    }
}

fn dependency_sort_key(finding: &Finding) -> (&str, &str, &str, &str, &str) {
    match finding {
        Finding::MissingPolicyDependency {
            owner,
            policy,
            scope,
            required_owner,
            required_policy,
            ..
        } => (owner, policy, scope, required_owner, required_policy),
        _ => ("", "", "", "", ""),
    }
}

fn dependency_schedule(pairs: &[Pair], requirements: &[DependencyRequirement]) -> Vec<Pair> {
    let declared: BTreeSet<Pair> = pairs.iter().cloned().collect();
    let mut successors: BTreeMap<Pair, BTreeSet<Pair>> = BTreeMap::new();
    let mut indegree: BTreeMap<Pair, usize> =
        declared.iter().cloned().map(|pair| (pair, 0)).collect();

    for requirement in requirements {
        let required: Vec<Pair> = match &requirement.owner {
            RequiredOwner::Exact(owner) => vec![Pair::singleton(owner, requirement.policy)],
            RequiredOwner::Cited => declared
                .iter()
                .filter(|candidate| {
                    candidate.owner != requirement.requiring.owner
                        && candidate.policy == requirement.policy
                        && candidate.family.is_none()
                })
                .cloned()
                .collect(),
        };

        for required in required {
            if !declared.contains(&required) || required == requirement.requiring {
                continue;
            }
            if successors
                .entry(required)
                .or_default()
                .insert(requirement.requiring.clone())
            {
                *indegree.entry(requirement.requiring.clone()).or_default() += 1;
            }
        }
    }

    let mut ready: BTreeSet<Pair> = indegree
        .iter()
        .filter(|(_pair, degree)| **degree == 0)
        .map(|(pair, _degree)| pair.clone())
        .collect();
    let mut ordered = Vec::with_capacity(declared.len());

    while let Some(pair) = ready.pop_first() {
        if let Some(dependents) = successors.get(&pair) {
            for dependent in dependents {
                let Some(degree) = indegree.get_mut(dependent) else {
                    continue;
                };
                *degree -= 1;
                if *degree == 0 {
                    ready.insert(dependent.clone());
                }
            }
        }
        ordered.push(pair);
    }

    if ordered.len() != declared.len() {
        let remaining: Vec<Pair> = declared
            .into_iter()
            .filter(|pair| !ordered.contains(pair))
            .collect();
        ordered.extend(remaining);
    }

    ordered
}

fn materialize(
    root: &Path,
    universe: UniverseKind,
    ignore: &[IgnoreRow],
    skip_worktree: &mut BTreeSet<BytePath>,
) -> (Vec<BytePath>, BTreeSet<BytePath>, Vec<Finding>) {
    match universe {
        UniverseKind::GitTracked => {
            let (base, findings) = read_index(root, skip_worktree);
            (base, BTreeSet::new(), findings)
        }
        UniverseKind::AsWritten => {
            let (base, findings) = as_written(root);
            (base, BTreeSet::new(), findings)
        }
        UniverseKind::TrackedExclusive => tracked_exclusive(root, ignore, skip_worktree),
    }
}

fn indexed_absence(key: &BytePath, skip_worktree: &BTreeSet<BytePath>) -> Finding {
    let path = key.display();
    if skip_worktree.contains(key) {
        Finding::TraversalFailure {
            message: crate::repair::missing_input(&path, true),
            path,
        }
    } else {
        Finding::MissingTrackedPath { path }
    }
}

// Display escapes preserve slashes. Match only whole path components.
pub fn folder_failure<'a>(key: &BytePath, failures: &'a [Finding]) -> Option<&'a Finding> {
    let name = key.display();
    failures
        .iter()
        .filter_map(|finding| {
            let Finding::TraversalFailure { path, .. } = finding else {
                return None;
            };
            (path == "."
                || name == *path
                || name
                    .strip_prefix(path)
                    .is_some_and(|tail| tail.starts_with('/')))
            .then_some((path.len(), finding))
        })
        .max_by_key(|(depth, _)| *depth)
        .map(|(_, finding)| finding)
}

fn tracked_exclusive(
    root: &Path,
    ignore: &[IgnoreRow],
    skip_worktree: &mut BTreeSet<BytePath>,
) -> (Vec<BytePath>, BTreeSet<BytePath>, Vec<Finding>) {
    let (base, mut findings) = read_index(root, skip_worktree);
    if base.is_empty() && !findings.is_empty() {
        return (base, BTreeSet::new(), findings);
    }
    let (checkout, walk_findings) = walk_as_written(root, true);

    let tracked: BTreeSet<_> = base.iter().cloned().collect();
    let written: BTreeSet<_> = checkout.into_iter().collect();

    for path in written.difference(&tracked) {
        if ignore.iter().all(|row| !row.matches(path)) {
            findings.push(Finding::UntrackedPath {
                path: path.display(),
            });
        }
    }

    let missing: BTreeSet<_> = tracked.difference(&written).cloned().collect();
    let mut counts = BTreeMap::new();
    for key in &missing {
        if let Some(Finding::TraversalFailure { path, .. }) = folder_failure(key, &walk_findings) {
            *counts.entry(path.clone()).or_insert(0_usize) += 1;
        } else {
            findings.push(indexed_absence(key, skip_worktree));
        }
    }
    for mut failure in walk_findings {
        if let Finding::TraversalFailure { path, message } = &mut failure
            && let Some(count) = counts.remove(path)
        {
            let files = if count == 1 {
                "1 tracked file in it was".to_owned()
            } else {
                format!("{count} tracked files in it were")
            };
            *message = format!("{message} {files} not checked.");
        }
        findings.push(failure);
    }
    (base, missing, findings)
}

/// Enumerate repository paths in their recorded bytes, retaining traversal refusals.
#[must_use]
pub fn git_tracked(root: &Path) -> (Vec<BytePath>, Vec<Finding>) {
    read_index(root, &mut BTreeSet::new())
}

fn read_index(
    root: &Path,
    skip_worktree: &mut BTreeSet<BytePath>,
) -> (Vec<BytePath>, Vec<Finding>) {
    let mut findings = Vec::new();
    let output = match superloop_publication_profile::git(root)
        .args(["ls-files", "-t", "-z"])
        .output()
    {
        Ok(output) if output.status.success() => output.stdout,
        Ok(output) => {
            findings.push(Finding::TraversalFailure {
                path: root.display().to_string(),
                message: format!(
                    "git ls-files: {}",
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
            });
            return (Vec::new(), findings);
        }
        Err(error) => {
            findings.push(Finding::TraversalFailure {
                path: root.display().to_string(),
                message: format!("git ls-files: {error}"),
            });
            return (Vec::new(), findings);
        }
    };
    tracked_records(&output, skip_worktree)
}

/// Parse tagged NUL-delimited records from `git ls-files -t -z`; a refused
/// record becomes a traversal failure named by its reversible byte display.
fn tracked_records(
    output: &[u8],
    skip_worktree: &mut BTreeSet<BytePath>,
) -> (Vec<BytePath>, Vec<Finding>) {
    let mut paths = Vec::new();
    let mut findings = Vec::new();

    for record in output
        .split(|&byte| byte == 0)
        .filter(|record| !record.is_empty())
    {
        let [tag, b' ', name @ ..] = record else {
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::reversible(record),
                message: "missing git ls-files status".into(),
            });
            continue;
        };
        match BytePath::from_bytes(name.to_vec()) {
            Ok(path) => {
                if *tag == b'S' {
                    skip_worktree.insert(path.clone());
                }
                paths.push(path);
            }
            Err(defect) => findings.push(Finding::TraversalFailure {
                path: crate::pattern::reversible(name),
                message: defect.to_string(),
            }),
        }
    }

    paths.sort();
    (paths, findings)
}

fn as_written(root: &Path) -> (Vec<BytePath>, Vec<Finding>) {
    walk_as_written(root, false)
}

fn walk_as_written(root: &Path, skip_git: bool) -> (Vec<BytePath>, Vec<Finding>) {
    let mut paths = Vec::new();
    let mut findings = Vec::new();

    collect_as_written(root, Path::new(""), &mut paths, &mut findings, skip_git);
    paths.sort();
    paths.dedup();

    (paths, findings)
}

fn collect_as_written(
    root: &Path,
    relative: &Path,
    paths: &mut Vec<BytePath>,
    findings: &mut Vec<Finding>,
    skip_git: bool,
) {
    let folder = if relative.as_os_str().is_empty() {
        ".".to_owned()
    } else {
        crate::pattern::display_path(relative)
    };
    let unlisted = |error: std::io::Error| Finding::TraversalFailure {
        path: folder.clone(),
        message: format!("could not be listed. {error}. Restore access and run the command again."),
    };
    let entries = match fs::read_dir(root.join(relative)) {
        Ok(entries) => entries,
        Err(error) => {
            findings.push(unlisted(error));
            return;
        }
    };
    for entry in entries {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                findings.push(unlisted(error));
                continue;
            }
        };
        let child = relative.join(entry.file_name());
        if skip_git && entry.file_name().eq_ignore_ascii_case(".git") {
            continue;
        }
        let file_type = match entry.file_type() {
            Ok(file_type) => file_type,
            Err(error) => {
                findings.push(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&child),
                    message: format!(
                        "could not be inspected. {error}. Restore access and run the command again."
                    ),
                });
                continue;
            }
        };

        if file_type.is_dir() {
            collect_as_written(root, &child, paths, findings, skip_git);
            continue;
        }
        if skip_git && !(file_type.is_file() || file_type.is_symlink()) {
            continue;
        }

        match byte_path(&child) {
            Ok(path) => paths.push(path),
            Err(message) => findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(&child),
                message,
            }),
        }
    }
}

#[cfg(unix)]
pub fn byte_path(path: &Path) -> Result<BytePath, String> {
    use std::os::unix::ffi::OsStrExt as _;

    BytePath::from_bytes(path.as_os_str().as_bytes().to_vec()).map_err(|error| error.to_string())
}

#[cfg(not(unix))]
pub fn byte_path(path: &Path) -> Result<BytePath, String> {
    let bytes = crate::pattern::path_bytes(path)
        .ok_or_else(|| String::from("the native path is not text."))?;
    BytePath::from_bytes(bytes).map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::fs;
    use std::path::{Path, PathBuf};

    use tempfile::TempDir;

    use super::{
        CorpusPlan, DependencyPlan, ExecutionPlan, PartitionPlan, PathParticipation,
        PublicationPlan, TopologyPlan, WorkspacePlan, tracked_records,
    };
    use crate::code::CodeSurface;
    use crate::declaration::AbnfPattern;
    use crate::depend::CitedEdge;
    use crate::finding::{Finding, Location};
    use crate::pattern::{BytePath, PathDefect};
    use crate::program::{PrefixBound, PrefixNumbers};
    use crate::snapshot::{OwnerRow, Pair};
    use crate::universe::{IgnoreRow, UniverseKind};
    use crate::workspace::Package;

    /// Overlapping Rust facts share one parse, while test-only demand, package identity and extraction failure remain independent.
    /// Overlapping test and constant demand shares one parse; test-only fallback, package identity and independent extraction remain complete.
    ///
    /// Shared demand parses once, while an unplanned constant request remains complete.
    /// A test walker failure does not erase independently extracted constants.
    ///
    /// # Panics
    /// Panics only if the fixed source facts or their parse counts change.
    ///
    /// ´claim:plan:prepared-facts-share-demand-and-isolate-extraction´
    /// ´test:unit:prepared-facts-share-demand-and-isolate-extraction´
    #[test]
    fn prepared_facts_share_demand_and_isolate_extraction() {
        use super::ProfileSource;

        let source = ProfileSource {
            package: "demo".to_owned(),
            owner: "OWNER_A".to_owned(),
            package_directory: PathBuf::from("src"),
            path: PathBuf::from("src/lib.rs"),
        };
        let test_only = ProfileSource {
            path: PathBuf::from("src/tests/only.rs"),
            ..source.clone()
        };
        let other_package = ProfileSource {
            package: "other".to_owned(),
            owner: "OWNER_B".to_owned(),
            ..source.clone()
        };
        let mut facts = crate::source_facts::SourceFacts::new(
            &[source.clone(), test_only.clone(), other_package.clone()],
            std::slice::from_ref(&source),
        );
        let text = "#[test]\nfn alpha() {}\nconst LIMIT: usize = 7;\n";
        let tests = facts
            .tests(source.package(), source.path(), text)
            .expect("planned tests");
        assert_eq!(tests.len(), 1);
        assert_eq!(tests[0].function(), "alpha");
        assert_eq!(tests[0].package(), "demo");
        assert_eq!(tests[0].owner(), "demo");
        assert_eq!(source.owner(), "OWNER_A");
        let constants = facts
            .constants(source.package(), source.path(), text)
            .expect("planned constants");
        assert_eq!(constants.len(), 1);
        assert_eq!(constants[0].value(), Some("7"));
        assert_eq!(constants[0].package(), "demo");
        assert_eq!(facts.parse_count(), 1);

        let other = facts
            .tests(other_package.package(), other_package.path(), text)
            .expect("other package tests");
        assert_eq!(other[0].package(), "other");
        assert_eq!(other_package.owner(), "OWNER_B");
        assert_eq!(facts.parse_count(), 2);

        let test_only_text = "#[test]\nfn only() {}\nconst EXTRA: usize = 9;\n";
        let only = facts
            .tests(test_only.package(), test_only.path(), test_only_text)
            .expect("test-only source");
        assert_eq!(only[0].function(), "only");
        assert_eq!(facts.parse_count(), 3);
        let extra = facts
            .constants(test_only.package(), test_only.path(), test_only_text)
            .expect("unplanned constants fall back");
        assert_eq!(extra.len(), 1);
        assert_eq!(extra[0].value(), Some("9"));
        assert_eq!(facts.parse_count(), 4);

        let walker_failure = "probe! { #[test] fn }\nconst LIMIT: usize = 7;\n";
        assert!(
            facts
                .tests(source.package(), source.path(), walker_failure)
                .is_err()
        );
        assert_eq!(
            facts
                .constants(source.package(), source.path(), walker_failure)
                .expect("independent constants")[0]
                .value(),
            Some("7")
        );
        assert_eq!(facts.parse_count(), 5);
    }

    fn path(display: &str) -> BytePath {
        BytePath::from_bytes(display.as_bytes()).expect("a relative fixture path")
    }

    fn row(name: &str, pattern: &str) -> IgnoreRow {
        IgnoreRow::new(
            name,
            AbnfPattern::parse(pattern).expect("a compiling fixture pattern"),
        )
    }

    fn owner(name: &str, owner: &str, pattern: &str) -> OwnerRow {
        OwnerRow {
            name: name.to_owned(),
            owner: owner.to_owned(),
            pattern: AbnfPattern::parse(pattern).expect("a compiling ownership pattern"),
        }
    }

    fn write_workspace(root: &Path, members: &str) {
        fs::write(
            root.join("Cargo.toml"),
            format!("[workspace]\nmembers = [{members}]\n"),
        )
        .expect("write workspace manifest");
    }

    fn write_package(root: &Path, directory: &str, name: &str) {
        let directory = root.join(directory);
        fs::create_dir_all(&directory).expect("create package directory");
        fs::write(
            directory.join("Cargo.toml"),
            format!("[package]\nname = \"{name}\"\n"),
        )
        .expect("write package manifest");
    }

    const FIXTURE_OWNERS: &str = "namespace = \"org.example.linter.owners\"\n\
        version = [1, 0, 0]\n\
        \n\
        root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"DEMO\"]\n\
        partitions = [\
          { name = \"root-manifest\", owner = \"PROJECTA\", pattern = '%s\"Cargo.toml\"' },\
          { name = \"declared-surface\", owner = \"PROJECTA\", pattern = '%s\".linter\" [ \"/\" *VCHAR ]' },\
          { name = \"demo-package\", owner = \"DEMO\", pattern = '%s\"packages/demo\" [ \"/\" *VCHAR ]' },\
        ]\n\
        may_cite = []\n";

    const FIXTURE_ENVIRONMENTS: &str = "namespace = \"org.example.linter.environments\"\n\
        version = [1, 0, 0]\n\
        \n\
        reserved_kinds = [\"test\"]\n\
        reserved_extensions = [\"todo\"]\n\
        environments = [{ environment = \"Section\", kind = \"sec\" }]\n\
        extensions = []\n";

    const FIXTURE_OWNER_NAMES: &str = "namespace = \"class.linter.policy.owner.names\"\n\
        version = [1, 0, 0]\n\
        \n\
        [set.name-prefix-ignore]\n\
        example = \"example-\"\n";

    const FIXTURE_POLICIES: &str = "namespace = \"org.example.linter.policies\"\n\
        version = [1, 0, 0]\n\
        \n\
        policies = [\
          { owner = \"DEMO\", policy = \"labels.mints-well-formed\" },\
          { owner = \"DEMO\", policy = \"profile.tests-conform\" },\
          { owner = \"DEMO\", policy = \"projection.test-matrices-current\" },\
          { owner = \"DEMO\", policy = \"spdx.headers-conform\" },\
          { owner = \"DEMO\", policy = \"interchange.envelope-conform\" },\
          { owner = \"DEMO\", policy = \"references.file-paths-absent\" },\
          { owner = \"DEMO\", policy = \"legacy.section-references\" },\
        ]\n";

    const FIXTURE_LISTS: &str = "namespace = \"class.linter.lists\"\n\
        version = [1, 0, 0]\n\
        \n\
        [DEMO.\"labels.mints-well-formed\"]\nallowances = []\n\
        [DEMO.\"profile.tests-conform\"]\nallowances = []\n\
        [DEMO.\"projection.test-matrices-current\"]\nallowances = []\n\
        [DEMO.\"spdx.headers-conform\"]\npaths = []\n\
        [DEMO.\"interchange.envelope-conform\"]\npaths = []\n\
        [DEMO.\"references.file-paths-absent\"]\npath_counts = []\n\
        [DEMO.\"legacy.section-references\"]\n\
        path_counts = [{ path = \"packages/demo/docs/guide.md\", maximum = 1 }]\n";

    const FIXTURE_SHAPE: &str = "namespace = \"org.example.linter.shape\"\n\
        version = [1, 0, 0]\n\
        \n\
        universe = \"git-tracked\"\n\
        ignore = []\n";

    const FIXTURE_SPDX: &str = "namespace = \"class.linter.policy.spdx\"\n\
        version = [1, 0, 0]\n\
        \n\
        [set.identifier]\nfixture = \"GPL-3.0-or-later\"\n\
        [set.copyright]\nfixture = \"2026 Fixture contributors\"\n\
        [owners.DEMO.identifier]\n\
        exclude = []\n\
        partitions = [{ name = \"rust\", identifier = \"fixture\", pattern = '%s\"packages/demo/src\" [ \"/\" *VCHAR ]' }]\n\
        [owners.DEMO.copyright]\n\
        exclude = []\n\
        partitions = [{ name = \"rust\", copyright = \"fixture\", pattern = '%s\"packages/demo/src\" [ \"/\" *VCHAR ]' }]\n";

    const FIXTURE_INTERCHANGE: &str = "namespace = \"class.linter.policy.interchange\"\n\
        version = [1, 0, 0]\n\
        \n\
        [set.interchange-documents]\ncode = \"the fictional Rust surface\"\n\
        [owners.DEMO.interchange-documents]\n\
        exclude = [{ name = \"guide\", pattern = '%s\"packages/demo/docs/guide.md\"' }]\n\
        include = [{ name = \"rust\", interchange-documents = \"code\", pattern = '%s\"packages/demo/src\" [ \"/\" *VCHAR ]' }]\n";

    const FIXTURE_REFERENCES: &str = "namespace = \"class.linter.policy.references.path-linking\"\n\
        version = [1, 0, 0]\n\
        \n\
        [owners.DEMO.path-references]\n\
        exclude = [{ name = \"publication\", pattern = '%s\"packages/demo/docs/spec.md\"' }]\n";

    const FIXTURE_LEGACY: &str = "namespace = \"class.linter.policy.legacy.section-references\"\n\
        version = [1, 0, 0]\n\
        \n\
        [owners.DEMO]\n\
        prose = '%s\"packages/demo/docs\" [ \"/\" *VCHAR ]'\n\
        code = '%s\"packages/demo/src\" [ \"/\" *VCHAR ]'\n";

    const FIXTURE_PUBLICATIONS: &str = "namespace = \"class.linter.policy.assembly-publications\"\n\
        version = [1, 0, 0]\n\
        \n\
        [owners.DEMO]\n\
        guide = { parts = \"packages/demo/docs/spec\", target = \"packages/demo/docs/spec.md\" }\n";

    fn write_fixture(root: &Path, relative: &str, text: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().expect("fixture parent")).expect("create fixture parent");
        fs::write(path, text).expect("write fixture file");
    }

    fn execution_fixture() -> TempDir {
        let root = TempDir::new().expect("temporary root");
        let acute = '\u{b4}';

        for (relative, text) in [
            (".linter/owners.toml", FIXTURE_OWNERS),
            (".linter/environments.toml", FIXTURE_ENVIRONMENTS),
            (".linter/policy-owner-names.toml", FIXTURE_OWNER_NAMES),
            (".linter/policies.toml", FIXTURE_POLICIES),
            (".linter/lists.toml", FIXTURE_LISTS),
            (".linter/shape.toml", FIXTURE_SHAPE),
            (".linter/policy-spdx.toml", FIXTURE_SPDX),
            (".linter/policy-interchange.toml", FIXTURE_INTERCHANGE),
            (".linter/policy-references.toml", FIXTURE_REFERENCES),
            (
                ".linter/policy-legacy-section-references.toml",
                FIXTURE_LEGACY,
            ),
            (
                ".linter/policy-assembly-publications.toml",
                FIXTURE_PUBLICATIONS,
            ),
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"packages/demo\"]\nresolver = \"2\"\n",
            ),
            (
                "packages/demo/Cargo.toml",
                "[package]\nname = \"example-demo\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
            ),
            (
                "packages/demo/docs/guide.md",
                "## The quarry guide stands alone · `sec:fixture:guide`\n\nCites (`sec:fixture:guide`) and retires §4.2.\n",
            ),
            (
                "packages/demo/docs/spec/assembly.md",
                "| Part |\n| --- |\n| ``010-guide.md`` |\n",
            ),
            (
                "packages/demo/docs/spec/010-guide.md",
                "Fixture publication.\n",
            ),
            (
                "packages/demo/docs/spec.md",
                "<!-- Assembled from packages/demo/docs/spec/ under packages/demo/docs/spec/assembly.md. Edit the parts, not this file. -->\n\nFixture publication.\n",
            ),
        ] {
            write_fixture(root.path(), relative, text);
        }

        write_fixture(
            root.path(),
            "packages/demo/src/lib.rs",
            &format!(
                "// SPDX-License-Identifier: GPL-3.0-or-later\n\
                 // SPDX-FileCopyrightText: 2026 Fixture contributors\n\n\
                 /// Exercises the fixture.\n///\n/// {acute}test:unit:exercises-the-fixture{acute}\n\
                 #[test]\nfn exercises_the_fixture() {{}}\n\n\
                 pub const LIMIT: usize = 1;\n\
                 // TODO: replace the fictional limit after measurement\n"
            ),
        );

        crate::test_support::track_all(root.path());
        root
    }

    /// An activated matrix policy plans the package's folders without an
    /// optional prefix-stripping document.
    ///
    /// ´test:unit:matrix-activation-without-owner-names-plans-folders´
    #[test]
    fn matrix_activation_without_owner_names_plans_folders() {
        let root = execution_fixture();
        fs::remove_file(root.path().join(".linter/policy-owner-names.toml"))
            .expect("remove optional naming document");
        let plan = ExecutionPlan::compile(root.path(), crate::snapshot::configuration(root.path()))
            .expect("activated plan");
        let subscription = plan
            .activations()
            .subscription(crate::subscribe::TEST_MATRICES_POLICY);
        let (folders, findings) =
            crate::matrix::planned_folders(plan.profiles().sources(), None, &subscription);
        assert!(findings.is_empty(), "{findings:?}");
        assert!(
            folders
                .iter()
                .any(|folder| folder.readme().ends_with("packages/demo/src/README.md"))
        );
    }

    /// One policy owner can publish matrices for several workspace packages
    /// without a prefix-stripping document.
    ///
    /// ´test:unit:one-owner-plans-matrices-for-multiple-packages´
    #[test]
    fn one_owner_plans_matrices_for_multiple_packages() {
        let sources = [
            super::ProfileSource {
                package: "superloop-lint".to_owned(),
                owner: "SUPERLOOPLINT".to_owned(),
                package_directory: PathBuf::from("packages/superloop-lint"),
                path: PathBuf::from("packages/superloop-lint/src/lib.rs"),
            },
            super::ProfileSource {
                package: "superloop-publication-profile".to_owned(),
                owner: "SUPERLOOPLINT".to_owned(),
                package_directory: PathBuf::from("packages/superloop-publication-profile"),
                path: PathBuf::from("packages/superloop-publication-profile/src/lib.rs"),
            },
        ];
        let (folders, findings) = crate::matrix::planned_folders(
            &sources,
            None,
            &crate::subscribe::Subscription::fictional_all(),
        );
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(folders.len(), 2);
        assert_ne!(folders[0].label(), folders[1].label());
    }

    /// A governed package whose name cannot become a label owner reports the
    /// gap instead of making the activated matrix policy look clean.
    ///
    /// ´test:unit:underivable-package-name-reports-a-matrix-finding´
    #[test]
    fn underivable_package_name_reports_a_matrix_finding() {
        let sources = [super::ProfileSource {
            package: "my_crate".to_owned(),
            owner: "PROJECTB".to_owned(),
            package_directory: PathBuf::from("packages/my_crate"),
            path: PathBuf::from("packages/my_crate/src/lib.rs"),
        }];
        let (folders, findings) = crate::matrix::planned_folders(
            &sources,
            None,
            &crate::subscribe::Subscription::fictional_all(),
        );
        assert_eq!(folders.len(), 0);
        assert_eq!(findings.len(), 1);
        assert!(matches!(
            &findings[0],
            crate::finding::Finding::UnderivablePackageName { package, owner, .. }
                if package == "my_crate" && owner == "PROJECTA"
        ));
        assert_eq!(
            crate::application::EmittingPolicy::of(&findings[0]),
            Some(crate::subscribe::TEST_MATRICES_POLICY)
        );
    }

    /// The production folder projection credits an invalid folder name to its matrix pair and owner.
    ///
    /// ´test:unit:underivable-folder-name-reports-a-matrix-finding´
    #[test]
    fn underivable_folder_name_reports_a_matrix_finding() {
        let sources = [super::ProfileSource {
            package: "demo".to_owned(),
            owner: "PROJECTB".to_owned(),
            package_directory: PathBuf::from("packages/demo"),
            path: PathBuf::from("packages/demo/src/tests/Bad.Dir/case.rs"),
        }];
        let (folders, findings) = crate::matrix::planned_folders(
            &sources,
            None,
            &crate::subscribe::Subscription::fictional_all(),
        );
        assert_eq!(folders, []);
        assert_eq!(findings.len(), 1);
        assert!(matches!(
            &findings[0],
            crate::finding::Finding::UnderivableFolderMatrix { directory, owner }
                if directory == "packages/demo/src/tests/Bad.Dir" && owner == "PROJECTA"
        ));
        assert_eq!(
            crate::application::EmittingPolicy::of(&findings[0]),
            Some(crate::subscribe::TEST_MATRICES_POLICY)
        );
        let partition = super::PartitionPlan {
            counts: super::PartitionCounts::default(),
            attribution: std::collections::BTreeMap::new(),
            findings: Vec::new(),
        };
        assert_eq!(
            crate::application::governing_owner(&partition, &findings[0]),
            Some("PROJECTA")
        );
    }

    /// A refused record is the path a reader most needs exactly: the reversible
    /// display preserves its bytes, while lossy text `docs/../opaque�.md`
    /// names a file the repository does not carry.
    ///
    /// # Panics
    ///
    /// Panics only if these fixed records yield anything but one traversal
    /// failure, which the parser cannot arrange.
    ///
    /// ´claim:plan:a-refused-record-is-named-in-the-reversible-display´
    /// ´test:unit:a-refused-record-is-named-in-the-reversible-display´
    #[test]
    fn a_refused_record_is_named_in_the_reversible_display() {
        let (paths, findings) = tracked_records(
            b"H docs/a.md\0H docs/../opaque\xff.md\0",
            &mut BTreeSet::new(),
        );

        assert_eq!(paths, [path("docs/a.md")]);
        let [Finding::TraversalFailure { path, message }] = findings.as_slice() else {
            panic!("expected one traversal failure, got {findings:?}");
        };
        assert_eq!(path, "docs/../opaque%FF.md");
        assert_eq!(message, &PathDefect::TraversalComponent.to_string());
    }

    /// The declared universe kind alone selects tracked or as-written
    /// enumeration, and the as-written walk treats a symbolic link as one entry
    /// rather than following it.
    ///
    /// ´claim:plan:universe-kind-selects-one-byte-safe-materialization´
    /// ´test:unit:materializes-both-universe-kinds-without-following-links´
    #[test]
    fn materializes_both_universe_kinds_without_following_links() {
        let root = TempDir::new().expect("temporary root");
        fs::write(root.path().join("tracked.md"), "tracked").expect("write tracked source");
        crate::test_support::track_paths(root.path(), &[Path::new("tracked.md").to_path_buf()]);
        fs::write(root.path().join("draft.md"), "draft").expect("write untracked source");

        #[cfg(unix)]
        std::os::unix::fs::symlink("missing-target", root.path().join("link.md"))
            .expect("write fixture link");

        let tracked = CorpusPlan::compile(root.path(), UniverseKind::GitTracked, &[]);
        let written = CorpusPlan::compile(root.path(), UniverseKind::AsWritten, &[]);

        assert_eq!(tracked.base(), [path("tracked.md")]);
        assert!(written.base().contains(&path("tracked.md")));
        assert!(written.base().contains(&path("draft.md")));
        #[cfg(unix)]
        assert!(written.base().contains(&path("link.md")));
    }

    /// A tracked-exclusive corpus keeps the tracked base, reports a missing
    /// tracked path and an untracked checkout path, and lets a declared ignore
    /// row remove an untracked path without tallying it or walking version
    /// control's own store. An absent or untracked lock counts no ignore;
    /// a tracked lock counts one.
    ///
    /// ´claim:plan:a-tracked-exclusive-universe-holds-the-checkout-to-version-control´
    /// ´test:unit:a-tracked-exclusive-universe-holds-the-checkout-to-version-control´
    #[test]
    fn a_tracked_exclusive_universe_holds_the_checkout_to_version_control() {
        let root = TempDir::new().expect("temporary root");
        fs::write(root.path().join("kept.md"), "kept").expect("write kept source");
        fs::write(root.path().join("gone.md"), "gone").expect("write tracked source");
        crate::test_support::track_paths(
            root.path(),
            &[PathBuf::from("kept.md"), PathBuf::from("gone.md")],
        );
        fs::remove_file(root.path().join("gone.md")).expect("remove tracked source");
        fs::write(root.path().join("draft.md"), "draft").expect("write untracked source");
        fs::create_dir(root.path().join("notes")).expect("create notes directory");
        fs::write(root.path().join("notes/scratch.md"), "scratch").expect("write ignored source");

        let ignore = [
            row("scratch", r#"%s"notes/scratch.md""#),
            row("consumer-lockfile", r#"%s"Cargo.lock""#),
        ];
        let corpus = CorpusPlan::compile(root.path(), UniverseKind::TrackedExclusive, &ignore);

        assert_eq!(corpus.base(), [path("gone.md"), path("kept.md")]);
        assert_eq!(
            corpus.participating(),
            &BTreeSet::from([path("gone.md"), path("kept.md")])
        );
        assert_eq!(
            corpus.findings(),
            &[
                Finding::UntrackedPath {
                    path: "draft.md".to_owned(),
                },
                Finding::MissingTrackedPath {
                    path: "gone.md".to_owned(),
                },
            ]
        );
        assert!(corpus.ignored().is_empty());
        assert!(corpus.ignored_by().is_empty());

        fs::write(root.path().join("Cargo.lock"), "private lock").expect("untracked lock");
        let untracked = CorpusPlan::compile(root.path(), UniverseKind::TrackedExclusive, &ignore);
        assert!(untracked.ignored_by().is_empty());
        assert!(!untracked.base().contains(&path("Cargo.lock")));

        crate::test_support::track_paths(root.path(), &[PathBuf::from("Cargo.lock")]);
        let tracked = CorpusPlan::compile(root.path(), UniverseKind::TrackedExclusive, &ignore);
        assert_eq!(tracked.ignored_by().get("consumer-lockfile"), Some(&1));
        assert!(tracked.ignored().contains(&path("Cargo.lock")));
    }

    /// A missing tracked path remains selected. Its iterator returns the corpus failure and gives readers no native path to open.
    ///
    /// # Panics
    ///
    /// Panics only if the temporary fixture cannot be created, written, tracked, or removed.
    ///
    /// ´claim:plan:a-missing-tracked-path-is-read-by-no-reader´
    /// ´test:unit:a-missing-tracked-path-is-read-by-no-reader´
    #[test]
    fn a_missing_tracked_path_is_read_by_no_reader() {
        let root = TempDir::new().expect("temporary root");
        fs::write(root.path().join("kept.md"), "kept").expect("write kept source");
        fs::write(root.path().join("gone.md"), "gone").expect("write tracked source");
        crate::test_support::track_paths(
            root.path(),
            &[PathBuf::from("kept.md"), PathBuf::from("gone.md")],
        );
        fs::remove_file(root.path().join("gone.md")).expect("remove tracked source");

        let corpus = CorpusPlan::compile(root.path(), UniverseKind::TrackedExclusive, &[]);

        assert_eq!(
            corpus.findings(),
            &[Finding::MissingTrackedPath {
                path: "gone.md".to_owned(),
            }]
        );
        assert!(corpus.participating().contains(&path("gone.md")));
        assert_eq!(corpus.missing(), &BTreeSet::from([path("gone.md")]));
        let mut errors = Vec::new();
        let paths = corpus.planned_paths(|_, _| true, &mut errors);
        assert!(!paths.contains(&PathBuf::from("gone.md")));
        assert_eq!(errors, corpus.findings());
    }

    /// Ignore is removed once while its membership remains inspectable, so an
    /// ignored path participates in no projection and is distinguishable from a
    /// path the base never held.
    ///
    /// ´claim:plan:ignored-and-absent-are-distinct-nonparticipation-states´
    /// ´test:unit:distinguishes-an-ignored-path-from-one-that-was-absent´
    #[test]
    fn distinguishes_an_ignored_path_from_one_that_was_absent() {
        let root = TempDir::new().expect("temporary root");
        fs::create_dir(root.path().join("quarry")).expect("create fixture directory");
        fs::write(root.path().join("quarry/kept.md"), "kept").expect("write kept source");
        fs::write(root.path().join("quarry/draft.md"), "draft").expect("write ignored source");

        let ignore = [row("draft", r#"%s"quarry/draft.md""#)];
        let corpus = CorpusPlan::compile(root.path(), UniverseKind::AsWritten, &ignore);
        let kept = path("quarry/kept.md");
        let draft = path("quarry/draft.md");
        let absent = path("quarry/absent.md");

        assert_eq!(
            corpus.participation(&kept),
            PathParticipation::Participating
        );
        assert_eq!(corpus.participation(&draft), PathParticipation::Ignored);
        assert_eq!(corpus.participation(&absent), PathParticipation::Absent);
        assert!(!corpus.natives.contains_key(&draft));
        assert_eq!(corpus.ignored_by().get("draft"), Some(&1));
    }

    /// A path is the bytes version control recorded, and the grammar decides
    /// those bytes. The corpus therefore retains a non-text path instead of
    /// turning the path away, with its native form for content readers wherever
    /// the platform has one.
    ///
    /// ´claim:plan:a-path-that-is-not-text-enters-the-corpus´
    /// ´test:unit:admits-one-non-text-path-into-the-corpus´
    #[test]
    fn admits_one_non_text_path_into_the_corpus() {
        let root = TempDir::new().expect("temporary root");
        let Some(_native) =
            crate::test_support::byte_named_fixture(root.path(), b"opaque\xff", "opaque")
        else {
            return;
        };
        let path = BytePath::from_bytes(b"opaque\xff".to_vec()).expect("relative byte path");
        let corpus = CorpusPlan::compile(root.path(), UniverseKind::AsWritten, &[]);

        assert!(corpus.participating().contains(&path));
        assert!(corpus.natives.contains_key(&path));
        assert_eq!(corpus.natives.len(), corpus.participating().len());
    }

    /// Generic selection begins inside one owner share, admits by the inclusion
    /// union, and subtracts the exclusion union.
    ///
    /// ´claim:plan:selection-is-owner-bounded-and-subtractive´
    /// ´test:unit:bounds-selection-by-owner-before-subtracting-exclusions´
    #[test]
    fn bounds_selection_by_owner_before_subtracting_exclusions() {
        let root = TempDir::new().expect("temporary root");
        fs::create_dir_all(root.path().join("quarry/docs/notes")).expect("create quarry tree");
        fs::create_dir_all(root.path().join("spoil/docs")).expect("create spoil tree");
        fs::write(root.path().join("quarry/docs/slate.md"), "slate").expect("write slate");
        fs::write(root.path().join("quarry/docs/notes/draft.md"), "draft").expect("write draft");
        fs::write(root.path().join("spoil/docs/heap.md"), "heap").expect("write heap");

        let corpus = CorpusPlan::compile(root.path(), UniverseKind::AsWritten, &[]);
        let rows = [
            owner("quarry", "QUARRY", r#"%s"quarry" [ "/" *VCHAR ]"#),
            owner("spoil", "SPOIL", r#"%s"spoil" [ "/" *VCHAR ]"#),
        ];
        let partition = PartitionPlan::compile(&rows, &corpus);
        let topology = TopologyPlan { corpus, partition };
        let chosen = topology.select(
            "QUARRY",
            &[AbnfPattern::parse(r#"%s"quarry" [ "/" *VCHAR ]"#).expect("inclusion")],
            &[AbnfPattern::parse(r#"%s"quarry/docs/notes" [ "/" *VCHAR ]"#).expect("exclusion")],
        );

        assert_eq!(chosen, BTreeSet::from([path("quarry/docs/slate.md")]));
    }

    /// Prefix domains overlap only where both their recognizers and resolved
    /// source memberships intersect.
    ///
    /// ´claim:plan:prefix-overlap-requires-domain-and-membership-intersection´
    /// ´test:unit:detects-prefix-overlap-only-over-shared-membership´
    #[test]
    fn detects_prefix_overlap_only_over_shared_membership() {
        let range = PrefixNumbers::new(
            "L-",
            PrefixBound::LeadingRange {
                minimum: 1,
                maximum: 30,
            },
            true,
        );
        let set = PrefixNumbers::new("L-", PrefixBound::LeadingSet(vec![4, 9]), true);
        let prose = BTreeSet::from([path("quarry/docs/slate.md")]);
        let same = BTreeSet::from([path("quarry/docs/slate.md")]);
        let code = BTreeSet::from([path("quarry/src/lode.rs")]);

        assert!(TopologyPlan::prefix_domains_overlap(
            &range, &prose, &set, &same
        ));
        assert!(!TopologyPlan::prefix_domains_overlap(
            &range, &prose, &set, &code
        ));
    }

    /// The tracked corpus contains the staged source.
    ///
    /// ´claim:plan:reads-the-tracked-corpus´
    /// ´test:unit:reads-the-tracked-corpus´
    #[test]
    fn reads_the_tracked_corpus() {
        let root = TempDir::new().expect("temporary root");
        fs::write(root.path().join("tracked.md"), "tracked").expect("write tracked source");
        crate::test_support::track_paths(root.path(), &[Path::new("tracked.md").to_path_buf()]);

        let planned = CorpusPlan::compile(root.path(), UniverseKind::GitTracked, &[]);

        assert_eq!(planned.base(), &[path("tracked.md")]);
        assert!(
            planned.findings().is_empty(),
            "the fixture repository is readable"
        );
    }

    /// Only the declared draft leaves the corpus.
    ///
    /// ´claim:plan:removes-the-declared-draft´
    /// ´test:unit:removes-the-declared-draft´
    #[test]
    fn removes_the_declared_draft() {
        let root = TempDir::new().expect("temporary root");
        fs::create_dir(root.path().join("quarry")).expect("fixture tree");
        fs::write(root.path().join("quarry/kept.md"), "kept").expect("kept source");
        fs::write(root.path().join("quarry/draft.md"), "draft").expect("ignored source");
        let ignore = [row("draft", r#"%s"quarry/draft.md""#)];
        let planned = CorpusPlan::compile(root.path(), UniverseKind::AsWritten, &ignore);
        assert_eq!(
            planned.ignored(),
            &BTreeSet::from([path("quarry/draft.md")])
        );
        assert_eq!(
            planned.participating(),
            &BTreeSet::from([path("quarry/kept.md")])
        );
    }

    /// One partition row accounts for the matching file and attributes it to its owner.
    ///
    /// ´claim:plan:attributes-the-matching-path´
    /// ´test:unit:attributes-the-matching-path´
    #[test]
    fn attributes_the_matching_path() {
        let root = TempDir::new().expect("temporary root");
        fs::create_dir(root.path().join("quarry")).expect("create fixture tree");
        fs::write(root.path().join("quarry/slate.md"), "slate").expect("write slate");

        let corpus = CorpusPlan::compile(root.path(), UniverseKind::AsWritten, &[]);
        let rows = vec![owner("quarry", "QUARRY", r#"%s"quarry" [ "/" *VCHAR ]"#)];
        let planned = PartitionPlan::compile(&rows, &corpus);
        assert_eq!(planned.counts().accounted, 1);
        assert_eq!(planned.findings(), &[]);
        assert_eq!(planned.owner(&path("quarry/slate.md")), Some("QUARRY"));
    }

    /// Workspace members sort by crate name and a missing member has a finding.
    ///
    /// ´claim:plan:orders-members-and-reports-a-missing-manifest´
    /// ´test:unit:orders-members-and-reports-a-missing-manifest´
    #[test]
    fn orders_members_and_reports_a_missing_manifest() {
        let root = TempDir::new().expect("temporary root");
        fs::create_dir_all(root.path().join("packages/alpha")).expect("create fixture package");
        fs::write(
            root.path().join("Cargo.toml"),
            "[workspace]\nmembers = [\".\", \"packages/alpha\", \"packages/absent\"]\n\n[package]\nname = \"example-root\"\n",
        )
        .expect("write root manifest");
        fs::write(
            root.path().join("packages/alpha/Cargo.toml"),
            "[package]\nname = \"example-alpha\"\n",
        )
        .expect("write member manifest");

        let planned = WorkspacePlan::compile(root.path());
        assert_eq!(
            planned
                .packages()
                .iter()
                .map(crate::workspace::Package::name)
                .collect::<Vec<_>>(),
            ["example-alpha", "example-root"]
        );
        assert_eq!(planned.findings().len(), 1);
        assert!(
            planned.findings()[0]
                .to_string()
                .contains("packages/absent")
        );
    }

    /// A literal workspace member still reads exactly the directory it names,
    /// preserving the behavior from before glob expansion.
    ///
    /// ´claim:plan:literal-workspace-members-keep-their-established-behavior´
    /// ´test:unit:keeps-literal-workspace-members-unchanged´
    #[test]
    fn keeps_literal_workspace_members_unchanged() {
        let root = TempDir::new().expect("temporary root");
        write_workspace(root.path(), "\"packages/one\"");
        write_package(root.path(), "packages/one", "example-one");

        let planned = WorkspacePlan::compile(root.path());

        assert_eq!(
            planned.packages(),
            [Package::new("example-one", "packages/one")]
        );
        assert!(
            planned.findings().is_empty(),
            "the literal member reads: {:?}",
            planned.findings()
        );
    }

    /// A member glob expands to manifest-bearing directories in deterministic
    /// lexicographic path order.
    ///
    /// ´claim:plan:workspace-member-globs-expand-in-path-order´
    /// ´test:unit:expands-workspace-member-globs-in-path-order´
    #[test]
    fn expands_workspace_member_globs_in_path_order() {
        let root = TempDir::new().expect("temporary root");
        write_workspace(root.path(), "\"packages/*\"");
        fs::create_dir(root.path().join(".git")).expect("metadata");
        let mut errors = Vec::new();
        let _children = WorkspacePlan::expand_member_glob(root.path(), "*", &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        write_package(root.path(), "packages/zeta", "same-name");
        write_package(root.path(), "packages/alpha", "same-name");

        assert_eq!(
            WorkspacePlan::expand_member_glob(root.path(), "packages/*", &mut Vec::new()),
            vec![
                PathBuf::from("packages/alpha"),
                PathBuf::from("packages/zeta")
            ]
        );

        #[cfg(unix)]
        {
            fs::rename(root.path().join("packages"), root.path().join("members")).expect("move");
            fs::create_dir(root.path().join("members/notes")).expect("ordinary directory");
            std::os::unix::fs::symlink("members", root.path().join("packages"))
                .expect("local alias with a non-package directory");
        }
        let planned = WorkspacePlan::compile(root.path());
        assert!(WorkspacePlan::normalize(Path::new("../sibling")).is_none());
        assert_eq!(
            WorkspacePlan::normalize(Path::new("./packages/alpha")).expect("local member"),
            PathBuf::from("packages/alpha")
        );
        assert_eq!(
            planned.packages(),
            [
                Package::new("same-name", "packages/alpha"),
                Package::new("same-name", "packages/zeta")
            ]
        );
        assert!(
            planned.findings().is_empty(),
            "both globbed members read: {:?}",
            planned.findings()
        );
    }

    /// The `?` member glob matches exactly one character within one component,
    /// never an empty string or multiple characters.
    ///
    /// ´claim:plan:a-question-mark-member-glob-matches-one-character´
    /// ´test:unit:matches-one-character-in-workspace-member-globs´
    #[test]
    fn matches_one_character_in_workspace_member_globs() {
        let root = TempDir::new().expect("temporary root");
        write_workspace(root.path(), "\"packages/tw?\"");
        write_package(root.path(), "packages/two", "example-two");
        write_package(root.path(), "packages/twelve", "example-twelve");

        let planned = WorkspacePlan::compile(root.path());

        assert_eq!(
            planned.packages(),
            [Package::new("example-two", "packages/two")]
        );
        assert!(
            planned.findings().is_empty(),
            "the one-character match reads: {:?}",
            planned.findings()
        );
    }

    /// A member glob that finds no manifest-bearing directory reports the
    /// pattern at the workspace manifest instead of silently shrinking owners.
    ///
    /// ´claim:plan:an-unmatched-workspace-member-glob-is-reported´
    /// ´test:unit:reports-a-workspace-member-glob-that-matches-nothing´
    #[test]
    fn reports_a_workspace_member_glob_that_matches_nothing() {
        let root = TempDir::new().expect("temporary root");
        write_workspace(root.path(), "\"packages/*\"");
        fs::create_dir_all(root.path().join("packages/empty")).expect("create empty directory");

        let planned = WorkspacePlan::compile(root.path());

        assert_eq!(planned.packages(), []);
        assert_eq!(
            planned.findings(),
            [Finding::TraversalFailure {
                path: "Cargo.toml".to_owned(),
                message: "the workspace member pattern `packages/*` matches no directories containing Cargo.toml"
                    .to_owned(),
            }]
        );
    }

    /// A member selected by both a literal and a glob joins the owner partition
    /// once, without reading or reporting its manifest twice.
    ///
    /// ´claim:plan:workspace-member-expansion-deduplicates-directories´
    /// ´test:unit:deduplicates-literal-and-glob-workspace-members´
    #[test]
    fn deduplicates_literal_and_glob_workspace_members() {
        let root = TempDir::new().expect("temporary root");
        write_workspace(root.path(), "\"packages/one\", \"packages/*\"");
        write_package(root.path(), "packages/one", "example-one");

        let planned = WorkspacePlan::compile(root.path());

        assert_eq!(
            planned.packages(),
            [Package::new("example-one", "packages/one")]
        );
        assert!(
            planned.findings().is_empty(),
            "the deduplicated member reads: {:?}",
            planned.findings()
        );
    }

    /// A directory whose name matches a glob but which carries no `Cargo.toml`
    /// is skipped while manifest-bearing matches still join the workspace.
    ///
    /// ´claim:plan:workspace-member-globs-select-only-manifest-bearing-directories´
    /// ´test:unit:skips-globbed-directories-without-manifests´
    #[test]
    fn skips_globbed_directories_without_manifests() {
        let root = TempDir::new().expect("temporary root");
        write_workspace(root.path(), "\"packages/*\"");
        write_package(root.path(), "packages/real", "example-real");
        fs::create_dir_all(root.path().join("packages/empty")).expect("create empty directory");

        let planned = WorkspacePlan::compile(root.path());

        assert_eq!(
            planned.packages(),
            [Package::new("example-real", "packages/real")]
        );
        assert!(
            planned.findings().is_empty(),
            "the directory without a manifest is skipped: {:?}",
            planned.findings()
        );
    }

    /// Bracket and brace forms keep literal treatment even when their entries
    /// also contain supported metacharacters.
    ///
    /// ´claim:plan:unsupported-workspace-member-glob-syntax-remains-literal´
    /// ´test:unit:keeps-unsupported-member-glob-syntax-literal´
    #[test]
    fn keeps_unsupported_member_glob_syntax_literal() {
        let root = TempDir::new().expect("temporary root");
        write_workspace(root.path(), "\"packages/[ab]*\", \"crates/{one,two}?\"");
        write_package(root.path(), "packages/[ab]*", "literal-bracket-pattern");
        write_package(root.path(), "packages/[ab]extra", "would-be-bracket-match");
        write_package(root.path(), "crates/{one,two}?", "literal-brace-pattern");
        write_package(root.path(), "crates/{one,two}x", "would-be-brace-match");

        let planned = WorkspacePlan::compile(root.path());

        assert_eq!(
            planned.packages(),
            [
                Package::new("literal-brace-pattern", "crates/{one,two}?"),
                Package::new("literal-bracket-pattern", "packages/[ab]*")
            ]
        );
        assert!(
            planned.findings().is_empty(),
            "the literal metacharacters name real directories: {:?}",
            planned.findings()
        );
    }

    /// A publication keeps the manifest directory, owner and emitted target together.
    ///
    /// # Panics
    /// Panics if the fixture fails to declare one publication.
    ///
    /// ´claim:plan:projects-the-declared-publication´
    /// ´test:unit:projects-the-declared-publication´
    #[test]
    fn projects_the_declared_publication() {
        let fixture = execution_fixture();
        let root = fixture.path();
        let configured = crate::snapshot::configuration(root);
        let crate::snapshot::Configuration::Present(snapshot) = configured else {
            panic!("the fictional declaration loads")
        };
        let planned = PublicationPlan::compile(&snapshot);
        let target = Path::new("packages/demo/docs/spec.md");
        let [run] = planned.runs() else {
            panic!("one declared publication")
        };
        assert_eq!(run.owner(), "DEMO");
        assert_eq!(run.assembly().parts(), Path::new("packages/demo/docs/spec"));
        assert_eq!(run.assembly().target(), target);
        assert_eq!(planned.assemblies(), std::slice::from_ref(run.assembly()));
        assert_eq!(planned.generated_targets(), &[target.to_path_buf()]);
        assert_eq!(planned.defects(), &[]);
    }

    /// A citation requires the target policy and prerequisites run before their dependants.
    ///
    /// ´claim:plan:orders-prerequisites-before-dependants´
    /// ´test:unit:orders-prerequisites-before-dependants´
    #[test]
    fn orders_prerequisites_before_dependants() {
        let pairs = vec![
            Pair::singleton("PROJECTB", "labels.citations-imported-resolve"),
            Pair::singleton("PROJECTB", "labels.citations-import-form"),
            Pair::singleton("PROJECTB", "labels.mints-well-formed"),
        ];
        let citations = vec![CitedEdge {
            owner: "PROJECTB".to_owned(),
            target: "PROJECTD".to_owned(),
            location: Location::new("packages/project-b/a.md", "line one\nline two\n", 9),
        }];
        let planned = DependencyPlan::from_parts(&pairs, Some("PROJECTA"));

        let findings = planned.verify(&citations);
        assert!(
            findings
                .iter()
                .any(|finding| finding.to_string().contains("PROJECTD"))
        );

        let closed = vec![
            Pair::singleton("PROJECTA", "labels.citations-local-resolve"),
            Pair::singleton("PROJECTA", "labels.mints-unique"),
            Pair::singleton("PROJECTA", "labels.mints-well-formed"),
        ];
        let scheduled = DependencyPlan::from_parts(&closed, Some("PROJECTA"));
        let position = |policy: &str| {
            scheduled
                .schedule()
                .iter()
                .position(|pair| pair.policy == policy)
                .expect("scheduled policy")
        };

        assert!(position("labels.mints-well-formed") < position("labels.mints-unique"));
        assert!(position("labels.mints-unique") < position("labels.citations-local-resolve"));
    }

    /// DEMO owns the ordered prose sources and the citation in its guide resolves.
    ///
    /// # Panics
    /// Panics if the fixture or its reference graph cannot be read.
    ///
    /// ´claim:plan:reads-activated-prose-in-path-order´
    /// ´test:unit:reads-activated-prose-in-path-order´
    #[test]
    fn reads_activated_prose_in_path_order() {
        let fixture = execution_fixture();
        let root = fixture.path();
        write_fixture(root, "docs/inactive.md", "Unowned prose.");
        write_fixture(root, "packages/demo/src/deep/README.md", "A nested readme.");
        write_fixture(
            root,
            "packages/demo/src/deep/detail.MD",
            "A nested document.",
        );
        write_fixture(root, "packages/demo/docs/draft.md", "Ignored draft.");
        write_fixture(root, "packages/demo/docs/guide.txt", "Plain text.");
        write_fixture(
            root,
            ".linter/shape.toml",
            &FIXTURE_SHAPE.replace(
                "ignore = []",
                r#"ignore = [{ name = "draft", pattern = '%s"packages/demo/docs/draft.md"' }]"#,
            ),
        );
        crate::test_support::track_all(root);
        let configured = crate::snapshot::configuration(root);
        assert!(
            configured.refusals().is_empty(),
            "the fictional declaration loads"
        );
        let plan = ExecutionPlan::compile(root, configured)
            .expect("the fictional execution plan compiles");
        assert_eq!(plan.topology().corpus().ignored_by().get("draft"), Some(&1));
        assert_eq!(
            plan.topology().partition().owner(&path("docs/inactive.md")),
            None
        );
        let (sources, findings) = plan.labels().read(root);
        assert!(findings.is_empty(), "{findings:?}");
        let paths = sources
            .iter()
            .map(crate::carrier::Source::path)
            .collect::<Vec<_>>();
        assert_eq!(
            paths,
            [
                Path::new("packages/demo/docs/guide.md"),
                Path::new("packages/demo/docs/spec.md"),
                Path::new("packages/demo/docs/spec/010-guide.md"),
                Path::new("packages/demo/docs/spec/assembly.md"),
                Path::new("packages/demo/src/deep/README.md"),
                Path::new("packages/demo/src/deep/detail.MD"),
            ]
        );
        assert_eq!(plan.labels().adoption().owner_of(paths[0]).as_str(), "DEMO");
        assert!(sources[0].text().contains("The quarry guide stands alone"));
        let analysis =
            crate::engine::analyze(plan.labels().adoption(), &sources, &CodeSurface::default());
        assert_eq!(analysis.findings(), &[]);
        assert_eq!(analysis.sources_scanned(), 5);
        assert_eq!(analysis.mints(), 1);
        assert_eq!(analysis.citations_resolved(), 1);
        assert_eq!(analysis.derived_mints(), 0);
        assert_eq!(analysis.code_mints(), 0);
        assert_eq!(analysis.heads_validated(), 1);
        assert_eq!(analysis.graph().node_count(), 1);
        assert_eq!(analysis.graph().edge_count(), 1);
        let edge = analysis
            .graph()
            .edge_indices()
            .next()
            .expect("guide citation");
        let (head, target) = analysis
            .graph()
            .edge_endpoints(edge)
            .expect("two endpoints");
        assert_eq!(head, target);
        assert_eq!(analysis.imports(), []);

        let empty = TempDir::new().expect("absent corpus root");
        let missing = empty.path().join("gone");
        let corpus = CorpusPlan::compile(&missing, UniverseKind::AsWritten, &[]);
        assert!(matches!(
            corpus.findings(),
            [Finding::TraversalFailure { .. }]
        ));
        let (sources, failures) = plan.labels().read(&missing);
        assert!(sources.is_empty(), "absent inputs: {sources:?}");
        assert_eq!(failures.len(), paths.len());
    }

    /// A literal member can have an unstaged manifest while its sources
    /// are tracked. Dropping it would cast its correct labels into doubt.
    /// ´test:unit:literal-members-can-have-untracked-manifests´
    #[test]
    fn literal_members_can_have_untracked_manifests() {
        let root = TempDir::new().expect("root");
        let root = root.path();
        write_package(root, "demo", "demo");
        let mut selected = CorpusPlan::compile(root, UniverseKind::AsWritten, &[]);
        selected.participating.clear();
        for (member, expected) in [("demo", 1), ("demo*", 0)] {
            write_workspace(root, &format!("\"{member}\""));
            let plan = WorkspacePlan::discover(root, &[], Some(&selected));
            assert_eq!(plan.packages().len(), expected, "{member}");
        }
    }

    /// Recursive patterns need a remedy before a partial match hides tests.
    /// ´test:unit:recursive-members-name-the-unsupported-pattern´
    #[test]
    fn recursive_members_name_the_unsupported_pattern() {
        let root = TempDir::new().expect("root");
        write_workspace(root.path(), "\"crates/**/core\"");
        let plan = WorkspacePlan::compile(root.path());
        let [failure] = plan.findings() else {
            panic!("expected one recursive pattern failure")
        };
        assert!(failure.to_string().contains("crates/**/core"));
        assert!(failure.to_string().contains("per level"));
    }

    /// A standalone path dependency supplies no workspace test tree.
    /// ´test:unit:standalone-dependencies-stay-outside-the-package-list´
    #[test]
    fn standalone_dependencies_stay_outside_the_package_list() {
        let root = TempDir::new().expect("root");
        write_package(root.path(), "other", "other");
        write_fixture(
            root.path(),
            "Cargo.toml",
            "[package]\nname='demo'\n[dependencies]\nother={path='other'}",
        );
        let plan = WorkspacePlan::compile(root.path());
        assert_eq!(plan.packages().len(), 1);
        assert!(
            plan.source_package(Path::new("other/src/lib.rs"))
                .is_some_and(|package| package.name() == "demo")
        );
    }

    /// A glob alone cannot protect an excluded path dependency.
    /// A literal member protects its descendants even when reached indirectly.
    /// ´test:unit:literal-members-protect-path-dependencies´
    #[test]
    fn literal_members_protect_path_dependencies() {
        let root = TempDir::new().expect("root");
        let root = root.path();
        write_package(root, "a", "a");
        write_package(root, "a/b", "b");
        write_fixture(
            root,
            "a/Cargo.toml",
            "[package]\nname='a'\n[dependencies]\nb={path='b'}",
        );
        for (member, count) in [("a*", 1), ("a", 2), ("./a", 2)] {
            write_fixture(
                root,
                "Cargo.toml",
                &format!("[workspace]\nmembers=['{member}']\nexclude=['a/b']"),
            );
            assert_eq!(WorkspacePlan::compile(root).packages().len(), count);
        }
    }

    /// Inherited paths start at the root and a cycle must close without
    /// inventing a direct edge from the first package to the last.
    /// ´test:unit:implicit-members-keep-their-own-direct-edges´
    #[test]
    fn implicit_members_keep_their_own_direct_edges() {
        let root = TempDir::new().expect("root");
        let root = root.path();
        write_fixture(
            root,
            "Cargo.toml",
            "[workspace]\nmembers=['a']\n[workspace.dependencies]\nb={path='b'}",
        );
        write_fixture(
            root,
            "a/Cargo.toml",
            "[package]\nname='a'\n[dependencies]\nb.workspace=true",
        );
        write_fixture(
            root,
            "b/Cargo.toml",
            "[package]\nname='b'\n[build-dependencies]\nc={path='../c'}",
        );
        write_fixture(
            root,
            "c/Cargo.toml",
            "[package]\nname='c'\n[dev-dependencies]\na={path='../a'}",
        );
        let plan = WorkspacePlan::compile(root);
        assert_eq!(plan.packages().len(), 3);
        assert_eq!(
            plan.dependencies(Path::new("a")).collect::<Vec<_>>(),
            [&PathBuf::from("b")]
        );
        assert_eq!(plan.dependencies(Path::new("b")).count(), 1);
    }

    fn verify_nested_test_package() {
        let fixture = execution_fixture();
        let root = fixture.path();
        write_fixture(
            root,
            "Cargo.toml",
            "[workspace]\nmembers = [\"tests/helper\", \"src/tools\"]\n[package]\nname = \"aaa\"\n",
        );
        write_package(root, "tests/helper", "zzz");
        write_package(root, "src/tools", "tools");
        write_fixture(root, "src/tools/src/lib.rs", "");
        write_fixture(root, "tests/helper/src/lib.rs", "");
        write_fixture(root, "src/tests/profile.rs", "");
        write_fixture(root, "examples/demo.rs", "");
        write_fixture(root, "build.rs", "");
        write_fixture(root, "inner/Cargo.toml", "[workspace]\n");
        write_fixture(root, "inner/src/lib.rs", "// LEGACY: old result");
        write_fixture(root, "src/ignored.rs", "");
        write_fixture(
            root,
            ".linter/shape.toml",
            &FIXTURE_SHAPE.replace(
                "ignore = []",
                r#"ignore = [{ name = "ignored", pattern = '%s"src/ignored.rs"' }]"#,
            ),
        );
        crate::test_support::track_all(root);
        let plan =
            ExecutionPlan::compile(root, crate::snapshot::configuration(root)).expect("plan");
        let paths = |sources: &[super::ProfileSource]| {
            sources
                .iter()
                .map(|row| (row.package().to_owned(), row.path().to_path_buf()))
                .collect::<Vec<_>>()
        };
        let tools = ("tools".to_owned(), PathBuf::from("src/tools/src/lib.rs"));
        let helper = ("zzz".to_owned(), PathBuf::from("tests/helper/src/lib.rs"));
        assert_eq!(
            paths(plan.profiles().sources()),
            [
                ("aaa".to_owned(), PathBuf::from("src/tests/profile.rs")),
                tools.clone(),
                helper.clone()
            ]
        );
        // A narrower comment inventory would also hide the nested debt row.
        for file in ["examples/demo.rs", "build.rs", "inner/src/lib.rs"] {
            assert!(
                plan.profiles()
                    .comments()
                    .iter()
                    .any(|source| source.path() == Path::new(file))
            );
            assert!(plan.workspace().is_code(Path::new(file)));
        }
        assert_eq!(paths(plan.profiles().constant_sources()), [tools, helper]);
        assert_eq!(
            plan.profiles().sources()[2].package_directory(),
            Path::new("tests/helper")
        );
    }

    /// One package source supplies the test, notice, constant and matrix folder.
    ///
    /// # Panics
    /// Panics if the fixture fails to supply its declared sources.
    ///
    /// ´claim:plan:projects-the-owner-and-package-of-the-rust-source´
    /// ´test:unit:projects-the-owner-and-package-of-the-rust-source´
    #[test]
    fn projects_the_owner_and_package_of_the_rust_source() {
        let fixture = execution_fixture();
        let root = fixture.path();
        verify_nested_test_package();
        let configured = crate::snapshot::configuration(root);
        assert!(
            configured.refusals().is_empty(),
            "the fictional declaration loads"
        );
        let plan = ExecutionPlan::compile(root, configured)
            .expect("the fictional execution plan compiles");
        let profiles = plan.profiles();
        let source = Path::new("packages/demo/src/lib.rs");
        for (rows, owner) in [
            (profiles.sources(), "DEMO"),
            (profiles.constant_sources(), "example-demo"),
        ] {
            let [row] = rows else {
                panic!("one Rust file: {rows:?}")
            };
            assert_eq!(row.path(), source);
            assert_eq!(row.package(), "example-demo");
            assert_eq!(row.owner(), owner);
        }
        let (tests, findings) = crate::census::take_planned_census(root, profiles.sources());
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(tests.files_scanned(), 1);
        let [test] = tests.tests() else {
            panic!("one test")
        };
        assert_eq!(test.function(), "exercises_the_fixture");
        assert_eq!(test.owner(), "DEMO");
        let (todos, findings) = crate::todo::take_planned_todo_census(root, profiles.sources());
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(todos.files_scanned(), 1);
        let [notice] = todos.notices() else {
            panic!("one notice")
        };
        assert_eq!(notice.path(), source);
        assert_eq!(notice.marker(), "TODO");
        assert_eq!(notice.package(), "example-demo");
        let (constants, findings) =
            crate::constant::take_planned_constant_census(root, profiles.constant_sources());
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(constants.files_scanned(), 1);
        let [constant] = constants.declarations() else {
            panic!("one constant")
        };
        assert_eq!(constant.path(), source);
        assert_eq!(constant.package(), "example-demo");

        let (_, assets, findings) =
            crate::profile::analyze_profile(plan.workspace().packages(), &tests);
        assert!(findings.is_empty(), "{findings:?}");
        let (citations, findings) =
            crate::code::take_planned_code_citations(root, profiles.sources(), &assets);
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(citations, Vec::new());
        let names = plan.snapshot().declared_owner_names();
        let subscription = plan
            .activations()
            .subscription(crate::subscribe::TEST_MATRICES_POLICY);
        let (folders, findings) =
            crate::matrix::planned_folders(profiles.sources(), names.as_ref(), &subscription);
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(folders.len(), 1);
        assert_eq!(
            folders[0].readme(),
            Path::new("packages/demo/src/README.md")
        );
    }

    /// The three selections retain their own governed rows, omissions and named exclusions.
    ///
    /// # Panics
    /// Panics if the fixture loads a different set of policy rows.
    ///
    /// ´claim:plan:selects-content-for-each-policy´
    /// ´test:unit:selects-content-for-each-policy´
    #[test]
    fn selects_content_for_each_policy() {
        let fixture = execution_fixture();
        let root = fixture.path();
        let configured = crate::snapshot::configuration(root);
        assert!(
            configured.refusals().is_empty(),
            "the fictional declaration loads"
        );
        let plan = ExecutionPlan::compile(root, configured)
            .expect("the fictional execution plan compiles");
        let content = plan.content();
        let rust = "packages/demo/src/lib.rs";
        let guide = "packages/demo/docs/guide.md";
        let publication = "packages/demo/docs/spec.md";
        let headers = content.spdx();
        assert_eq!(headers.governed().len(), 2);
        for row in headers.governed() {
            assert_eq!(row.path.display(), rust);
            assert_eq!(row.owner, "DEMO");
        }
        assert_eq!(headers.exclusions(), []);
        let mut missing = headers
            .findings()
            .iter()
            .map(|finding| {
                let Finding::SpdxUngovernedPath { path, owner, half } = finding else {
                    panic!("unexpected header finding {finding:?}")
                };
                assert_eq!(owner, "DEMO");
                (path.as_str(), *half)
            })
            .collect::<Vec<_>>();
        missing.sort_unstable();
        let unselected = [
            "packages/demo/Cargo.toml",
            guide,
            publication,
            "packages/demo/docs/spec/010-guide.md",
            "packages/demo/docs/spec/assembly.md",
        ];
        assert_eq!(
            missing,
            unselected
                .into_iter()
                .flat_map(|path| [(path, "copyright"), (path, "identifier")])
                .collect::<Vec<_>>()
        );

        let envelopes = content.interchange();
        let [manifest] = envelopes.governed() else {
            panic!("one TOML document")
        };
        assert_eq!(manifest.path.display(), "packages/demo/Cargo.toml");
        assert_eq!(manifest.owner, "DEMO");
        assert_eq!(manifest.row, None);
        assert_eq!(envelopes.exclusions(), []);
        assert_eq!(
            envelopes.findings(),
            [
                Finding::InterchangeGlossUncovered {
                    path: "packages/demo/Cargo.toml".into(),
                    owner: "DEMO".into()
                },
                Finding::InterchangeIdleRow {
                    owner: "DEMO".into(),
                    list: "exclude",
                    name: "guide".into()
                },
                Finding::InterchangeIdleRow {
                    owner: "DEMO".into(),
                    list: "include",
                    name: "rust".into()
                },
            ]
        );
        let paths = content.references();
        assert_eq!(
            paths
                .governed()
                .iter()
                .map(|row| (row.path.display(), row.owner.as_str()))
                .collect::<Vec<_>>(),
            unselected
                .into_iter()
                .filter(|path| *path != publication)
                .chain([rust])
                .map(|path| (path.to_owned(), "DEMO"))
                .collect::<Vec<_>>()
        );
        assert_eq!(paths.exclusions().len(), 1);
        assert_eq!(paths.exclusions()[0].path, publication);
        assert_eq!(paths.exclusions()[0].name, "publication");
        assert!(
            !paths
                .governed()
                .iter()
                .any(|row| row.path.display() == publication)
        );
        assert!(paths.findings().is_empty(), "{:?}", paths.findings());
    }

    /// The declared ceiling covers one occurrence and the manifest determines the published bytes.
    ///
    /// # Panics
    /// Panics if a fixture surface or register row is missing.
    ///
    /// ´claim:plan:counts-the-declared-family-and-assembles-the-parts´
    /// ´test:unit:counts-the-declared-family-and-assembles-the-parts´
    #[test]
    fn counts_the_declared_family_and_assembles_the_parts() {
        let fixture = execution_fixture();
        let root = fixture.path();
        let configured = crate::snapshot::configuration(root);
        assert!(
            configured.refusals().is_empty(),
            "the fictional declaration loads"
        );
        let plan = ExecutionPlan::compile(root, configured)
            .expect("the fictional execution plan compiles");
        assert_eq!(plan.migrations().findings(), []);
        let (run, rest) = plan
            .migrations()
            .runs()
            .split_first()
            .expect("burn surfaces");
        assert!(rest.iter().all(|other| other.declared().is_empty()));
        assert_eq!(run.list().prose().len(), 1);
        assert_eq!(run.list().code().len(), 1);
        assert_eq!(run.list().family(), "section-sign references");
        let [row] = run.declared() else {
            panic!("one ratchet")
        };
        assert_eq!(row.path(), "packages/demo/docs/guide.md");
        assert_eq!(row.count(), 1);
        let (census, findings) = crate::burn::census_in(
            root,
            plan.workspace(),
            run.list(),
            plan.topology().corpus(),
            plan.topology().partition().attribution(),
        );
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(census.files_scanned(), 5);
        assert_eq!(census.occurrences().len(), 1);
        assert_eq!(census.occurrences()[0].text(), "§4.2");
        assert_eq!(
            census.occurrences()[0].location().path(),
            Path::new(row.path())
        );
        assert_eq!(
            census.rows(),
            &[crate::burn::BurnRow {
                path: row.path().to_owned(),
                count: 1
            }]
        );
        assert_eq!(
            crate::burn::verify(run.list(), &census, run.declared()),
            Vec::new()
        );

        let [publication] = plan.publications().runs() else {
            panic!("one assembly")
        };
        let assembly = publication.assembly();
        let (result, findings) = crate::assembly::verify_assembly(root, assembly);
        assert!(!result.dormant && !result.draft);
        assert_eq!(result.parts, 1);
        assert_eq!(
            result.text.as_deref(),
            Some(
                "<!-- Assembled from packages/demo/docs/spec/ under packages/demo/docs/spec/assembly.md. Edit the parts, not this file. -->\n\nFixture publication.\n"
            )
        );
        assert!(findings.is_empty(), "{findings:?}");
        assert_eq!(
            crate::assembly::part_duplicate_mints(root, assembly, publication.owner()),
            Vec::new()
        );
    }
}
