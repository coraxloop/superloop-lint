// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Portable, deterministic registries of local owners' labels.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`registry_versions_refuse_incompatible_shapes_and_unknown_major`] | export | The envelope selects the wire shape before its payload is decoded; incompatible shapes and major three refuse. |
//! | [`registry_v2_validates_roster_and_rows`] | export | Version two requires a nonempty sorted unique local-owner roster and well-formed rows assigned to that roster. |
//! | [`registry_v2_uniqueness_is_scoped_to_owner`] | export | Duplicate owner-label pairs refuse while two owners may publish the same label. |
//! | [`registry_v2_render_is_deterministic_by_owner_then_label`] | export | Rendering orders rows by local owner and round-trips stably. |
//! | [`registry_v1_render_bytes_stay_stable`] | export | The version-one API and the version-aware API render the original bytes identically. |
//! | [`export_reports_keep_their_versioned_fields`] | export | Legacy reports retain singular owner while version-two reports carry the published roster and export prefix. |

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::{Component, Path, PathBuf};
use std::process::Command;

use serde::{Deserialize, Serialize};

use crate::application::analyze_selected;
use crate::engine::Surface;
use crate::head::read_heads;
use crate::label::Label;
use crate::plan::ExecutionPlan;
use crate::profile::cover;
use crate::prose::scan_markdown;
use crate::snapshot::EnvironmentRow;

/// The schema identifier used by a published label registry.
pub const NAMESPACE: &str = "class.linter.labels";

/// Publication metadata holds addresses, ownership and path classes, never prose.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnpublishedLabel {
    /// The exact unpublished address.
    pub label: String,
    /// The owner assigned to the excluded definition by the source partition.
    pub owner: String,
    /// The manifest selector excluding the definition, not its text or heading.
    pub path_class: String,
}

/// Generated resolution source for public citations of excluded definitions.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UnpublishedLabels {
    /// Versioned schema identity.
    pub namespace: String,
    /// Schema version.
    pub version: [u64; 3],
    /// Sorted, unique owner-and-label entries.
    pub labels: Vec<UnpublishedLabel>,
}

/// The public register's stable destination; source trees declare it and cuts project it.
pub const UNPUBLISHED_PATH: &str = "docs/public/unpublished-labels.toml";

impl UnpublishedLabels {
    /// Decode addresses without accepting prose, duplicate entries or unsafe classes.
    ///
    /// # Errors
    /// Refuses an unknown schema, invalid address, owner, class or duplicate row.
    pub fn parse(text: &str) -> Result<Self, String> {
        let document: Self = toml::from_str(text).map_err(|error| error.to_string())?;
        if document.namespace != "class.linter.unpublished-labels" || document.version != [1, 0, 0]
        {
            return Err("unknown unpublished-label register schema".to_owned());
        }
        let mut seen = BTreeSet::new();
        for row in &document.labels {
            if Label::parse(&row.label).is_none()
                || crate::label::Prefix::parse(&row.owner).is_none()
                || !superloop_publication_profile::safe_path(row.path_class.trim_end_matches('/'))
                || !seen.insert((&row.owner, &row.label))
            {
                return Err(format!(
                    "invalid or duplicate unpublished-label entry for owner {:?}, label {:?}",
                    row.owner, row.label
                ));
            }
        }
        Ok(document)
    }
}

/// Resolve the repository with the same carriers and owner rules as a check.
/// Publication uses these sites rather than a second label recognizer.
#[must_use]
pub fn citation_targets(plan: &ExecutionPlan) -> Vec<crate::engine::ResolvedCitation> {
    let mut facts = crate::source_facts::SourceFacts::new(
        plan.profiles().sources(),
        plan.profiles().constant_sources(),
    );
    let (census, _) = crate::census::take_planned_census_prepared(
        plan.root(),
        plan.profiles().sources(),
        &mut facts,
    );
    let (assets, _) = cover(plan.workspace().packages(), &census);
    let (sources, _) = plan.labels().read(plan.root());
    analyze_selected(
        plan,
        &sources,
        &crate::application::code_surface_prepared(plan, &assets, &mut facts),
    )
    .0
    .resolutions()
    .to_vec()
}

/// Versioned executable protocol for resolved citation sites; it carries no heads or prose.
#[derive(Serialize)]
pub struct CitationSites {
    /// Protocol identity.
    pub namespace: &'static str,
    /// Protocol version.
    pub version: [u64; 3],
    /// Resolved occurrences, including occurrences before a document's first mint.
    pub sites: Vec<ResolvedCitationSite>,
}

/// One occurrence and the address to which the check's recognizer resolves it.
#[derive(Serialize)]
pub struct ResolvedCitationSite {
    /// Repository-relative citing file.
    pub citing_path: PathBuf,
    /// Repository-relative definition file or imported registry.
    pub target_path: PathBuf,
    /// Kind of definition.
    pub surface: Surface,
    /// Exact resolved address.
    pub label: String,
    /// Resolved owner partition.
    pub owner: String,
    /// Original exclusion class when the address is already unpublished.
    pub path_class: Option<String>,
}

/// Export the check's resolved sites across an executable boundary.
#[must_use]
pub fn citation_sites_with_plan(plan: &ExecutionPlan) -> CitationSites {
    let _stage = crate::observation_span!("citation-sites.collect").entered();
    let sites = citation_targets(plan)
        .into_iter()
        .map(|site| {
            let label = site.target.label.to_string();
            let owner = site.target.owner.as_str().to_owned();
            let path_class = if site.target.surface == Surface::Unpublished {
                plan.snapshot().unpublished().and_then(|(_, document)| {
                    document
                        .labels
                        .iter()
                        .find(|row| row.label == label && row.owner == owner)
                        .map(|row| row.path_class.clone())
                })
            } else {
                None
            };
            ResolvedCitationSite {
                citing_path: site.location.path().to_owned(),
                target_path: site.target.location.path().to_owned(),
                surface: site.target.surface,
                label,
                owner,
                path_class,
            }
        })
        .collect();
    CitationSites {
        namespace: "class.linter.citation-sites",
        version: [1, 0, 0],
        sites,
    }
}

/// One declared environment-to-kind pair.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindRow {
    /// The environment name.
    pub environment: String,
    /// Its kind token.
    pub kind: String,
}

/// The whole kind relation, including local extensions and reservations.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KindRelation {
    /// The adopted environment relation.
    pub environments: Vec<KindRow>,
    /// The importing corpus's extension rows.
    pub extensions: Vec<KindRow>,
    /// Kinds reserved by the adopted registry.
    pub reserved: Vec<String>,
    /// Kinds reserved by local extensions.
    pub reserved_extensions: Vec<String>,
}

impl KindRelation {
    /// Project the declarations into a stable relation for export or comparison.
    #[must_use]
    pub fn from_rows(
        environments: &[EnvironmentRow],
        extensions: &[EnvironmentRow],
        reserved: &BTreeSet<String>,
        reserved_extensions: &BTreeSet<String>,
    ) -> Self {
        let mut environments: Vec<_> = environments
            .iter()
            .map(|row| KindRow {
                environment: row.environment.clone(),
                kind: row.kind.clone(),
            })
            .collect();
        let mut extensions: Vec<_> = extensions
            .iter()
            .map(|row| KindRow {
                environment: row.environment.clone(),
                kind: row.kind.clone(),
            })
            .collect();
        environments.sort();
        extensions.sort();
        Self {
            environments,
            extensions,
            reserved: reserved.iter().cloned().collect(),
            reserved_extensions: reserved_extensions.iter().cloned().collect(),
        }
    }

    fn normalize(&mut self) {
        self.environments.sort();
        self.extensions.sort();
        self.reserved.sort();
        self.reserved_extensions.sort();
    }
}

/// Provenance of the registry's labels, independent of the export host.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistrySource {
    /// The published owner prefix.
    pub owner: String,
    /// Full Git commit, or `unknown` outside a checkout.
    pub commit: String,
}

/// One exported mint.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelRow {
    /// The exact label.
    pub label: String,
    /// Text of the head under which the label stands.
    pub head: String,
    /// The label's kind token.
    pub kind: String,
    /// Path relative to the exporting repository.
    pub file: String,
}

#[derive(Clone, Copy)]
enum LabelRowProblem {
    Label,
    Duplicate,
    Kind,
    Head,
    File,
}

impl LabelRowProblem {
    const fn description(self) -> &'static str {
        match self {
            Self::Label => "invalid label",
            Self::Duplicate => "duplicate label",
            Self::Kind => "kind does not match label",
            Self::Head => "empty head",
            Self::File => "invalid relative file path",
        }
    }
}

/// One row judgement shared by the registry reader and export writer.
fn label_row_problem<'a>(
    row: &'a LabelRow,
    seen: &mut BTreeSet<&'a str>,
) -> Option<LabelRowProblem> {
    let Some(label) = Label::parse(&row.label) else {
        return Some(LabelRowProblem::Label);
    };
    if !seen.insert(&row.label) {
        return Some(LabelRowProblem::Duplicate);
    }
    if row.kind != label.kind() {
        return Some(LabelRowProblem::Kind);
    }
    if row.head.trim().is_empty() {
        return Some(LabelRowProblem::Head);
    }
    if !relative_file(&row.file) {
        return Some(LabelRowProblem::File);
    }
    None
}

/// One owner's portable registry document.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryDocument {
    /// The schema namespace.
    pub namespace: String,
    /// The schema version.
    pub version: [u64; 3],
    /// Every mint in label order.
    pub labels: Vec<LabelRow>,
    /// The owner and exporting commit.
    pub source: RegistrySource,
    /// The declared kind relation.
    pub kinds: KindRelation,
}

impl RegistryDocument {
    /// Decode and validate a published registry.
    ///
    /// # Errors
    ///
    /// Refuses malformed TOML, an unknown namespace or major version, and
    /// invalid or repeated label rows.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut document: Self =
            toml::from_str(text).map_err(|error| format!("malformed registry: {error}"))?;
        if document.namespace != NAMESPACE {
            return Err(format!(
                "unknown registry namespace: {}; expected {NAMESPACE}",
                document.namespace
            ));
        }
        if document.version[0] != 1 {
            return Err(format!(
                "unknown registry major version: {}",
                document.version[0]
            ));
        }
        if crate::label::Prefix::parse(&document.source.owner).is_none() {
            return Err(format!(
                "malformed registry owner: {}",
                document.source.owner
            ));
        }
        let mut seen = BTreeSet::new();
        for row in &document.labels {
            match label_row_problem(row, &mut seen) {
                Some(LabelRowProblem::Label) => {
                    return Err(format!("malformed registry label: {}", row.label));
                }
                Some(LabelRowProblem::Duplicate) => {
                    return Err(format!("duplicate registry label: {}", row.label));
                }
                Some(_) => {
                    return Err(format!("malformed registry label row: {}", row.label));
                }
                None => {}
            }
        }
        document.kinds.normalize();
        Ok(document)
    }

    /// Render stable TOML with one inline table per label and kind row.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "namespace = {}", quoted(&self.namespace));
        let _ = writeln!(
            out,
            "version = [{}, {}, {}]",
            self.version[0], self.version[1], self.version[2]
        );
        let _ = writeln!(out, "labels = [");
        for row in &self.labels {
            let _ = writeln!(
                out,
                "  {{ label = {}, head = {}, kind = {}, file = {} }},",
                quoted(&row.label),
                quoted(&row.head),
                quoted(&row.kind),
                quoted(&row.file)
            );
        }
        let _ = writeln!(out, "]\n\n[source]");
        let _ = writeln!(out, "owner = {}", quoted(&self.source.owner));
        let _ = writeln!(out, "commit = {}\n", quoted(&self.source.commit));
        let _ = writeln!(out, "[kinds]");
        write_kind_rows(&mut out, "environments", &self.kinds.environments);
        write_kind_rows(&mut out, "extensions", &self.kinds.extensions);
        write_words(&mut out, "reserved", &self.kinds.reserved);
        write_words(
            &mut out,
            "reserved_extensions",
            &self.kinds.reserved_extensions,
        );
        out
    }
}

/// A registry envelope decoded before choosing its version-specific payload.
#[derive(Deserialize)]
struct RegistryEnvelope {
    namespace: String,
    version: [u64; 3],
}

/// A validated registry in either supported wire format.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VersionedRegistryDocument {
    /// The original single-owner format.
    V1(RegistryDocument),
    /// The multi-owner format.
    V2(RegistryDocumentV2),
}

impl VersionedRegistryDocument {
    /// Decode the envelope, then validate the selected payload.
    ///
    /// # Errors
    /// Refuses malformed input, unknown schema versions and invalid registry data.
    pub fn parse(text: &str) -> Result<Self, String> {
        let envelope: RegistryEnvelope =
            toml::from_str(text).map_err(|error| format!("malformed registry: {error}"))?;
        if envelope.namespace != NAMESPACE {
            return Err(format!(
                "unknown registry namespace: {}; expected {NAMESPACE}",
                envelope.namespace
            ));
        }
        match envelope.version[0] {
            1 => RegistryDocument::parse(text).map(Self::V1),
            2 => RegistryDocumentV2::parse(text).map(Self::V2),
            major => Err(format!("unknown registry major version: {major}")),
        }
    }

    /// Render the selected format.
    #[must_use]
    pub fn render(&self) -> String {
        match self {
            Self::V1(document) => document.render(),
            Self::V2(document) => document.render(),
        }
    }
}

/// Provenance and the complete local-owner roster of a version-two registry.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistrySourceV2 {
    /// Leading component used to publish each local owner.
    pub export_prefix: String,
    /// Full Git commit, or `unknown` outside a checkout.
    pub commit: String,
    /// Sorted, unique and nonempty local-owner roster.
    pub owners: Vec<String>,
}

/// One version-two mint, attributed to a local owner in the source roster.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LabelRowV2 {
    /// Local owner of this mint.
    pub owner: String,
    /// The exact label.
    pub label: String,
    /// Text of the head under which the label stands.
    pub head: String,
    /// The label's kind token.
    pub kind: String,
    /// Path relative to the exporting repository.
    pub file: String,
}

/// A portable registry containing all local owners of one repository.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegistryDocumentV2 {
    /// The schema namespace.
    pub namespace: String,
    /// The schema version.
    pub version: [u64; 3],
    /// Mints, ordered by local owner then label when rendered.
    pub labels: Vec<LabelRowV2>,
    /// Prefix, commit and complete local-owner roster.
    pub source: RegistrySourceV2,
    /// The declared kind relation.
    pub kinds: KindRelation,
}

impl RegistryDocumentV2 {
    /// Decode and validate a version-two registry.
    ///
    /// # Errors
    /// Refuses an incompatible shape, malformed owner or row, or duplicate owner-label pair.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut document: Self =
            toml::from_str(text).map_err(|error| format!("malformed registry: {error}"))?;
        if document.namespace != NAMESPACE || document.version[0] != 2 {
            return Err("unknown version-two registry schema".to_owned());
        }
        if !owner_token(&document.source.export_prefix) {
            return Err(format!(
                "malformed registry export prefix: {}",
                document.source.export_prefix
            ));
        }
        if document.source.owners.is_empty()
            || document
                .source
                .owners
                .iter()
                .any(|owner| !owner_token(owner))
            || document
                .source
                .owners
                .windows(2)
                .any(|pair| pair[0] >= pair[1])
        {
            return Err("invalid registry owner roster".to_owned());
        }
        let mut seen = BTreeSet::new();
        for row in &document.labels {
            if document.source.owners.binary_search(&row.owner).is_err() {
                return Err(format!("unknown registry row owner: {}", row.owner));
            }
            let Some(label) = Label::parse(&row.label) else {
                return Err(format!("malformed registry label: {}", row.label));
            };
            if !seen.insert((&row.owner, &row.label)) {
                return Err(format!(
                    "duplicate registry label for owner {}: {}",
                    row.owner, row.label
                ));
            }
            if row.kind != label.kind() || row.head.trim().is_empty() || !relative_file(&row.file) {
                return Err(format!("malformed registry label row: {}", row.label));
            }
        }
        document.kinds.normalize();
        Ok(document)
    }

    /// Render stable TOML, sorting rows by local owner and label.
    #[must_use]
    pub fn render(&self) -> String {
        let mut out = String::new();
        let _ = writeln!(out, "namespace = {}", quoted(&self.namespace));
        let _ = writeln!(
            out,
            "version = [{}, {}, {}]",
            self.version[0], self.version[1], self.version[2]
        );
        let _ = writeln!(out, "labels = [");
        let mut labels: Vec<_> = self.labels.iter().collect();
        labels.sort_by(|left, right| (&left.owner, &left.label).cmp(&(&right.owner, &right.label)));
        for row in labels {
            let _ = writeln!(
                out,
                "  {{ owner = {}, label = {}, head = {}, kind = {}, file = {} }},",
                quoted(&row.owner),
                quoted(&row.label),
                quoted(&row.head),
                quoted(&row.kind),
                quoted(&row.file)
            );
        }
        let _ = writeln!(out, "]\n\n[source]");
        let _ = writeln!(
            out,
            "export_prefix = {}",
            quoted(&self.source.export_prefix)
        );
        let _ = writeln!(out, "commit = {}", quoted(&self.source.commit));
        write_words(&mut out, "owners", &self.source.owners);
        let _ = writeln!(out, "\n[kinds]");
        write_kind_rows(&mut out, "environments", &self.kinds.environments);
        write_kind_rows(&mut out, "extensions", &self.kinds.extensions);
        write_words(&mut out, "reserved", &self.kinds.reserved);
        write_words(
            &mut out,
            "reserved_extensions",
            &self.kinds.reserved_extensions,
        );
        out
    }
}

fn owner_token(value: &str) -> bool {
    value.split('-').all(|segment| {
        let mut bytes = segment.bytes();
        bytes.next().is_some_and(|byte| byte.is_ascii_uppercase())
            && bytes.all(|byte| byte.is_ascii_uppercase() || byte.is_ascii_digit())
    })
}

fn relative_file(file: &str) -> bool {
    let path = Path::new(file);
    !file.is_empty()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

fn quoted(value: &str) -> String {
    toml::Value::String(value.to_owned()).to_string()
}

fn write_kind_rows(out: &mut String, name: &str, rows: &[KindRow]) {
    let _ = writeln!(out, "{name} = [");
    for row in rows {
        let _ = writeln!(
            out,
            "  {{ environment = {}, kind = {} }},",
            quoted(&row.environment),
            quoted(&row.kind)
        );
    }
    let _ = writeln!(out, "]");
}

fn write_words(out: &mut String, name: &str, words: &[String]) {
    let _ = write!(out, "{name} = [");
    for (index, word) in words.iter().enumerate() {
        if index > 0 {
            let _ = write!(out, ", ");
        }
        let _ = write!(out, "{}", quoted(word));
    }
    let _ = writeln!(out, "]");
}

/// Build the registry of one locally minted owner.
///
/// # Errors
///
/// Refuses an unknown or imported owner.
pub fn export_with_plan(plan: &ExecutionPlan, owner: &str) -> Result<RegistryDocument, String> {
    let observation_span = crate::observation_span!("export.collect");
    let _stage = observation_span.enter();
    let mut failure_class = crate::observation::FailureClass::Verification;
    let result = (|| {
        let snapshot = plan.snapshot();
        if !snapshot.owners().iter().any(|name| name == owner)
            || snapshot.normalized_imports().contains_key(owner)
        {
            failure_class = crate::observation::FailureClass::Usage;
            return Err(format!("unknown local owner: {owner}"));
        }

        let mut rows = collect_export_rows(plan, &[owner.to_owned()])?;
        let labels = rows.remove(owner).unwrap_or_default();
        let root = plan.root();
        let kinds = KindRelation::from_rows(
            snapshot.environments(),
            snapshot.environment_extensions(),
            snapshot.reserved_kinds(),
            snapshot.reserved_extensions(),
        );
        Ok(RegistryDocument {
            namespace: NAMESPACE.to_owned(),
            version: [1, 0, 0],
            labels,
            source: RegistrySource {
                owner: owner.to_owned(),
                commit: source_commit(root),
            },
            kinds,
        })
    })();
    if result.is_err() {
        crate::observation::refuse(&observation_span, failure_class);
    }
    result
}

/// Collect every selected owner's rows from one census, source read and analysis.
fn collect_export_rows(
    plan: &ExecutionPlan,
    owners: &[String],
) -> Result<BTreeMap<String, Vec<LabelRow>>, String> {
    use crate::observation::{WorkCounter as Counter, add_work};
    let root = plan.root();
    let mut facts = crate::source_facts::SourceFacts::new(
        plan.profiles().sources(),
        plan.profiles().constant_sources(),
    );
    let (census, _findings) =
        crate::census::take_planned_census_prepared(root, plan.profiles().sources(), &mut facts);
    let (assets, _findings) = cover(plan.workspace().packages(), &census);
    let (sources, _findings) = plan.labels().read(root);
    let (analysis, _) = analyze_selected(
        plan,
        &sources,
        &crate::application::code_surface_prepared(plan, &assets, &mut facts),
    );
    let mut heads = BTreeMap::new();
    for source in &sources {
        let scan = {
            let _stage = crate::observation_span!("reader.markdown").entered();
            add_work(Counter::ParseAttempts, 1);
            add_work(Counter::ParseMarkdownAttempts, 1);
            scan_markdown(source.path(), source.text())
        };
        let (found, _findings) = read_heads(
            source.path(),
            source.text(),
            scan.blocks(),
            scan.occurrences(),
        );
        for head in found {
            heads.insert(
                (source.path().to_path_buf(), head.label().to_string()),
                head.name().as_str().to_owned(),
            );
        }
    }
    let mut rows = BTreeMap::new();
    for owner in owners {
        let owner_identity = plan.labels().adoption().owner_of_prefix(
            &crate::label::Prefix::parse(owner)
                .ok_or_else(|| format!("unknown local owner: {owner}"))?,
        );
        let mut labels: Vec<LabelRow> = analysis
            .graph()
            .node_weights()
            .filter(|mint| {
                Some(&mint.owner) == owner_identity
                    && matches!(mint.surface, Surface::Document | Surface::Code)
            })
            .map(|mint| {
                let file = mint.location.path().to_string_lossy().into_owned();
                let head = heads
                    .get(&(mint.location.path().to_path_buf(), mint.label.to_string()))
                    .cloned()
                    .unwrap_or_else(|| {
                        code_head(
                            root,
                            mint.location.path(),
                            mint.location.line(),
                            mint.label.name(),
                        )
                    });
                LabelRow {
                    label: mint.label.to_string(),
                    head,
                    kind: mint.label.kind().to_owned(),
                    file,
                }
            })
            .collect();
        labels.sort_by(|left, right| left.label.cmp(&right.label));
        let mut seen = BTreeSet::new();
        let malformed: Vec<_> = labels
            .iter()
            .filter_map(|row| {
                label_row_problem(row, &mut seen).map(|problem| {
                    format!("{} in {}: {}", row.label, row.file, problem.description())
                })
            })
            .collect();
        if !malformed.is_empty() {
            return Err(format!(
                "cannot export malformed registry label rows: {}",
                malformed.join("; ")
            ));
        }
        rows.insert(owner.clone(), labels);
    }
    Ok(rows)
}

/// Export one selected owner or the complete local-owner roster.
///
/// # Errors
/// Refuses unknown or imported selections and a bare export without an export prefix.
pub fn export_versioned_with_plan(
    plan: &ExecutionPlan,
    owner: Option<&str>,
) -> Result<VersionedRegistryDocument, String> {
    let snapshot = plan.snapshot();
    let Some(export_prefix) = snapshot.export_prefix() else {
        return owner.map_or_else(
            || {
                let span = crate::observation_span!("export.collect");
                crate::observation::refuse(&span, crate::observation::FailureClass::Usage);
                Err("export prefix is required for bare export; declare export_prefix or select --owner".to_owned())
            },
            |name| export_with_plan(plan, name).map(VersionedRegistryDocument::V1),
        );
    };

    let mut owners: Vec<String> = owner.map_or_else(
        || {
            snapshot
                .owners()
                .iter()
                .filter(|name| !snapshot.normalized_imports().contains_key(*name))
                .cloned()
                .collect()
        },
        |name| vec![name.to_owned()],
    );
    owners.sort();
    owners.dedup();
    if owners.is_empty() {
        return Err("no local owners to export".to_owned());
    }
    for name in &owners {
        if !snapshot.owners().contains(name) || snapshot.normalized_imports().contains_key(name) {
            let span = crate::observation_span!("export.collect");
            crate::observation::refuse(&span, crate::observation::FailureClass::Usage);
            return Err(format!("unknown local owner: {name}"));
        }
    }
    let span = crate::observation_span!("export.collect");
    let _stage = span.enter();
    let rows = collect_export_rows(plan, &owners);
    if rows.is_err() {
        crate::observation::refuse(&span, crate::observation::FailureClass::Verification);
    }
    let mut labels: Vec<LabelRowV2> = rows?
        .into_iter()
        .flat_map(|(name, rows)| {
            rows.into_iter().map(move |row| LabelRowV2 {
                owner: name.clone(),
                label: row.label,
                head: row.head,
                kind: row.kind,
                file: row.file,
            })
        })
        .collect();
    labels.sort_by(|left, right| (&left.owner, &left.label).cmp(&(&right.owner, &right.label)));
    Ok(VersionedRegistryDocument::V2(RegistryDocumentV2 {
        namespace: NAMESPACE.to_owned(),
        version: [2, 0, 0],
        labels,
        source: RegistrySourceV2 {
            export_prefix: export_prefix.to_owned(),
            commit: source_commit(plan.root()),
            owners,
        },
        kinds: KindRelation::from_rows(
            snapshot.environments(),
            snapshot.environment_extensions(),
            snapshot.reserved_kinds(),
            snapshot.reserved_extensions(),
        ),
    }))
}

fn code_head(root: &Path, file: &Path, line: usize, fallback: &str) -> String {
    std::fs::read_to_string(root.join(file))
        .ok()
        .and_then(|text| {
            text.lines()
                .nth(line.saturating_sub(1))
                .map(str::trim)
                .map(str::to_owned)
        })
        .filter(|line| !line.is_empty())
        .unwrap_or_else(|| fallback.to_owned())
}

fn source_commit(root: &Path) -> String {
    let top = Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "--show-toplevel"])
        .output();
    let Ok(top) = top else {
        return "unknown".to_owned();
    };
    if !top.status.success() {
        return "unknown".to_owned();
    }
    let top = PathBuf::from(String::from_utf8_lossy(&top.stdout).trim());
    if top.canonicalize().ok() != root.canonicalize().ok() {
        return "unknown".to_owned();
    }
    Command::new("git")
        .current_dir(root)
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|hash| hash.len() == 40 && hash.bytes().all(|byte| byte.is_ascii_hexdigit()))
        .unwrap_or_else(|| "unknown".to_owned())
}

/// Write a registry document at the requested output path.
///
/// # Errors
///
/// Returns a named output refusal when the path cannot be written.
pub fn write_export(document: &RegistryDocument, out: &Path) -> Result<(), String> {
    crate::observation::destination::write(out, document.render())
        .map_err(|error| format!("cannot write export {}: {error}", out.display()))
}

/// Write either registry version at the requested output path.
///
/// # Errors
/// Returns a named output refusal when the path cannot be written.
pub fn write_versioned_export(
    document: &VersionedRegistryDocument,
    out: &Path,
) -> Result<(), String> {
    crate::observation::destination::write(out, document.render())
        .map_err(|error| format!("cannot write export {}: {error}", out.display()))
}

/// Report fields of a completed export command.
#[derive(Serialize)]
pub struct ExportReport {
    /// Published owner.
    pub owner: String,
    /// Output path.
    pub out: String,
    /// Number of labels exported.
    pub labels: usize,
}

/// Report fields for a version-two export.
#[derive(Serialize)]
pub struct ExportReportV2 {
    /// Effective published owner names in sorted order.
    pub owners: Vec<String>,
    /// Prefix used to publish each local owner.
    pub export_prefix: String,
    /// Output path.
    pub out: String,
    /// Total number of label rows.
    pub labels: usize,
}

#[cfg(test)]
mod registry_v2_tests {
    use super::{RegistryDocument, VersionedRegistryDocument};

    const V1: &str = "namespace = 'class.linter.labels'\nversion = [1, 0, 0]\nlabels = [{ label = 'rule:a:b', head = 'A', kind = 'rule', file = 'a.md' }]\n[source]\nowner = 'CONCEPT'\ncommit = 'unknown'\n[kinds]\nenvironments = []\nextensions = []\nreserved = []\nreserved_extensions = []\n";
    const V2: &str = "namespace = 'class.linter.labels'\nversion = [2, 0, 0]\nlabels = [{ owner = 'CONCEPT', label = 'rule:a:b', head = 'A', kind = 'rule', file = 'a.md' }]\n[source]\nexport_prefix = 'POINT'\ncommit = 'unknown'\nowners = ['CONCEPT', 'DESIGN']\n[kinds]\nenvironments = []\nextensions = []\nreserved = []\nreserved_extensions = []\n";

    /// The envelope selects the wire shape before its payload is decoded; incompatible shapes and major three refuse.
    ///
    /// # Panics
    /// Panics only if a fixed registry witness violates its expected shape or error.
    ///
    /// ´claim:export:registry-versions-refuse-incompatible-shapes-and-unknown-major´
    /// ´test:unit:registry-versions-refuse-incompatible-shapes-and-unknown-major´
    #[test]
    fn registry_versions_refuse_incompatible_shapes_and_unknown_major() {
        assert!(VersionedRegistryDocument::parse(V1).is_ok());
        assert!(VersionedRegistryDocument::parse(V2).is_ok());
        let minor =
            VersionedRegistryDocument::parse(&V2.replace("[2, 0, 0]", "[2, 3, 4]")).unwrap();
        assert!(minor.render().contains("version = [2, 3, 4]"));
        assert!(VersionedRegistryDocument::parse(&V1.replace("[1, 0, 0]", "[2, 0, 0]")).is_err());
        assert!(VersionedRegistryDocument::parse(&V2.replace("[2, 0, 0]", "[1, 0, 0]")).is_err());
        assert!(
            VersionedRegistryDocument::parse(&V2.replace("[2, 0, 0]", "[3, 0, 0]"))
                .unwrap_err()
                .contains("unknown registry major version: 3")
        );
    }

    /// Version two requires a nonempty sorted unique local-owner roster and well-formed rows assigned to that roster.
    ///
    /// ´claim:export:registry-v2-validates-roster-and-rows´
    /// ´test:unit:registry-v2-validates-roster-and-rows´
    #[test]
    fn registry_v2_validates_roster_and_rows() {
        for owners in [
            "[]",
            "['CONCEPT', 'CONCEPT']",
            "['DESIGN', 'CONCEPT']",
            "['bad']",
        ] {
            assert!(
                VersionedRegistryDocument::parse(&V2.replace("['CONCEPT', 'DESIGN']", owners))
                    .is_err()
            );
        }
        for replacement in ["owner = 'OTHER'", "owner = 'bad'"] {
            assert!(
                VersionedRegistryDocument::parse(&V2.replace("owner = 'CONCEPT'", replacement))
                    .is_err()
            );
        }
        for (from, to) in [
            ("export_prefix = 'POINT'", "export_prefix = 'BAD--PREFIX'"),
            ("kind = 'rule'", "kind = 'other'"),
            ("head = 'A'", "head = ' '"),
            ("file = 'a.md'", "file = '../a.md'"),
        ] {
            assert!(VersionedRegistryDocument::parse(&V2.replace(from, to)).is_err());
        }
        assert!(VersionedRegistryDocument::parse(&V2.replace("'POINT'", "'POINT-DESIGN'")).is_ok());
    }

    /// Duplicate owner-label pairs refuse while two owners may publish the same label.
    ///
    /// # Panics
    /// Panics only if a fixed duplicate witness does not produce the expected refusal.
    ///
    /// ´claim:export:registry-v2-uniqueness-is-scoped-to-owner´
    /// ´test:unit:registry-v2-uniqueness-is-scoped-to-owner´
    #[test]
    fn registry_v2_uniqueness_is_scoped_to_owner() {
        let duplicate = V2.replace(
            "head = 'A', kind = 'rule', file = 'a.md' }",
            "head = 'A', kind = 'rule', file = 'a.md' }, { owner = 'CONCEPT', label = 'rule:a:b', head = 'B', kind = 'rule', file = 'b.md' }",
        );
        assert!(
            VersionedRegistryDocument::parse(&duplicate)
                .unwrap_err()
                .contains("duplicate")
        );
        let distinct = duplicate.replace(
            "owner = 'CONCEPT', label = 'rule:a:b', head = 'B'",
            "owner = 'DESIGN', label = 'rule:a:b', head = 'B'",
        );
        assert!(VersionedRegistryDocument::parse(&distinct).is_ok());
    }

    /// Rendering orders rows by local owner and round-trips stably.
    ///
    /// # Panics
    /// Panics only if a fixed registry cannot be parsed, rendered, or ordered.
    ///
    /// ´claim:export:registry-v2-render-is-deterministic-by-owner-then-label´
    /// ´test:unit:registry-v2-render-is-deterministic-by-owner-then-label´
    #[test]
    fn registry_v2_render_is_deterministic_by_owner_then_label() {
        let mut document = match VersionedRegistryDocument::parse(V2).unwrap() {
            VersionedRegistryDocument::V2(document) => document,
            VersionedRegistryDocument::V1(_) => panic!("expected version two"),
        };
        let mut second = document.labels[0].clone();
        second.owner = "DESIGN".to_owned();
        second.label = "rule:a:a".to_owned();
        document.labels.insert(0, second);
        let rendered = document.render();
        assert!(
            rendered.find("owner = \"CONCEPT\"").unwrap()
                < rendered.find("owner = \"DESIGN\"").unwrap()
        );
        assert_eq!(
            rendered,
            super::RegistryDocumentV2::parse(&rendered)
                .unwrap()
                .render()
        );
    }

    /// The version-one API and the version-aware API render the original bytes identically.
    ///
    /// # Panics
    /// Panics only if the fixed version-one registry cannot be parsed.
    ///
    /// ´claim:export:registry-v1-render-bytes-stay-stable´
    /// ´test:unit:registry-v1-render-bytes-stay-stable´
    #[test]
    fn registry_v1_render_bytes_stay_stable() {
        let document = RegistryDocument::parse(V1).unwrap();
        let expected = "namespace = \"class.linter.labels\"\nversion = [1, 0, 0]\nlabels = [\n  { label = \"rule:a:b\", head = \"A\", kind = \"rule\", file = \"a.md\" },\n]\n\n[source]\nowner = \"CONCEPT\"\ncommit = \"unknown\"\n\n[kinds]\nenvironments = [\n]\nextensions = [\n]\nreserved = []\nreserved_extensions = []\n";
        assert_eq!(document.render(), expected);
        assert_eq!(
            VersionedRegistryDocument::parse(V1).unwrap().render(),
            expected
        );
    }

    /// Legacy reports retain singular owner while version-two reports carry the published roster and export prefix.
    ///
    /// # Panics
    /// Panics only if the fixed report values cannot be serialized.
    ///
    /// ´claim:export:export-reports-keep-their-versioned-fields´
    /// ´test:unit:export-reports-keep-their-versioned-fields´
    #[test]
    fn export_reports_keep_their_versioned_fields() {
        let legacy = serde_json::to_value(super::ExportReport {
            owner: "CONCEPT".to_owned(),
            out: "registry.toml".to_owned(),
            labels: 1,
        })
        .unwrap();
        assert_eq!(
            legacy,
            serde_json::json!({"owner": "CONCEPT", "out": "registry.toml", "labels": 1})
        );
        let current = serde_json::to_value(super::ExportReportV2 {
            owners: vec!["POINT-CONCEPT".to_owned(), "POINT-DESIGN".to_owned()],
            export_prefix: "POINT".to_owned(),
            out: "registry.toml".to_owned(),
            labels: 1,
        })
        .unwrap();
        assert_eq!(
            current,
            serde_json::json!({"owners": ["POINT-CONCEPT", "POINT-DESIGN"], "export_prefix": "POINT", "out": "registry.toml", "labels": 1})
        );
    }
}
