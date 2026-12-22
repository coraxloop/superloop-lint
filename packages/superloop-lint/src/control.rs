// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! The burn command's controlled maintenance modes: audit, append and the
//! lowering write.
//!
//! The three are modes of one command rather than three subcommands because they
//! are three readings of one relation — what the tree holds against what the
//! lists declare (´rule:lintcontracts:maintenance´). Bare verification is the
//! fourth reading and the default.
//!
//! Audit compares selected pairs without writing. Append raises or adds rows to
//! the complete current observation, and write lowers or removes rows after a
//! complete observation (´rule:lintcontracts:maintenance´). Each mode returns
//! one JSON result with comparisons, changes, and coverage explanations.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`missing_maintenance_route_is_incomplete`] | control | An absent maintenance route explains its unavailability without treating it as observed zero. An absent route is unavailable, explained, and does not fabricate zero. |
//! | [`a_zero_allowance_ceiling_drops_its_row`] | control | A zero allowance ceiling is not a row the loader can read. The permissive reader drops it and names its fingerprint in the encoding anomaly. |
//! | [`a_negative_allowance_ceiling_drops_its_row`] | control | A negative allowance ceiling is dropped with an encoding anomaly that names its fingerprint. |
//! | [`unsupported_fingerprint_rows_keep_their_repair_diagnostics`] | control | An unsupported allowance remains readable while its diagnostic gives the authored repair or explains the absent roster producer. |
//! | [`fingerprint_observation_is_limited_to_admissible_policies`] | control | Recognition names every admitting fingerprint policy and excludes freshness and roster policies despite their shared list codec. |
//! | [`a_noncanonical_allowance_ceiling_names_its_row`] | control | A non-positive allowance ceiling names the fingerprint row it rejects in its anomaly. |
//! | [`a_zero_path_count_ceiling_drops_its_row`] | control | A zero path-count ceiling is not a row the loader can read. The permissive reader drops it and names its reversible path in the encoding anomaly. |
//! | [`a_negative_path_count_ceiling_drops_its_row`] | control | A negative path-count ceiling is dropped with an encoding anomaly that names its reversible path. |
//! | [`an_empty_kept_reason_drops_its_row`] | control | An empty kept reason cannot settle a ratchet row. The reader names the encoding defect and drops the row before it can enter the register. |
//! | [`a_whitespace_only_kept_reason_drops_its_row`] | control | A reason containing only whitespace cannot settle a ratchet row. It raises the same encoding defect as an empty reason and drops the row. |
//! | [`a_family_less_pair_renders_as_it_always_did`] | control | A pair the corpus declares once renders exactly as it always did: two key components and no third. The family component is what an instanced pair gains, not a spelling every pair now carries, so a declaration holding no instanced pair crosses a rewrite byte for byte. |

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::burn::{census, index_burn_lists};
use crate::catalogue::{Codec, Observer, catalogued, spans_corpus};
use crate::finding::Finding;
use crate::pattern::BytePath;
use crate::plan::{
    ControlObservationPlan, ControlWritePlan, CorpusPlan, ExecutionPlan, PartitionPlan,
};
use crate::reference::Lexicon;
use crate::report::{CheckReport, verify_write_guard};
use crate::snapshot::{
    Allowance, DIRECTORY, DeclarationCore, LISTS_FILE, OwnerRow, Pair, PathCount, Rows, Snapshot,
};
use crate::spdx::violating_paths;
use crate::surface::SurfaceAst;

/// One tolerated violation's identity, in whichever codec its policy selects.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(untagged)]
pub enum Identity {
    /// A finding kind and its exact natural subject.
    Typed(crate::finding::AllowanceSubject),
    /// The legacy codec's identity: the file holding the occurrences.
    Path {
        /// The file.
        path: BytePath,
    },
    /// The ordinary codec's identity: a digest of the violation's own fields.
    Fingerprint {
        /// The digest.
        fingerprint: String,
    },
}

/// One row of a list, as a maintenance response carries it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Row {
    /// What the row tolerates.
    #[serde(flatten)]
    pub identity: Identity,
    /// How many occurrences of it are tolerated, when the codec has a ceiling.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub maximum: Option<u64>,
}

impl Row {
    /// The ceiling the universal comparison reads from this row.
    ///
    /// A path set omits the field because a path either stands in the set or
    /// does not. Its standing row therefore contributes the sole positive
    /// value the codec can express.
    const fn ceiling(&self) -> u64 {
        match self.maximum {
            Some(maximum) => maximum,
            None => 1,
        }
    }
}

/// One structurally parseable defect a declaration carries.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Anomaly {
    /// Which defect it is.
    pub code: &'static str,
    /// What the defect is, in words.
    pub message: String,
    /// The identity it attaches to, where it attaches to one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub identity: Option<Identity>,
}

/// What a maintenance run came to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Control {
    /// The operation was refused before or after a write; stdout stays empty.
    Refused {
        /// What was refused, in words.
        message: String,
        /// The phase that refused the operation.
        class: crate::observation::FailureClass,
    },
    /// The run completed and made its response durable.
    Completed {
        /// The exact bytes of the response written to stdout.
        bytes: Vec<u8>,
        /// How many failures the response reports, which decides the exit class.
        failures: usize,
    },
}

/// The hexadecimal digest of some bytes, in the form a declaration writes.
fn digest(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);

    let mut text = String::from("sha256:");

    for byte in hasher.finalize() {
        let _ignored = write!(text, "{byte:02x}");
    }

    text
}

/// Render a list file in the canonical form a writer emits.
///
/// The tables are emitted in the activation order, because that order is the
/// human declaration's own and a writer that resorted it would rewrite a file
/// nobody asked it to rewrite. The rows inside each table are emitted in decoded
/// byte-path or fingerprint order, which is the order they compare in.
///
/// A pair's whole identity stands in its table's key, family included. A pair a
/// corpus declares once is keyed by its owner and its policy, exactly as it
/// always was; a pair naming one deployment of a program the corpus deploys
/// several times is keyed by its owner, its policy and its family, which is the
/// key the loader reads it back under. A writer that emitted only the first two
/// components would collapse every deployment of one program onto one key and
/// hand back a file no loader could read, so the family is not a decoration on
/// the header but the part of it that keeps the deployments apart.
///
/// # Panics
///
/// Panics only if a subject's scalar or label list cannot serialize as TOML,
/// which the subject representation cannot arrange.
#[must_use]
pub fn render_lists(pairs: &[Pair], lists: &BTreeMap<Pair, Rows>) -> String {
    let mut text = String::new();

    for pair in pairs {
        let Some(rows) = lists.get(pair) else {
            continue;
        };

        if !text.is_empty() {
            text.push('\n');
        }

        let _ignored = match &pair.family {
            Some(family) => writeln!(text, "[{}.\"{}\".\"{family}\"]", pair.owner, pair.policy),
            None => writeln!(text, "[{}.\"{}\"]", pair.owner, pair.policy),
        };

        match rows {
            Rows::Allowances(rows) if rows.is_empty() => text.push_str("allowances = []\n"),
            Rows::PathCounts(rows) if rows.is_empty() => text.push_str("path_counts = []\n"),
            Rows::Paths(rows) if rows.is_empty() => text.push_str("paths = []\n"),
            Rows::Allowances(rows) => {
                text.push_str("allowances = [\n");

                for Allowance {
                    fingerprint,
                    subject,
                    maximum,
                } in rows
                {
                    if let Some(subject) = subject {
                        let _ignored = write!(text, "  {{ finding = {:?}", subject.finding);
                        for (field, value) in &subject.fields {
                            let encoded =
                                toml::Value::try_from(value).expect("subject serializes as TOML");
                            let _ignored = write!(text, ", {field} = {encoded}");
                        }
                        let _ignored = writeln!(text, ", maximum = {maximum} }},");
                    } else {
                        let _ignored = writeln!(
                            text,
                            "  {{ fingerprint = \"{fingerprint}\", maximum = {maximum} }},"
                        );
                    }
                }

                text.push_str("]\n");
            }
            Rows::PathCounts(rows) => {
                text.push_str("path_counts = [\n");

                for PathCount {
                    path,
                    maximum,
                    kept,
                } in rows
                {
                    if let Some(reason) = kept {
                        let _ignored = writeln!(
                            text,
                            "  {{ path = \"{}\", maximum = {maximum}, kept = {} }},",
                            path.display(),
                            quoted_toml_string(reason)
                        );
                    } else {
                        let _ignored = writeln!(
                            text,
                            "  {{ path = \"{}\", maximum = {maximum} }},",
                            path.display()
                        );
                    }
                }

                text.push_str("]\n");
            }
            Rows::Paths(rows) => {
                text.push_str("paths = [\n");

                for path in rows {
                    let _ignored = writeln!(text, "  \"{}\",", path.display());
                }

                text.push_str("]\n");
            }
        }
    }

    text
}

/// Render a reason as a TOML basic string, retaining its decoded text.
fn quoted_toml_string(reason: &str) -> String {
    let mut quoted = String::from("\"");

    for character in reason.chars() {
        match character {
            '"' => quoted.push_str("\\\""),
            '\\' => quoted.push_str("\\\\"),
            '\u{0008}' => quoted.push_str("\\b"),
            '\t' => quoted.push_str("\\t"),
            '\n' => quoted.push_str("\\n"),
            '\u{000C}' => quoted.push_str("\\f"),
            '\r' => quoted.push_str("\\r"),
            character if character.is_control() => {
                let _ignored = write!(quoted, "\\u{:04X}", u32::from(character));
            }
            character => quoted.push(character),
        }
    }

    quoted.push('"');
    quoted
}

/// What the tree currently holds for one pair, beside its non-failing explanations.
struct Observation {
    /// Each observed identity and its positive count.
    rows: BTreeMap<Identity, u64>,
    /// Human reasons that paths in the share are not governed by one half.
    explanations: Vec<String>,
    complete: bool,
    failed: bool,
}

/// Observe one pair through its policy's own recognizer.
///
/// The observation comes from the policy's own recognizer. An unrouted policy
/// observes nothing, and that is not the same as observing zero: a declaration
/// against one carries identities this binary could not have emitted, which the
/// audit reports rather than silently calling stale.
fn observe(
    root: &Path,
    pair: &Pair,
    route: Option<ControlObservationPlan<'_>>,
    report: &mut Option<CheckReport>,
) -> Observation {
    let mut observation = Observation {
        rows: BTreeMap::new(),
        explanations: Vec::new(),
        complete: false,
        failed: false,
    };
    let Some(route) = route else {
        observation
            .explanations
            .push("no observation route exists".into());
        return observation;
    };
    if pair.family.is_some()
        && matches!(
            route.snapshot().lists().get(pair),
            Some(Rows::Allowances(_))
        )
    {
        observation.explanations.push(
            "family-keyed allowance pairs are unavailable; only an owner-policy pair without a family can carry allowance rows".into(),
        );
        return observation;
    }
    if route
        .snapshot()
        .deferred_policies()
        .iter()
        .any(|deferred| deferred.owner == route.owner() && deferred.policy == route.policy())
    {
        observation
            .explanations
            .push("this owner-policy pair is deferred".into());
        return observation;
    }
    let Some(observer) = route.observer() else {
        observation
            .explanations
            .push("this policy has no supported observer".into());
        return observation;
    };
    match observer {
        Observer::BurnFamily(family) => observe_burn(root, &route, family, &mut observation),
        Observer::SpdxHeaders => observe_spdx(root, &route, &mut observation),
        Observer::InterchangeEnvelopes => observe_interchange(root, &route, &mut observation),
        Observer::TextNames => observe_text_names(&route, &mut observation),
        Observer::FilePathCitations => observe_file_path_citations(root, &route, &mut observation),
        observer if observes_fingerprints(observer) => {
            let Some(execution) = route.execution() else {
                observation
                    .explanations
                    .push("this pair has no execution plan".into());
                return observation;
            };
            let report =
                report.get_or_insert_with(|| crate::application::check_with_plan(execution));
            for reported in &report.findings {
                let finding = &reported.finding;
                if evaluation_failure(finding) {
                    let owner = crate::application::governing_owner(route.partition(), finding);
                    if owner.is_none() || owner == Some(route.owner()) {
                        observation.failed = true;
                        observation
                            .explanations
                            .push(format!("{finding} prevents complete observation"));
                    }
                }
            }
            observation.complete = allowance_route_complete(
                &route,
                report.findings.iter().map(|reported| &reported.finding),
            );
            observe_fingerprints(root, &route, report, &mut observation);
        }
        _ => observation
            .explanations
            .push("this policy has no supported observer".into()),
    }

    if matches!(
        observer,
        Observer::BurnFamily(_)
            | Observer::SpdxHeaders
            | Observer::InterchangeEnvelopes
            | Observer::TextNames
            | Observer::FilePathCitations
    ) {
        observation.complete = !observation.failed;
    }

    observation
}

/// Whether one allowance route has enough evidence to compare all its rows.
pub fn allowance_route_complete<'a>(
    route: &ControlObservationPlan<'_>,
    findings: impl Iterator<Item = &'a Finding>,
) -> bool {
    route.observer().is_some_and(observes_fingerprints)
        && route.execution().is_some()
        && !route
            .snapshot()
            .deferred_policies()
            .iter()
            .any(|deferred| deferred.owner == route.owner() && deferred.policy == route.policy())
        && !findings.into_iter().any(|finding| {
            evaluation_failure(finding)
                && crate::application::governing_owner(route.partition(), finding)
                    .is_none_or(|owner| owner == route.owner())
        })
}

/// Evaluation failures that prevent a pair from claiming a complete observation.
/// Every finding variant is classified here so adding one requires a decision.
#[expect(
    clippy::too_many_lines,
    reason = "every finding variant is classified explicitly"
)]
const fn evaluation_failure(finding: &Finding) -> bool {
    match finding {
        Finding::TraversalFailure { .. }
        | Finding::SourceParseFailure { .. }
        | Finding::UnpairedBacktick { .. }
        | Finding::UnclosedCommentaryFence { .. }
        | Finding::DataCitationEmptySelection { .. }
        | Finding::DataCitationAbsentFile { .. }
        | Finding::DataCitationIgnoredFile { .. }
        | Finding::DataCitationOwnerMismatch { .. } => true,
        Finding::RefusedDate { .. }
        | Finding::RefusedCommitId { .. }
        | Finding::RefusedPath { .. }
        | Finding::RefusedRelativeLink { .. }
        | Finding::RefusedWord { .. }
        | Finding::RefusedPattern { .. }
        | Finding::DataCitationBadValue { .. }
        | Finding::DataCitationMissingKey { .. }
        | Finding::PublicSet { .. }
        | Finding::UnreachedImport { .. }
        | Finding::PolicyImport { .. }
        | Finding::ReachDeclarationDivergence { .. }
        | Finding::ReachDeclarationOmission { .. }
        | Finding::DuplicateMint { .. }
        | Finding::UnwarrantedReservedKind { .. }
        | Finding::DeadUnpublishedLabel { .. }
        | Finding::UnresolvedCitation { .. }
        | Finding::UnresolvedCitationWantingImport { .. }
        | Finding::UnresolvedCitationBlockedImport { .. }
        | Finding::UnregisteredPrefix { .. }
        | Finding::SelfQualifiedImport { .. }
        | Finding::NonParenthesizedImport { .. }
        | Finding::MissingInventoryLabel { .. }
        | Finding::WrongInventoryLabel { .. }
        | Finding::CollidingDerivation { .. }
        | Finding::MisplacedInventoryLabel { .. }
        | Finding::UnfixableStandardPlace { .. }
        | Finding::OrphanTodoLabel { .. }
        | Finding::OrphanLegacyLabel { .. }
        | Finding::UnderivableAssetName { .. }
        | Finding::MintlessHead { .. }
        | Finding::HeadlessMint { .. }
        | Finding::UncataloguedHead { .. }
        | Finding::MisclassifiedHead { .. }
        | Finding::UnfulfilledOutlineEntry { .. }
        | Finding::UnclaimedHead { .. }
        | Finding::DoublyClaimedHead { .. }
        | Finding::UnknownOutlineEntry { .. }
        | Finding::UntrackableDocument { .. }
        | Finding::MalformedTrackingRow { .. }
        | Finding::ParticipatingTrackingCell { .. }
        | Finding::MissingAssemblyManifest { .. }
        | Finding::MalformedManifestRow { .. }
        | Finding::AbsentPart { .. }
        | Finding::UnassembledPart { .. }
        | Finding::StaleAssembly { .. }
        | Finding::DraftAssemblyWrite { .. }
        | Finding::LegacySectionReference { .. }
        | Finding::LegacyTagReference { .. }
        | Finding::LegacyRecordReference { .. }
        | Finding::LegacyUnprefixedRecordReference { .. }
        | Finding::BurnListGrowth { .. }
        | Finding::UndeclaredBurnSurface { .. }
        | Finding::StaleBurnEntry { .. }
        | Finding::UnusedAllowanceCapacity { .. }
        | Finding::MissingClaimLabel { .. }
        | Finding::DefectiveClaimLine { .. }
        | Finding::DuplicateClaimMint { .. }
        | Finding::UnresolvedClaimCitation { .. }
        | Finding::StaleTestIndex { .. }
        | Finding::StaleFolderMatrix { .. }
        | Finding::RepeatedFolderMatrix { .. }
        | Finding::WrongMatrixLevel { .. }
        | Finding::NearMiss { .. }
        | Finding::UnwarrantedCommentaryMint { .. }
        | Finding::MalformedCommentaryCitation { .. }
        | Finding::DanglingGeneratedCitation { .. }
        | Finding::BareGeneratedOccurrence { .. }
        | Finding::MalformedConstantIdentity { .. }
        | Finding::UncataloguedPinningProgram { .. }
        | Finding::RefusedConstantValue { .. }
        | Finding::MissingConstantPin { .. }
        | Finding::WrongConstantPin { .. }
        | Finding::UnwarrantedConstantPin { .. }
        | Finding::MissingConstantWarrant { .. }
        | Finding::NothingGoverned { .. }
        | Finding::InactiveProseOwner { .. }
        | Finding::UngovernedActivation { .. }
        | Finding::VacuousSurface { .. }
        | Finding::UntrackedPath { .. }
        | Finding::MissingTrackedPath { .. }
        | Finding::UnaccountedPath { .. }
        | Finding::MultiplyAccountedPath { .. }
        | Finding::UnderivablePackageName { .. }
        | Finding::MissingPolicyDependency { .. }
        | Finding::SpdxMultiplyIncluded { .. }
        | Finding::SpdxUngovernedPath { .. }
        | Finding::SpdxUncataloguedType { .. }
        | Finding::SpdxLinkedPath { .. }
        | Finding::SpdxIdleRow { .. }
        | Finding::SpdxMissingHeader { .. }
        | Finding::SpdxWrongIdentifier { .. }
        | Finding::SpdxRepeatedIdentifier { .. }
        | Finding::InterchangeMultiplyIncluded { .. }
        | Finding::InterchangeGlossUncovered { .. }
        | Finding::InterchangeLinkedPath { .. }
        | Finding::InterchangeIdleRow { .. }
        | Finding::FilePathCitation { .. }
        | Finding::FilePathGlossUncovered { .. }
        | Finding::FilePathGlossMultiplyIncluded { .. }
        | Finding::FilePathIdleGlossRow { .. }
        | Finding::FilePathCarrier { .. }
        | Finding::NonTextName { .. }
        | Finding::InterchangeEnvelope { .. } => false,
    }
}

fn observe_fingerprints(
    root: &Path,
    route: &ControlObservationPlan<'_>,
    report: &CheckReport,
    observation: &mut Observation,
) {
    let mut join = crate::application::EmittingPolicy::new(root);
    let mut details = BTreeMap::<String, (String, u64)>::new();

    for reported in &report.findings {
        let finding = &reported.finding;
        let policy = join.of_with_producer(finding, reported.producer);
        let owner = crate::application::governing_owner(route.partition(), finding);
        let location = finding
            .primary_location()
            .map_or_else(|| "unknown location".to_owned(), ToString::to_string);
        // Defensive: check currently carries a producer for every shared
        // profile variant it emits, but an unknown future source stays visible.
        if policy.is_none()
            && route.policy().starts_with("profile.")
            && owner == Some(route.owner())
            && matches!(
                finding,
                Finding::WrongInventoryLabel { .. }
                    | Finding::CollidingDerivation { .. }
                    | Finding::UnderivableAssetName { .. }
                    | Finding::UnfixableStandardPlace { .. }
            )
        {
            observation.explanations.push(format!(
                "{} at {location}: producing profile is unknown; finding remains blocking and unobserved",
                finding.code()
            ));
        }
        if policy != Some(route.policy()) {
            continue;
        }
        if owner != Some(route.owner()) {
            if owner.is_none() {
                observation.explanations.push(format!(
                    "{} at {location}: governing owner is unknown; finding remains blocking and unobserved",
                    finding.code()
                ));
            }
            continue;
        }
        let Some(subject) = finding.allowance_subject() else {
            continue;
        };
        let identity = Identity::Typed(subject.clone());
        let count = observation.rows.entry(identity).or_default();
        *count += 1;
        details.insert(
            format!("{} {:?}", subject.finding, subject.fields),
            (format!("{} at {location}", finding.code()), *count),
        );
    }
    observation
        .explanations
        .extend(details.into_iter().map(|(fingerprint, (site, count))| {
            format!("{fingerprint}: {site}: {count} occurrence(s)")
        }));
}

/// Whether maintenance observes fingerprint findings for this policy.
pub fn recognizes_fingerprints(policy: &str) -> bool {
    catalogued(policy).is_some_and(|row| observes_fingerprints(row.observer))
}

/// Historical digest used by tests that verify legacy rows cannot tolerate findings.
#[cfg(test)]
pub fn finding_fingerprint(finding: &Finding) -> Option<String> {
    serde_json::to_vec(finding)
        .ok()
        .map(|structured| digest(&structured))
}

const fn observes_fingerprints(observer: Observer) -> bool {
    match observer {
        Observer::LabelGraph
        | Observer::TestProfile
        | Observer::TodoProfile
        | Observer::LegacyProfile
        | Observer::ClaimProfile
        | Observer::ConstantProfile
        | Observer::OwnerReach => true,
        Observer::TestIndexes
        | Observer::TestMatrices
        | Observer::ConstantPins
        | Observer::AssemblyPublications
        | Observer::OwnerRoster
        | Observer::ReferenceMigration
        | Observer::BurnFamily(_)
        | Observer::SpdxHeaders
        | Observer::InterchangeEnvelopes
        | Observer::TextNames
        | Observer::FilePathCitations => false,
    }
}

fn unsupported_fingerprint_reason(policy: &str) -> &'static str {
    match policy {
        "projection.test-indexes-current"
        | "projection.test-matrices-current"
        | "projection.constant-pins-current" => {
            "this freshness policy deliberately offers no tolerance; repair authored defects and run superloop-lint project --root ROOT --write"
        }
        "assembly.publications-current" => {
            "this freshness policy deliberately offers no tolerance; repair authored defects and run superloop-lint assemble --root ROOT --write"
        }
        "owners.crate-names-conform" => {
            "this build does not emit roster findings, so it offers no fingerprint tolerance"
        }
        _ => "this policy has no fingerprint observation",
    }
}

fn observe_burn(
    root: &Path,
    route: &ControlObservationPlan<'_>,
    family: &str,
    observation: &mut Observation,
) {
    let planned = route
        .migrations()
        .and_then(|migrations| {
            migrations
                .runs()
                .iter()
                .find(|run| run.list().family() == family)
        })
        .map(crate::plan::BurnRun::list);
    let compatibility = planned
        .is_none()
        .then(|| index_burn_lists(route.snapshot()))
        .and_then(|lists| lists.into_iter().find(|list| list.family() == family));
    let Some(list) = planned.or(compatibility.as_ref()) else {
        return;
    };
    let (censused, _findings) = census(root, list, route.corpus(), route.partition().attribution());

    // A census declared over the corpus root is observed entire, because the
    // ratchet it earns is the repository's rather than any share's.
    let whole = list.spans_corpus();

    for row in censused.rows() {
        let Ok(path) = BytePath::decode(&row.path) else {
            continue;
        };
        let attributed = if route.migrations().is_some() {
            route.partition().owner(&path) == Some(route.owner())
        } else {
            attributed_to(&path, route.owner(), route.snapshot().partitions())
        };
        if whole || attributed {
            observation
                .rows
                .insert(Identity::Path { path }, row.count as u64);
        }
    }
}

fn observe_spdx(root: &Path, route: &ControlObservationPlan<'_>, observation: &mut Observation) {
    let attribution = route.partition().attribution_view();
    let selection = route.content().map_or_else(
        || {
            Cow::Owned(crate::spdx::selection_plan(
                route.snapshot().spdx(),
                &attribution,
            ))
        },
        |content| Cow::Borrowed(content.spdx()),
    );
    let governed: Vec<_> = selection
        .governed()
        .iter()
        .filter(|entry| entry.owner == route.owner())
        .cloned()
        .collect();

    for path in violating_paths(root, route.snapshot().spdx(), &governed) {
        observation
            .rows
            .insert(Identity::Path { path: path.clone() }, 1);
    }
    observation.explanations = selection
        .exclusions()
        .iter()
        .filter(|excluded| excluded.owner == route.owner())
        .map(|excluded| {
            format!(
                "spdx section: {}: excluded from the {} {} half by rule {}",
                excluded.path, excluded.owner, excluded.half, excluded.name
            )
        })
        .collect();
}

fn observe_interchange(
    root: &Path,
    route: &ControlObservationPlan<'_>,
    observation: &mut Observation,
) {
    let attribution = route.partition().attribution_view();
    let selection = route.content().map_or_else(
        || {
            Cow::Owned(crate::interchange::selection_plan(
                route.snapshot().interchange(),
                &attribution,
            ))
        },
        |content| Cow::Borrowed(content.interchange()),
    );
    let governed: Vec<_> = selection
        .governed()
        .iter()
        .filter(|entry| entry.owner == route.owner())
        .cloned()
        .collect();

    for path in crate::interchange::violating_paths(root, &governed) {
        observation
            .rows
            .insert(Identity::Path { path: path.clone() }, 1);
    }
    observation.explanations = selection
        .exclusions()
        .iter()
        .filter(|excluded| excluded.owner == route.owner())
        .map(|excluded| {
            format!(
                "interchange section: {}: excluded from the {} section by rule {}",
                excluded.path, excluded.owner, excluded.name
            )
        })
        .collect();
}

fn observe_text_names(route: &ControlObservationPlan<'_>, observation: &mut Observation) {
    let activated = BTreeSet::from([route.owner().to_owned()]);
    for path in crate::names::violating_paths(
        route.corpus().participating(),
        &route.partition().attribution_view(),
        &activated,
        route.snapshot().names(),
    ) {
        observation
            .rows
            .insert(Identity::Path { path: path.clone() }, 1);
    }
}

fn observe_file_path_citations(
    root: &Path,
    route: &ControlObservationPlan<'_>,
    observation: &mut Observation,
) {
    let attribution = route.partition().attribution_view();
    let selection = route.content().map_or_else(
        || {
            Cow::Owned(crate::reference::selection_plan(
                route.snapshot().references(),
                &attribution,
            ))
        },
        |content| Cow::Borrowed(content.references()),
    );
    let lexicon = Lexicon::from_tracked(route.corpus().base());
    let governed: Vec<_> = selection
        .governed()
        .iter()
        .filter(|entry| entry.owner == route.owner())
        .cloned()
        .collect();

    for (path, count) in
        crate::reference::counted(&crate::reference::census(root, &lexicon, &governed))
    {
        observation
            .rows
            .insert(Identity::Path { path: path.clone() }, count);
    }
    observation.explanations = selection
        .exclusions()
        .iter()
        .filter(|excluded| excluded.owner == route.owner())
        .map(|excluded| crate::reference::exclusion_line(&excluded.path, &excluded.name))
        .collect();
}

/// Whether the inclusion relation attributes a path to exactly this owner.
fn attributed_to(path: &BytePath, owner: &str, partitions: &[OwnerRow]) -> bool {
    let mut matched = partitions
        .iter()
        .filter(|row| row.pattern.admits_path(path));

    matches!((matched.next(), matched.next()), (Some(row), None) if row.owner == owner)
}

/// What a permissive read of the list file found.
struct Declared {
    /// The tables that could be read, keyed by their pair.
    lists: BTreeMap<Pair, Rows>,
    /// The defects each pair's table carries.
    anomalies: BTreeMap<Pair, Vec<Anomaly>>,
    /// Every declared row and table this read did not carry into `lists`.
    ///
    /// A permissive read exists so that a defect can be *reported*, and reporting
    /// a defect is the opposite of writing over it. What the reader drops is
    /// therefore remembered rather than merely counted: the whole-file rewrite an
    /// append performs renders `lists` and nothing else, so any row missing from
    /// it is a row the rewrite would delete without saying so. The names
    /// collected here are what a refusal says back to the caller.
    dropped: Vec<String>,
    /// The file's bytes as they stand, for the digest.
    bytes: Vec<u8>,
}

/// The list file's text standing above its first owner table, headed or inline:
/// its envelope, and any comment written with it.
///
/// The ratchet writer maintains the row array under an already-declared key and
/// stays out of the two reserved keys entirely, so what stands above the first
/// table crosses a rewrite byte for byte instead of being re-minted from a
/// constant this writer would then own. The envelope is a human declaration under
/// a ruling, exactly as every other declaration in this surface is, and a writer
/// that reproduced it from a literal would be quietly deciding what a document
/// claims about its own schema.
///
/// A file with nothing above its first table carries nothing across, and its
/// rendering is what it always was.
fn held_prefix(text: &str) -> Result<&str, String> {
    type Entries = BTreeMap<toml::Spanned<String>, toml::Value>;
    let entries = toml::from_str::<Entries>(text).map_err(|error| error.to_string())?;
    let first_owner = {
        entries
            .into_iter()
            .filter(|(key, _)| !matches!(key.get_ref().as_str(), "namespace" | "version"))
            .map(|(key, _)| {
                let start = key.span().start;
                let line = text[..start].rfind('\n').map_or(0, |at| at + 1);
                if text[line..].trim_start().starts_with('[') {
                    line
                } else {
                    start
                }
            })
            .min()
    };
    Ok(&text[..first_owner.unwrap_or(text.len())])
}

/// Read the list file permissively, turning every semantic defect into an anomaly.
///
/// Only a lexical failure refuses, because a declaration that does not parse has
/// nothing for an audit to report on. Everything the ordinary loader refuses —
/// a wrong codec, an orphan table, a pair with no table, a non-canonical
/// encoding or ordering, a duplicate identity, a path attributed elsewhere —
/// survives here as an anomaly, which is the recovery role that makes audit
/// worth running against a configuration no policy could run against.
///
/// Permissive is not a licence to read a row differently from the way the
/// ordinary loader reads it. The two readings answer different questions — one
/// reports a defect and the other refuses it — and they must agree on what a
/// defect *is*, or the permissive reading manufactures defects the strict one
/// does not have. Two agreements are load-bearing here. A key's program is
/// resolved through the deployment relation exactly as the loader resolves it,
/// so a key naming an instance document and one of its set entries is read as
/// the program that entry deploys rather than looked up as though its middle
/// component were a policy name. And owner containment is asked only of a policy
/// that divides the owner partition, because a census declared over the corpus
/// root reaches every share at once and its rows stand at the activating owner
/// wherever their files are (´rule:lintcontracts:ownership´).
trait ListContext {
    fn surface(&self) -> &SurfaceAst;
    fn deferred_policies(&self) -> &[crate::snapshot::DeferredPolicy];
    fn list_keys(&self) -> Vec<Pair>;
    fn partitions(&self) -> &[OwnerRow];
    fn program(&self, pair: &Pair) -> Option<&str>;
}

impl ListContext for Snapshot {
    fn deferred_policies(&self) -> &[crate::snapshot::DeferredPolicy] {
        self.deferred_policies()
    }

    fn surface(&self) -> &SurfaceAst {
        self.surface()
    }

    fn list_keys(&self) -> Vec<Pair> {
        self.list_keys()
    }

    fn partitions(&self) -> &[OwnerRow] {
        self.partitions()
    }

    fn program(&self, pair: &Pair) -> Option<&str> {
        self.program(pair)
    }
}

impl ListContext for DeclarationCore {
    fn deferred_policies(&self) -> &[crate::snapshot::DeferredPolicy] {
        self.deferred_policies()
    }

    fn surface(&self) -> &SurfaceAst {
        self.surface()
    }

    fn list_keys(&self) -> Vec<Pair> {
        self.policies().to_vec()
    }

    fn partitions(&self) -> &[OwnerRow] {
        self.partitions()
    }

    fn program(&self, pair: &Pair) -> Option<&str> {
        self.program(pair)
    }
}

fn read_list_syntax(
    root: &Path,
    context: &impl ListContext,
) -> Result<(Vec<u8>, crate::surface::ListDocument), String> {
    let path = root.join(DIRECTORY).join(LISTS_FILE);
    let document = context
        .surface()
        .document(LISTS_FILE)
        .ok_or_else(|| format!("{}: No such file or directory", path.display()))?;
    let bytes = document
        .bytes()
        .map_err(|error| format!("{}: {error}", path.display()))?
        .to_vec();
    let text = document
        .text()
        .map_err(|error| format!("{}: {error}", path.display()))?;
    let table =
        crate::snapshot::catalogued_list_table(context.surface(), context.deferred_policies())
            .map_err(|error| format!("{}: {error}", path.display()))?;
    let raw: crate::surface::ListDocument =
        table.try_into().map_err(|mut error: toml::de::Error| {
            error.set_input(Some(text));
            format!("{}: {error}", path.display())
        })?;
    Ok((bytes, raw))
}

#[allow(clippy::too_many_lines)]
fn read_lists(root: &Path, context: &impl ListContext) -> Result<Declared, String> {
    let activated = context.list_keys();
    let partitions = context.partitions();
    let (bytes, raw) = read_list_syntax(root, context)?;

    let declared: BTreeSet<&Pair> = activated.iter().collect();
    let mut lists = BTreeMap::new();
    let mut anomalies: BTreeMap<Pair, Vec<Anomaly>> = BTreeMap::new();
    let mut dropped: Vec<String> = Vec::new();

    for (owner, per_policy) in &raw.tables {
        for (policy, entry) in per_policy {
            let per_family: Vec<(Option<String>, &crate::surface::ListTable)> = match entry {
                crate::surface::ListEntry::Singleton(list) => vec![(None, list)],
                crate::surface::ListEntry::Instanced(families) => families
                    .iter()
                    .map(|(family, list)| (Some(family.clone()), list))
                    .collect(),
            };

            for (family, list) in per_family {
                let pair = Pair {
                    owner: owner.clone(),
                    policy: policy.clone(),
                    family,
                };

                let found = anomalies.entry(pair.clone()).or_default();

                if !declared.contains(&pair) {
                    found.push(Anomaly {
                        code: "pair_mismatch",
                        message: format!("{pair}: a list stands at a pair nothing activates"),
                        identity: None,
                    });
                }

                let Some(program) = context.program(&pair).map(str::to_owned) else {
                    found.push(Anomaly {
                        code: "pair_mismatch",
                        message: format!("{pair}: this binary catalogues no such policy"),
                        identity: None,
                    });

                    dropped.push(pair.to_string());

                    continue;
                };

                let Some(catalogued) = catalogued(&program) else {
                    found.push(Anomaly {
                        code: "pair_mismatch",
                        message: format!("{pair}: this binary catalogues no such policy"),
                        identity: None,
                    });

                    dropped.push(pair.to_string());

                    continue;
                };

                match (
                    catalogued.codec,
                    &list.allowances,
                    &list.path_counts,
                    &list.paths,
                ) {
                    (Codec::Fingerprint, Some(rows), None, None) => {
                        lists.insert(
                            pair.clone(),
                            Rows::Allowances(allowances(
                                &pair,
                                rows,
                                recognizes_fingerprints(&program),
                                found,
                                &mut dropped,
                            )),
                        );
                    }
                    (Codec::PathCount, None, Some(rows), None) => {
                        let read =
                            path_counts(&pair, &program, rows, partitions, found, &mut dropped);

                        lists.insert(pair.clone(), Rows::PathCounts(read));
                    }
                    (Codec::PathSet, None, None, Some(rows)) => {
                        let read = paths(&pair, &program, rows, partitions, found, &mut dropped);

                        lists.insert(pair.clone(), Rows::Paths(read));
                    }
                    _ => {
                        found.push(Anomaly {
                            code: "wrong_codec",
                            message: format!(
                                "{pair}: the policy selects `{}`",
                                catalogued.codec.field()
                            ),
                            identity: None,
                        });

                        dropped.push(pair.to_string());
                    }
                }
            }
        }
    }

    for pair in activated {
        if !lists.contains_key(&pair) {
            anomalies.entry(pair.clone()).or_default().push(Anomaly {
                code: "pair_mismatch",
                message: format!("{pair}: the activated pair carries no list"),
                identity: None,
            });
        }
    }

    anomalies.retain(|_pair, found| !found.is_empty());

    Ok(Declared {
        lists,
        anomalies,
        dropped,
        bytes,
    })
}

/// Read one fingerprint table, reporting its defects rather than refusing them.
fn allowances(
    pair: &Pair,
    rows: &[crate::surface::AllowanceRow],
    recognizes_fingerprints: bool,
    anomalies: &mut Vec<Anomaly>,
    dropped: &mut Vec<String>,
) -> Vec<Allowance> {
    let mut parsed: Vec<Allowance> = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();

    for row in rows {
        let identity = row.subject.as_ref().map_or_else(
            || Identity::Fingerprint {
                fingerprint: row.fingerprint.clone(),
            },
            |subject| Identity::Typed(subject.clone()),
        );

        if row.subject.is_none() && !is_fingerprint(&row.fingerprint) {
            anomalies.push(Anomaly {
                code: "noncanonical_encoding",
                message: format!("{pair}: {} is not a canonical fingerprint", row.fingerprint),
                identity: Some(identity),
            });

            dropped.push(format!("{pair}: {}", row.fingerprint));

            continue;
        }

        if !seen.insert(identity.clone()) {
            anomalies.push(Anomaly {
                code: "duplicate_identity",
                message: format!("{pair}: {identity:?} stands twice"),
                identity: Some(identity.clone()),
            });

            dropped.push(format!("{pair}: {identity:?}"));

            continue;
        }

        if !recognizes_fingerprints {
            anomalies.push(Anomaly {
                code: "unrecognized_fingerprint",
                message: format!(
                    "{pair}: {}: {}",
                    row.fingerprint,
                    unsupported_fingerprint_reason(&pair.policy)
                ),
                identity: Some(identity.clone()),
            });
        }

        let Some(maximum) = (row.maximum >= 1).then_some(row.maximum.cast_unsigned()) else {
            anomalies.push(Anomaly {
                code: "noncanonical_encoding",
                message: format!(
                    "{pair}: {}: a ceiling is a positive integer",
                    row.fingerprint
                ),
                identity: Some(identity),
            });

            dropped.push(format!("{pair}: {}", row.fingerprint));

            continue;
        };

        parsed.push(Allowance {
            fingerprint: row.fingerprint.clone(),
            subject: row.subject.clone(),
            maximum,
        });
    }

    if parsed.windows(2).any(|pair| pair[0] > pair[1]) {
        anomalies.push(Anomaly {
            code: "noncanonical_order",
            message: format!("{pair}: the rows are not in fingerprint order"),
            identity: None,
        });
    }

    parsed.sort();
    parsed
}

/// Read one path-count table, reporting its defects rather than refusing them.
///
/// Owner containment is asked exactly when the ordinary loader asks it, which is
/// exactly when the policy divides the owner partition. A census declared over
/// the corpus root does not divide it, and its rows are held at the activating
/// owner wherever their files stand.
fn path_counts(
    pair: &Pair,
    program: &str,
    rows: &[crate::surface::PathCountRow],
    partitions: &[OwnerRow],
    anomalies: &mut Vec<Anomaly>,
    dropped: &mut Vec<String>,
) -> Vec<PathCount> {
    let mut parsed: Vec<PathCount> = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();

    for row in rows {
        let path = match BytePath::decode(&row.path) {
            Ok(path) => path,
            Err(defect) => {
                anomalies.push(Anomaly {
                    code: "noncanonical_encoding",
                    message: format!("{pair}: {}: {defect}", row.path),
                    identity: None,
                });

                dropped.push(format!("{pair}: {}", row.path));

                continue;
            }
        };

        let identity = Identity::Path { path: path.clone() };

        let Some(maximum) = (row.maximum >= 1).then_some(row.maximum.cast_unsigned()) else {
            anomalies.push(Anomaly {
                code: "noncanonical_encoding",
                message: format!(
                    "{pair}: {}: a ceiling is a positive integer",
                    path.display()
                ),
                identity: Some(identity),
            });

            dropped.push(format!("{pair}: {}", path.display()));

            continue;
        };

        if row
            .kept
            .as_ref()
            .is_some_and(|reason| reason.trim().is_empty())
        {
            anomalies.push(Anomaly {
                code: "noncanonical_encoding",
                message: format!("{pair}: {}: a kept reason is non-empty", path.display()),
                identity: Some(identity),
            });

            dropped.push(format!("{pair}: {}", path.display()));

            continue;
        }

        if !seen.insert(path.clone()) {
            anomalies.push(Anomaly {
                code: "duplicate_identity",
                message: format!("{pair}: {} stands twice", path.display()),
                identity: Some(identity),
            });

            dropped.push(format!("{pair}: {}", path.display()));

            continue;
        }

        if !spans_corpus(program) && !attributed_to(&path, &pair.owner, partitions) {
            anomalies.push(Anomaly {
                code: "owner_path_mismatch",
                message: format!(
                    "{pair}: the inclusion relation attributes {} elsewhere",
                    path.display()
                ),
                identity: Some(identity),
            });

            dropped.push(format!("{pair}: {}", path.display()));

            continue;
        }

        parsed.push(PathCount {
            path,
            maximum,
            kept: row.kept.clone(),
        });
    }

    if parsed.windows(2).any(|window| window[0] > window[1]) {
        anomalies.push(Anomaly {
            code: "noncanonical_order",
            message: format!("{pair}: the rows are not in decoded byte-path order"),
            identity: None,
        });
    }

    parsed.sort();
    parsed
}

/// Read one path-set table, reporting its defects rather than refusing them.
///
/// Owner containment is asked under the same condition a path-count table's is,
/// because the question belongs to the policy and not to the codec.
fn paths(
    pair: &Pair,
    program: &str,
    rows: &[String],
    partitions: &[OwnerRow],
    anomalies: &mut Vec<Anomaly>,
    dropped: &mut Vec<String>,
) -> Vec<BytePath> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();

    for encoded in rows {
        let path = match BytePath::decode(encoded) {
            Ok(path) => path,
            Err(defect) => {
                anomalies.push(Anomaly {
                    code: "noncanonical_encoding",
                    message: format!("{pair}: {encoded}: {defect}"),
                    identity: None,
                });

                dropped.push(format!("{pair}: {encoded}"));

                continue;
            }
        };

        let identity = Identity::Path { path: path.clone() };

        if !seen.insert(path.clone()) {
            anomalies.push(Anomaly {
                code: "duplicate_identity",
                message: format!("{pair}: {} stands twice", path.display()),
                identity: Some(identity),
            });

            dropped.push(format!("{pair}: {}", path.display()));

            continue;
        }

        if !spans_corpus(program) && !attributed_to(&path, &pair.owner, partitions) {
            anomalies.push(Anomaly {
                code: "owner_path_mismatch",
                message: format!(
                    "{pair}: the inclusion relation attributes {} elsewhere",
                    path.display()
                ),
                identity: Some(identity),
            });

            dropped.push(format!("{pair}: {}", path.display()));

            continue;
        }

        parsed.push(path);
    }

    if parsed.windows(2).any(|window| window[0] > window[1]) {
        anomalies.push(Anomaly {
            code: "noncanonical_order",
            message: format!("{pair}: the rows are not in decoded byte-path order"),
            identity: None,
        });
    }

    parsed.sort();
    parsed
}

/// Whether text is this producer's canonical fingerprint form.
fn is_fingerprint(text: &str) -> bool {
    text.strip_prefix("sha256:").is_some_and(|digits| {
        digits.len() == 64
            && digits
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
    })
}

/// The rows of a list, as a response carries them.
fn rows_of(rows: &Rows) -> Vec<Row> {
    match rows {
        Rows::Allowances(rows) => rows
            .iter()
            .map(|row| Row {
                identity: row.subject.as_ref().map_or_else(
                    || Identity::Fingerprint {
                        fingerprint: row.fingerprint.clone(),
                    },
                    |subject| Identity::Typed(subject.clone()),
                ),
                maximum: Some(row.maximum),
            })
            .collect(),
        Rows::PathCounts(rows) => rows
            .iter()
            .map(|row| Row {
                identity: Identity::Path {
                    path: row.path.clone(),
                },
                maximum: Some(row.maximum),
            })
            .collect(),
        // The path-set codec carries no ceiling, because the identity holds at
        // most one violation. The universal comparison supplies its sole
        // positive value when it reads the row.
        Rows::Paths(rows) => rows
            .iter()
            .map(|path| Row {
                identity: Identity::Path { path: path.clone() },
                maximum: None,
            })
            .collect(),
    }
}

/// The ceiling a list declares for each identity.
fn registered_of(rows: Option<&Rows>) -> BTreeMap<Identity, u64> {
    rows.map(rows_of)
        .unwrap_or_default()
        .into_iter()
        .map(|row| {
            let maximum = row.ceiling();
            (row.identity, maximum)
        })
        .collect()
}

/// Raise or insert one row in a staged list.
fn raise(rows: &mut Rows, row: &Row) {
    match (rows, &row.identity) {
        (Rows::PathCounts(rows), Identity::Path { path }) => {
            let Some(maximum) = row.maximum else {
                return;
            };

            match rows.iter_mut().find(|held| held.path == *path) {
                Some(held) => held.maximum = maximum,
                None => rows.push(PathCount {
                    path: path.clone(),
                    maximum,
                    kept: None,
                }),
            }

            rows.sort();
        }
        (Rows::Paths(rows), Identity::Path { path }) => {
            // The codec has no ceiling to raise, so a row already standing is
            // already what an append would make it.
            if !rows.contains(path) {
                rows.push(path.clone());
            }

            rows.sort();
        }
        (Rows::Allowances(rows), Identity::Fingerprint { fingerprint }) => {
            let Some(maximum) = row.maximum else {
                return;
            };

            match rows
                .iter_mut()
                .find(|held| held.fingerprint == *fingerprint)
            {
                Some(held) => held.maximum = maximum,
                None => rows.push(Allowance {
                    fingerprint: fingerprint.clone(),
                    subject: None,
                    maximum,
                }),
            }

            rows.sort();
        }
        (Rows::Allowances(rows), Identity::Typed(subject)) => {
            let Some(maximum) = row.maximum else {
                return;
            };
            match rows
                .iter_mut()
                .find(|held| held.subject.as_ref() == Some(subject))
            {
                Some(held) => held.maximum = maximum,
                None => rows.push(Allowance {
                    fingerprint: String::new(),
                    subject: Some(subject.clone()),
                    maximum,
                }),
            }
            rows.sort();
        }
        // The observer and declared list codec agree for every admitted pair.
        _ => {}
    }
}

/// Lower every declared list to what the census now finds, and never raise one.
///
/// A ceiling above the observation comes down to it, a row whose occurrences are
/// gone is removed, and a ceiling below the observation is left exactly where it
/// stands — that is growth, and growth passes the other door or none.
/// Incomplete observation reasons are emitted as structured warning diagnostics.
#[must_use]
pub fn lower(
    root: &Path,
    snapshot: &Snapshot,
    corpus: &CorpusPlan,
    partition: &PartitionPlan,
) -> BTreeMap<Pair, Rows> {
    let mut lowered = snapshot.lists().clone();
    let mut report = None;

    for (pair, rows) in &mut lowered {
        let route = ControlObservationPlan::compatibility(snapshot, pair, corpus, partition);
        let observation = observe(root, pair, Some(route), &mut report);
        for reason in &observation.explanations {
            tracing::warn!(owner = %pair.owner, policy = %pair.policy, reason = %reason, "list lowering observation");
        }
        if !observation.complete {
            continue;
        }
        lower_rows(rows, &observation.rows);
    }

    lowered
}

fn lower_planned(plan: ControlWritePlan<'_>) -> BTreeMap<Pair, Rows> {
    let snapshot = plan.snapshot();
    let mut lowered = snapshot.lists().clone();
    let mut report = None;

    for (pair, rows) in &mut lowered {
        let observation = observe(plan.root(), pair, plan.observation(pair), &mut report);
        for reason in &observation.explanations {
            tracing::warn!(owner = %pair.owner, policy = %pair.policy, reason = %reason, "list lowering observation");
        }
        if !observation.complete {
            continue;
        }
        lower_rows(rows, &observation.rows);
    }

    lowered
}

fn lower_rows(rows: &mut Rows, observed: &BTreeMap<Identity, u64>) {
    match rows {
        Rows::PathCounts(rows) => {
            rows.retain_mut(|row| {
                let identity = Identity::Path {
                    path: row.path.clone(),
                };
                let held = observed.get(&identity).copied().unwrap_or_default();

                // A ceiling above the observation comes down to it; one
                // below it is growth and stays exactly where it stands.
                row.maximum = row.maximum.min(held);

                held > 0
            });
        }
        Rows::Paths(rows) => rows.retain(|path| {
            let identity = Identity::Path { path: path.clone() };
            observed.contains_key(&identity)
        }),
        Rows::Allowances(rows) => rows.retain_mut(|row| {
            let identity = row.subject.as_ref().map_or_else(
                || Identity::Fingerprint {
                    fingerprint: row.fingerprint.clone(),
                },
                |subject| Identity::Typed(subject.clone()),
            );
            let held = observed.get(&identity).copied().unwrap_or_default();
            row.maximum = row.maximum.min(held);
            row.maximum > 0
        }),
    }
}

/// Write bytes to a path by writing beside it and renaming, so no reader sees a half file.
fn replace_atomically(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let staging = path.with_extension("linter-staging");

    crate::observation::destination::write(&staging, bytes)?;
    std::fs::rename(&staging, path)
}

/// Lower the declared lists in place, answering whether the file moved.
///
/// This is the declared half of the lowering write. The Markdown registers keep
/// their own writer, because a view and the declaration it renders are two
/// artifacts and the campaign still reads both; what this adds is that a wave
/// which has earned a lower ceiling records it in the declaration as well.
///
/// A tree with no declaration has nothing to lower and is not a failure.
/// Incomplete observation reasons are emitted as structured warning diagnostics.
///
/// # Errors
///
/// Returns read or replacement errors, or refuses malformed rendered TOML.
///
pub fn lower_lists(plan: &ExecutionPlan) -> std::io::Result<bool> {
    lower_lists_with_plan(plan.control_write())
}

/// Lower the declared list file through its typed control write subplan.
///
/// # Errors
///
/// Returns read or replacement errors, or refuses malformed rendered TOML.
pub fn lower_lists_with_plan(plan: ControlWritePlan<'_>) -> std::io::Result<bool> {
    let snapshot = plan.snapshot();

    let root = plan.root();
    let path = root.join(DIRECTORY).join(LISTS_FILE);
    let held = std::fs::read_to_string(&path)?;
    let rendered = rewrite_lists(
        snapshot,
        held.as_bytes(),
        &snapshot.list_keys(),
        &lower_planned(plan),
    )
    .map_err(std::io::Error::other)?;

    if held == rendered {
        return Ok(false);
    }

    toml::from_str::<toml::Table>(&rendered).map_err(|error| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            format!("refusing invalid rendered lists: {error}"),
        )
    })?;
    replace_atomically(&path, rendered.as_bytes())?;

    Ok(true)
}

/// Direction selected by a generated maintenance invocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaintenanceMode {
    Audit,
    Append,
    Write,
}

impl MaintenanceMode {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Audit => "audit",
            Self::Append => "append",
            Self::Write => "write",
        }
    }
}

/// Compare and, when requested, move selected lists in one direction.
#[must_use]
#[expect(
    clippy::too_many_lines,
    reason = "one ordered directional comparison and publication"
)]
pub fn maintain_generated_with_plan(
    plan: ControlWritePlan<'_>,
    mode: MaintenanceMode,
    owners: &[String],
    policies: &[String],
) -> Control {
    let refused = |message: String, class| Control::Refused { message, class };
    let root = plan.root();
    let snapshot = plan.snapshot();
    let declared = match read_lists(root, snapshot) {
        Ok(declared) => declared,
        Err(message) => return refused(message, crate::observation::FailureClass::Reader),
    };
    if mode != MaintenanceMode::Audit && !declared.dropped.is_empty() {
        return refused(
            format!(
                "list rewrite would drop malformed rows: {}",
                declared.dropped.join(", ")
            ),
            crate::observation::FailureClass::Verification,
        );
    }
    let mut keys = snapshot.list_keys();
    for deferred in snapshot.deferred_policies() {
        let pair = Pair::singleton(deferred.owner.clone(), deferred.policy.clone());
        if !keys.contains(&pair) {
            keys.push(pair);
        }
    }
    for owner in owners {
        if !keys.iter().any(|pair| &pair.owner == owner) {
            return refused(
                format!("unknown owner selector {owner}"),
                crate::observation::FailureClass::Usage,
            );
        }
    }
    for policy in policies {
        if !keys.iter().any(|pair| &pair.policy == policy) {
            return refused(
                format!("unknown policy selector {policy}"),
                crate::observation::FailureClass::Usage,
            );
        }
    }
    let selected: Vec<Pair> = keys
        .into_iter()
        .filter(|pair| {
            (owners.is_empty() || owners.contains(&pair.owner))
                && (policies.is_empty() || policies.contains(&pair.policy))
        })
        .collect();
    if selected.is_empty() {
        return refused(
            "owner and policy selectors admit no pair".into(),
            crate::observation::FailureClass::Usage,
        );
    }
    let (_counts, mut coherence) = verify_write_guard(plan.guard());
    coherence.retain(|finding| {
        !matches!(
            finding,
            Finding::SpdxMissingHeader { .. }
                | Finding::SpdxWrongIdentifier { .. }
                | Finding::SpdxRepeatedIdentifier { .. }
                | Finding::InterchangeEnvelope { .. }
                | Finding::NonTextName { .. }
                | Finding::FilePathCitation { .. }
        )
    });
    if mode != MaintenanceMode::Audit && !coherence.is_empty() {
        return refused(
            coherence
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
            crate::observation::FailureClass::Configuration,
        );
    }
    let before_families = crate::application::burn_with_plan(plan.execution(), false).families;
    let mut staged = declared.lists.clone();
    let mut check_report = None;
    let mut targets = Vec::new();
    let mut skipped_pairs = Vec::new();
    let mut directions = BTreeSet::<String>::new();
    let mut unchanged_total = 0;
    let mut failures = coherence.len();
    for pair in &selected {
        let mut observation = observe(root, pair, plan.observation(pair), &mut check_report);
        let anomalies = declared.anomalies.get(pair).cloned().unwrap_or_default();
        if anomalies
            .iter()
            .any(|anomaly| anomaly.code == "unrecognized_fingerprint")
        {
            observation
                .explanations
                .push("unsupported allowance rows require reviewed removal by hand".into());
            directions.insert("review and remove unsupported allowance rows by hand".into());
        }
        let registered = registered_of(declared.lists.get(pair));
        let mut added = Vec::new();
        let mut raised = Vec::new();
        let mut lowered = Vec::new();
        let mut removed = Vec::new();
        let mut equal = Vec::new();
        let mut growth = Vec::new();
        let mut shrink = Vec::new();
        let mut stale = Vec::new();
        if observation.complete {
            let identities: BTreeSet<_> = registered
                .keys()
                .chain(observation.rows.keys())
                .cloned()
                .collect();
            for identity in identities {
                let before = registered.get(&identity).copied().unwrap_or_default();
                let observed = observation.rows.get(&identity).copied().unwrap_or_default();
                let comparison = serde_json::json!({"identity": identity, "previous": before, "observed": observed});
                if observed > before {
                    growth.push(comparison.clone());
                    if mode != MaintenanceMode::Append {
                        directions.insert("run burn --append to review remaining growth".into());
                        failures += 1;
                    }
                    if mode != MaintenanceMode::Write {
                        if before == 0 {
                            added.push(comparison);
                        } else {
                            raised.push(comparison);
                        }
                    }
                    if mode == MaintenanceMode::Append {
                        let row = Row {
                            identity: identity.clone(),
                            maximum: (!matches!(identity, Identity::Path { .. })
                                || !matches!(declared.lists.get(pair), Some(Rows::Paths(_))))
                            .then_some(observed),
                        };
                        let rows = staged.entry(pair.clone()).or_insert_with(|| {
                            match declared.lists.get(pair) {
                                Some(Rows::Paths(_)) => Rows::Paths(Vec::new()),
                                Some(Rows::PathCounts(_)) => Rows::PathCounts(Vec::new()),
                                _ => Rows::Allowances(Vec::new()),
                            }
                        });
                        raise(rows, &row);
                    }
                } else if before > 0 && observed == 0 {
                    stale.push(comparison.clone());
                    if mode != MaintenanceMode::Write {
                        directions.insert("run burn --write to remove unused capacity".into());
                        failures += 1;
                    }
                    if mode != MaintenanceMode::Append {
                        removed.push(comparison);
                    }
                } else if before > observed {
                    shrink.push(comparison.clone());
                    if mode != MaintenanceMode::Write {
                        directions.insert("run burn --write to lower unused capacity".into());
                        failures += 1;
                    }
                    if mode != MaintenanceMode::Append {
                        lowered.push(comparison);
                    }
                } else {
                    equal.push(comparison);
                }
            }
            if mode == MaintenanceMode::Write
                && let Some(rows) = staged.get_mut(pair)
            {
                lower_rows(rows, &observation.rows);
            }
            unchanged_total += equal.len();
        } else {
            skipped_pairs.push(serde_json::json!({
                "owner": pair.owner, "policy": pair.policy, "family": pair.family,
                "coverage": if observation.failed { "evaluation_failed" } else { "unavailable" },
                "reasons": observation.explanations,
            }));
            if observation.failed {
                failures += 1;
            }
        }
        failures += anomalies
            .iter()
            .filter(|anomaly| anomaly.code != "unrecognized_fingerprint")
            .count();
        targets.push(serde_json::json!({
            "owner": pair.owner, "policy": pair.policy, "family": pair.family,
            "coverage": if observation.complete { "complete" } else if observation.failed { "evaluation_failed" } else { "unavailable" },
            "reasons": observation.explanations,
            "state": declared.lists.get(pair).map(rows_of).unwrap_or_default(),
            "anomalies": anomalies,
            "unchanged_total": equal.len(),
            "equal": equal, "growth": growth, "shrink": shrink, "stale": stale,
            "added": added, "raised": raised, "lowered": lowered, "removed": removed,
        }));
    }
    let mut emitting = crate::application::EmittingPolicy::new(root);
    let untolerable: Vec<_> = check_report
        .as_ref()
        .map(|report: &CheckReport| {
            report
                .findings
                .iter()
                .filter(|reported| {
                    let handled_path = emitting
                        .of_with_producer(&reported.finding, reported.producer)
                        .and_then(|name| catalogued(name).map(|policy| (name, policy)))
                        .is_some_and(|(name, policy)| {
                            matches!(policy.codec, Codec::PathCount | Codec::PathSet)
                                && crate::application::governing_owner(
                                    plan.topology().partition(),
                                    &reported.finding,
                                )
                                .is_some_and(|owner| {
                                    selected
                                        .iter()
                                        .any(|pair| pair.owner == owner && pair.policy == name)
                                })
                        });
                    reported.finding.is_failure()
                        && reported.finding.allowance_subject().is_none()
                        && !handled_path
                        && !matches!(
                            reported.finding,
                            Finding::UnusedAllowanceCapacity { .. }
                                | Finding::BurnListGrowth { .. }
                                | Finding::StaleBurnEntry { .. }
                        )
                })
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    failures += untolerable.len();
    if !untolerable.is_empty() {
        directions.insert("repair remaining untolerable defects".into());
    }
    let before = digest(&declared.bytes);
    let wrote = mode != MaintenanceMode::Audit && staged != declared.lists;
    let after = if wrote {
        let rendered = match rewrite_lists(
            snapshot,
            &declared.bytes,
            &snapshot.ordered(&staged),
            &staged,
        ) {
            Ok(rendered) => rendered,
            Err(message) => {
                return refused(message, crate::observation::FailureClass::Verification);
            }
        };
        if let Err(error) = toml::from_str::<toml::Table>(&rendered) {
            return refused(
                format!("refusing invalid rendered lists: {error}"),
                crate::observation::FailureClass::Verification,
            );
        }
        let path = root.join(DIRECTORY).join(LISTS_FILE);
        if let Err(error) = replace_atomically(&path, rendered.as_bytes()) {
            return refused(
                format!("{}: {error}", path.display()),
                crate::observation::FailureClass::Mutation,
            );
        }
        digest(rendered.as_bytes())
    } else {
        before.clone()
    };
    let converged = failures == 0 && skipped_pairs.is_empty();
    let families = if wrote {
        let refreshed = match ExecutionPlan::compile(root, crate::snapshot::configuration(root)) {
            Ok(refreshed) => refreshed,
            Err(error) => {
                return refused(
                    format!(
                        "cannot refresh the post-write family census: {error:?}; the list file may already have changed"
                    ),
                    crate::observation::FailureClass::Publication,
                );
            }
        };
        crate::application::burn_with_plan(&refreshed, false).families
    } else {
        before_families
    };
    let response = serde_json::json!({
        "operation": mode.as_str(), "root": root.display().to_string(),
        "families": families,
        "selected_pairs": selected, "targets": targets, "skipped_pairs": skipped_pairs,
        "unchanged_total": unchanged_total,
        "before_lists_sha256": before, "after_lists_sha256": after,
        "failures": failures, "converged": converged,
        "directions": directions,
        "applied": mode != MaintenanceMode::Audit,
        "findings": untolerable,
    });
    let mut bytes = match serde_json::to_vec(&response) {
        Ok(bytes) => bytes,
        Err(error) => {
            return refused(
                format!("{error}; the list file may already have changed"),
                crate::observation::FailureClass::Publication,
            );
        }
    };
    bytes.push(b'\n');
    Control::Completed { bytes, failures }
}

fn rewrite_lists(
    snapshot: &Snapshot,
    bytes: &[u8],
    pairs: &[Pair],
    lists: &BTreeMap<Pair, Rows>,
) -> Result<String, String> {
    let held = std::str::from_utf8(bytes).map_err(|error| error.to_string())?;
    if snapshot.deferred_policies().is_empty() {
        return Ok(format!(
            "{}{}",
            held_prefix(held)?,
            render_lists(pairs, lists)
        ));
    }
    let (starts, inline, mut removed) =
        list_table_starts(held, pairs, snapshot.deferred_policies())?;
    let mut replacements = Vec::new();
    let mut emitted = BTreeSet::new();
    for (index, (start, pair)) in starts.iter().enumerate() {
        let end = starts.get(index + 1).map_or(held.len(), |(at, _)| *at);
        let section = &held[*start..end];
        if let Some(pair) = pair {
            let replacement = if pairs.contains(pair) && emitted.insert(pair.clone()) {
                render_lists(std::slice::from_ref(pair), lists)
            } else {
                String::new()
            };
            // Comments and blank lines following a table belong to the source,
            // including an introduction to the next deferred table.
            let mut content_end = 0;
            let mut offset = 0;
            for line in section.split_inclusive('\n') {
                offset += line.len();
                if !line.trim().is_empty() && !line.trim_start().starts_with('#') {
                    content_end = offset;
                }
            }
            replacements.push((*start..*start + content_end, replacement));
        }
    }
    for (span, pair) in inline {
        let canonical: toml::Table =
            toml::from_str(&render_lists(std::slice::from_ref(&pair), lists))
                .map_err(|error| error.to_string())?;
        let mut value = &canonical[&pair.owner][&pair.policy];
        if let Some(family) = &pair.family {
            value = &value[family];
        }
        replacements.push((span, value.to_string()));
        emitted.insert(pair);
    }
    removed.sort_by_key(|span| span.start);
    let mut merged: RemovedLists = Vec::new();
    for span in removed {
        if let Some(last) = merged.last_mut()
            && last.end >= span.start
        {
            last.end = last.end.max(span.end);
        } else {
            merged.push(span);
        }
    }
    replacements.extend(merged.into_iter().map(|span| (span, String::new())));
    replacements.sort_by_key(|(span, _)| span.start);
    let mut rendered = String::new();
    let mut cursor = 0;
    for (span, replacement) in replacements {
        if span.start < cursor || span.end < span.start || span.end > held.len() {
            return Err("overlapping or invalid list replacement spans".to_owned());
        }
        rendered.push_str(&held[cursor..span.start]);
        rendered.push_str(&replacement);
        cursor = span.end;
    }
    rendered.push_str(&held[cursor..]);
    let missing: Vec<_> = pairs
        .iter()
        .filter(|pair| !emitted.contains(*pair))
        .cloned()
        .collect();
    if !missing.is_empty() {
        rendered.push('\n');
        rendered.push_str(&render_lists(&missing, lists));
    }
    Ok(rendered)
}

type TableStarts = Vec<(usize, Option<Pair>)>;
type InlineLists = Vec<(std::ops::Range<usize>, Pair)>;
type RemovedLists = Vec<std::ops::Range<usize>>;

/// Locate real table headers through TOML spans, never through apparent headers
/// inside opaque multiline strings. A missing pair marks source owned elsewhere.
fn list_table_starts(
    held: &str,
    pairs: &[Pair],
    deferred: &[crate::snapshot::DeferredPolicy],
) -> Result<(TableStarts, InlineLists, RemovedLists), String> {
    type Fields = BTreeMap<toml::Spanned<String>, toml::Spanned<toml::Value>>;
    type Policies = BTreeMap<toml::Spanned<String>, toml::Spanned<Fields>>;
    let prefix = held_prefix(held)?.len();
    let body = &held[prefix..];
    let owners: BTreeMap<String, toml::Spanned<Policies>> =
        toml::from_str(body).map_err(|error| error.to_string())?;
    let mut starts = Vec::new();
    let mut inline = Vec::new();
    let mut removed = Vec::new();
    for (owner, policies) in owners {
        let span = policies.span();
        let inline_owner = body[span.clone()].starts_with('{');
        if body[span.clone()].starts_with('[') {
            starts.push((prefix + span.start, None));
        }
        for (policy_key, fields) in policies.into_inner() {
            let key_start = policy_key.span().start;
            let policy = policy_key.into_inner();
            let preserved = deferred
                .iter()
                .any(|row| row.owner == owner && row.policy == policy);
            let has_active_pair = pairs
                .iter()
                .any(|pair| pair.owner == owner && pair.policy == policy);
            let singleton = Pair::singleton(owner.clone(), policy.clone());
            let span = fields.span();
            let header = body[span.clone()].starts_with('[');
            let inline_policy = body[span.clone()].starts_with('{');
            if header {
                let replace_header = !preserved && (pairs.contains(&singleton) || !has_active_pair);
                starts.push((prefix + span.start, replace_header.then_some(singleton)));
            } else if body[span.clone()].starts_with('{') && pairs.contains(&singleton) {
                inline.push((prefix + span.start..prefix + span.end, singleton));
            } else if body[span.clone()].starts_with('{') && !preserved && !has_active_pair {
                let span = removed_inline_entry(body, key_start..span.end, inline_owner);
                removed.push(prefix + span.start..prefix + span.end);
                continue;
            }
            for (family_key, value) in fields.into_inner() {
                let key_start = family_key.span().start;
                let family = family_key.into_inner();
                let span = value.span();
                let pair = pairs.iter().find(|pair| {
                    pair.owner == owner
                        && pair.policy == policy
                        && (pair.family.as_ref() == Some(&family)
                            || (!header && pair.family.is_none()))
                });
                if (value.get_ref().is_table() || (!header && body[span.clone()].starts_with("[[")))
                    && body[span.clone()].starts_with('[')
                    && toml::from_str::<toml::Table>(&body[span.clone()]).is_ok()
                {
                    starts.push((
                        prefix + span.start,
                        (!preserved).then(|| {
                            pair.cloned().unwrap_or_else(|| Pair {
                                owner: owner.clone(),
                                policy: policy.clone(),
                                family: Some(family.clone()),
                            })
                        }),
                    ));
                } else if value.get_ref().is_table()
                    && body[span.clone()].starts_with('{')
                    && let Some(pair) = pair
                {
                    inline.push((prefix + span.start..prefix + span.end, pair.clone()));
                } else if value.get_ref().is_table()
                    && body[span.clone()].starts_with('{')
                    && !preserved
                    && (!header || has_active_pair)
                {
                    let span = removed_inline_entry(
                        body,
                        key_start..span.end,
                        inline_policy || inline_owner,
                    );
                    removed.push(prefix + span.start..prefix + span.end);
                } else if !header && !inline_policy && !preserved && !has_active_pair {
                    let span = removed_inline_entry(body, key_start..span.end, inline_owner);
                    removed.push(prefix + span.start..prefix + span.end);
                }
            }
        }
    }
    starts.sort_by_key(|(start, _)| *start);
    Ok((starts, inline, removed))
}

/// Include a separator inside an inline container, or the full dotted-key prefix.
fn removed_inline_entry(
    body: &str,
    mut span: std::ops::Range<usize>,
    inside_inline_container: bool,
) -> std::ops::Range<usize> {
    if inside_inline_container {
        let after = &body[span.end..];
        let trimmed = after.trim_start();
        if trimmed.starts_with(',') {
            span.end += after.len() - trimmed.len() + 1;
        } else {
            let before = body[..span.start].trim_end();
            if before.ends_with(',') {
                span.start = before.len() - 1;
            }
        }
    } else {
        // A dotted key owns its whole assignment, including the owner prefix.
        span.start = body[..span.start].rfind('\n').map_or(0, |at| at + 1);
    }
    span
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Identity, Pair, PathCount, Rows, allowances, path_counts, render_lists};
    use crate::pattern::BytePath;

    /// An absent maintenance route explains its unavailability without treating it as observed zero.
    ///
    /// An absent route is unavailable, explained, and does not fabricate zero.
    ///
    /// ´claim:control:missing-maintenance-route-is-incomplete´
    /// ´test:unit:missing-maintenance-route-is-incomplete´
    #[test]
    fn missing_maintenance_route_is_incomplete() {
        let mut report = None;
        let observation = super::observe(
            std::path::Path::new("."),
            &Pair::singleton("OWNER", "policy"),
            None,
            &mut report,
        );
        assert!(!observation.complete);
        assert!(!observation.failed);
        assert!(
            observation
                .explanations
                .iter()
                .any(|reason| reason.contains("no observation route"))
        );
    }

    /// The pair every fixture declares: project B's section-reference debt.
    fn pair() -> Pair {
        Pair::singleton("PROJECTB", "legacy.section-references")
    }

    /// A zero allowance ceiling is not a row the loader can read. The permissive reader drops it and names its fingerprint in the encoding anomaly.
    ///
    /// ´claim:control:a-zero-allowance-ceiling-drops-its-row´
    /// ´test:unit:a-zero-allowance-ceiling-drops-its-row´
    #[test]
    fn a_zero_allowance_ceiling_drops_its_row() {
        assert_bad_allowance_ceiling(0);
    }

    /// A negative allowance ceiling is dropped with an encoding anomaly that names its fingerprint.
    ///
    /// ´claim:control:a-negative-allowance-ceiling-drops-its-row´
    /// ´test:unit:a-negative-allowance-ceiling-drops-its-row´
    #[test]
    fn a_negative_allowance_ceiling_drops_its_row() {
        assert_bad_allowance_ceiling(-1);
    }

    /// An unsupported allowance remains readable while its diagnostic gives
    /// the authored repair or explains the absent roster producer.
    ///
    /// ´claim:control:unsupported-fingerprint-rows-retain-diagnostics´
    /// ´test:unit:unsupported-fingerprint-rows-keep-their-repair-diagnostics´
    #[test]
    fn unsupported_fingerprint_rows_keep_their_repair_diagnostics() {
        let fingerprint = format!("sha256:{}", "a".repeat(64));
        for (policy, repair) in [
            (
                "projection.test-indexes-current",
                "project --root ROOT --write",
            ),
            (
                "projection.test-matrices-current",
                "project --root ROOT --write",
            ),
            (
                "projection.constant-pins-current",
                "project --root ROOT --write",
            ),
            (
                "assembly.publications-current",
                "assemble --root ROOT --write",
            ),
            (
                "owners.crate-names-conform",
                "does not emit roster findings",
            ),
        ] {
            let pair = Pair::singleton("PROJECTA", policy);
            let row = crate::surface::AllowanceRow {
                fingerprint: fingerprint.clone(),
                subject: None,
                maximum: 1,
            };
            let mut anomalies = Vec::new();
            let mut dropped = Vec::new();
            let parsed = allowances(&pair, &[row], false, &mut anomalies, &mut dropped);
            assert_eq!(parsed.len(), 1, "{policy}");
            assert!(dropped.is_empty(), "{policy}");
            assert_eq!(anomalies[0].code, "unrecognized_fingerprint", "{policy}");
            assert!(
                anomalies[0].message.contains(repair),
                "{policy}: {anomalies:?}"
            );
        }
    }

    /// Recognition names every admitting fingerprint policy and excludes
    /// freshness and roster policies despite their shared list codec.
    ///
    /// ´claim:control:fingerprint-observation-is-limited-to-admissible-policies´
    /// ´test:unit:fingerprint-observation-is-limited-to-admissible-policies´
    #[test]
    fn fingerprint_observation_is_limited_to_admissible_policies() {
        for policy in [
            "labels.mints-well-formed",
            "labels.mints-kind-conform",
            "labels.mints-unique",
            "labels.heads-conform",
            "labels.citations-local-resolve",
            "labels.citations-imported-resolve",
            "labels.citations-import-form",
            "labels.citations-layer-conform",
            "labels.generated-regions-conform",
            "labels.outlines-conform",
            "profile.tests-conform",
            "profile.todos-conform",
            "profile.legacy-conform",
            "profile.claims-conform",
            "profile.constants-conform",
            "owners.reach-conform",
        ] {
            assert!(super::recognizes_fingerprints(policy), "{policy}");
        }
        for policy in [
            "projection.test-indexes-current",
            "projection.test-matrices-current",
            "projection.constant-pins-current",
            "assembly.publications-current",
            "owners.crate-names-conform",
        ] {
            assert!(!super::recognizes_fingerprints(policy), "{policy}");
        }
    }

    /// A non-positive allowance ceiling names the fingerprint row it rejects in its anomaly.
    ///
    /// ´claim:control:a-noncanonical-allowance-ceiling-names-its-row´
    /// ´test:unit:a-noncanonical-allowance-ceiling-names-its-row´
    #[test]
    fn a_noncanonical_allowance_ceiling_names_its_row() {
        let pair = pair();
        let fingerprint = format!("sha256:{}", "a".repeat(64));
        let row = crate::surface::AllowanceRow {
            fingerprint: fingerprint.clone(),
            subject: None,
            maximum: 0,
        };
        let mut anomalies = Vec::new();
        let mut dropped = Vec::new();

        allowances(&pair, &[row], true, &mut anomalies, &mut dropped);

        assert_eq!(anomalies.len(), 1);
        assert_eq!(anomalies[0].code, "noncanonical_encoding");
        assert_eq!(
            anomalies[0].message,
            format!("{pair}: {fingerprint}: a ceiling is a positive integer")
        );
        assert_eq!(
            anomalies[0].identity,
            Some(Identity::Fingerprint { fingerprint })
        );
    }

    /// Verify one non-positive allowance ceiling against the permissive reader.
    fn assert_bad_allowance_ceiling(maximum: i64) {
        let pair = pair();
        let fingerprint = format!("sha256:{}", "a".repeat(64));
        let row = crate::surface::AllowanceRow {
            fingerprint: fingerprint.clone(),
            subject: None,
            maximum,
        };
        let mut anomalies = Vec::new();
        let mut dropped = Vec::new();

        let decoded = allowances(&pair, &[row], true, &mut anomalies, &mut dropped);

        assert_eq!(decoded, Vec::new());
        assert_eq!(dropped, [format!("{pair}: {fingerprint}")]);
        assert_eq!(anomalies.len(), 1);
        assert_eq!(anomalies[0].code, "noncanonical_encoding");
        assert_eq!(
            anomalies[0].message,
            format!("{pair}: {fingerprint}: a ceiling is a positive integer")
        );
    }

    /// A zero path-count ceiling is not a row the loader can read. The permissive reader drops it and names its reversible path in the encoding anomaly.
    ///
    /// ´claim:control:a-zero-path-count-ceiling-drops-its-row´
    /// ´test:unit:a-zero-path-count-ceiling-drops-its-row´
    #[test]
    fn a_zero_path_count_ceiling_drops_its_row() {
        assert_bad_path_count_ceiling(0);
    }

    /// A negative path-count ceiling is dropped with an encoding anomaly that names its reversible path.
    ///
    /// ´claim:control:a-negative-path-count-ceiling-drops-its-row´
    /// ´test:unit:a-negative-path-count-ceiling-drops-its-row´
    #[test]
    fn a_negative_path_count_ceiling_drops_its_row() {
        assert_bad_path_count_ceiling(-1);
    }

    /// Verify one non-positive path-count ceiling against the permissive reader.
    fn assert_bad_path_count_ceiling(maximum: i64) {
        let pair = Pair::singleton("PROJECTA", "legacy.section-references-repository");
        let path = "packages/project-b/docs/note.md";
        let row = crate::surface::PathCountRow {
            path: String::from(path),
            maximum,
            kept: None,
        };
        let mut anomalies = Vec::new();
        let mut dropped = Vec::new();

        let decoded = path_counts(
            &pair,
            "legacy.section-references-repository",
            &[row],
            &[],
            &mut anomalies,
            &mut dropped,
        );

        assert_eq!(decoded, Vec::new());
        assert_eq!(dropped, [format!("{pair}: {path}")]);
        assert_eq!(anomalies.len(), 1);
        assert_eq!(anomalies[0].code, "noncanonical_encoding");
        assert_eq!(
            anomalies[0].message,
            format!("{pair}: {path}: a ceiling is a positive integer")
        );
    }

    /// An empty kept reason cannot settle a ratchet row. The reader names the
    /// encoding defect and drops the row before it can enter the register.
    ///
    /// ´claim:control:an-empty-kept-reason-drops-its-row´
    /// ´test:unit:an-empty-kept-reason-drops-its-row´
    #[test]
    fn an_empty_kept_reason_drops_its_row() {
        assert_bad_kept_reason("");
    }

    /// A reason containing only whitespace cannot settle a ratchet row. It
    /// raises the same encoding defect as an empty reason and drops the row.
    ///
    /// ´claim:control:a-whitespace-only-kept-reason-drops-its-row´
    /// ´test:unit:a-whitespace-only-kept-reason-drops-its-row´
    #[test]
    fn a_whitespace_only_kept_reason_drops_its_row() {
        assert_bad_kept_reason(" \t ");
    }

    /// Verify one invalid kept reason against the permissive row reader.
    fn assert_bad_kept_reason(reason: &str) {
        let row = crate::surface::PathCountRow {
            path: String::from("packages/project-b/docs/note.md"),
            maximum: 1,
            kept: Some(reason.to_owned()),
        };
        let mut anomalies = Vec::new();
        let mut dropped = Vec::new();

        let decoded = path_counts(
            &Pair::singleton("PROJECTA", "legacy.section-references-repository"),
            "legacy.section-references-repository",
            &[row],
            &[],
            &mut anomalies,
            &mut dropped,
        );

        assert_eq!(decoded, Vec::new());
        assert_eq!(dropped.len(), 1);
        assert_eq!(anomalies.len(), 1);
        assert_eq!(anomalies[0].code, "noncanonical_encoding");
        assert!(anomalies[0].message.contains("a kept reason is non-empty"));
        assert!(
            anomalies[0]
                .message
                .contains("packages/project-b/docs/note.md")
        );
    }

    /// A pair the corpus declares once renders exactly as it always did: two key
    /// components and no third. The family component is what an instanced pair
    /// gains, not a spelling every pair now carries, so a declaration holding no
    /// instanced pair crosses a rewrite byte for byte.
    ///
    /// ´claim:control:a-family-less-pair-renders-as-it-always-did´
    /// ´test:unit:a-family-less-pair-renders-as-it-always-did´
    #[test]
    fn a_family_less_pair_renders_as_it_always_did() {
        let singleton = pair();

        assert_eq!(singleton.family, None, "the fixture pair carries no family");

        let mut lists = BTreeMap::new();
        lists.insert(
            singleton.clone(),
            Rows::PathCounts(vec![PathCount {
                path: BytePath::decode("packages/project-b/docs/note.md").expect("a path"),
                maximum: 1,
                kept: None,
            }]),
        );

        assert_eq!(
            render_lists(std::slice::from_ref(&singleton), &lists),
            "[PROJECTB.\"legacy.section-references\"]\npath_counts = [\n  \
             { path = \"packages/project-b/docs/note.md\", maximum = 1 },\n]\n"
        );
    }
}
