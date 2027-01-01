// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! The declared configuration snapshot: five files read as one, or not at all.
//!
//! The five declarations are one snapshot rather than five settings. Every
//! command reads them before it does anything else, requires exactly those
//! filenames, parses all five, cross-validates them against each other, and only
//! then runs a policy. There is no partial load and no per-file default: a
//! command that cannot read its own configuration has no standing to say anything
//! about the corpus (´rule:lintcontracts:snapshot´).
//!
//! Two questions are asked in order, and they get different answers. The first is
//! whether the snapshot is a snapshot at all — whether it parses, whether every
//! name it uses is a name this binary knows, whether no row is written twice, and
//! whether every activated pair has exactly one list in the codec its policy
//! selects, and whether every prerequisite whose owner the declaration fixes is
//! activated. A snapshot that fails any of those is a *refused precondition*:
//! the command exits with the shared failure class, stdout stays empty, no policy
//! runs and no writing mode changes a byte. The second question is whether the
//! snapshot is coherent as a description of this repository, and that one is
//! judged rather than refused — the answers are ordinary findings of failing
//! severity (´rule:lintcontracts:verdicts´). This module owns
//! the first question entire; the second is the partition verifier's and the
//! cited-owner dependency validator's.
//!
//! Absence refuses the precondition. Without the shape declaration, neither
//! the repository universe nor the global-ignore relation can be resolved, so
//! no command may reconstruct a corpus from compiled declarations.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`declaration_entry_errors_and_unknown_names_are_stable`] |  | Entry and directory read errors retain their address while unknown names sort independently of iteration order. |
//! | [`a_non_text_exclusion_datum_is_refused_as_a_pattern`] | snapshot | A non-text exclusion datum is refused as a pattern at its owner key. |
//! | [`a_defective_exclusion_pattern_is_refused_with_its_defect`] | snapshot | A defective exclusion pattern reports its source and parser defect at its owner key. |
//!
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::areas::{self, Place};
use crate::assembly::Publication;
use crate::burn::{
    BurnDocumentDefect, BurnSourceKind, Exclusion, ExternalBurn, Surface as BurnSurface,
    decode_external_values,
};
use crate::catalogue::{
    Codec, PUBLIC_PACK_BURN_POLICY, Scope, catalogued, is_declared_name, is_policy_identifier,
    program_of, spans_corpus,
};
use crate::declaration::{
    AbnfPattern, Declaration, OwnerDatum, OwnerDeclaration, PatternRow, RefusedEntry, Selection,
    SetEntry, TomlSegment,
};
use crate::finding::Location;
use crate::interchange::{
    Parameters as InterchangeParameters, Section as InterchangeSection,
    SectionRow as InterchangeRow, declared_defects_from_parsed,
};
use crate::label::Prefix;
use crate::names::{Encoding, NamesParameters};
use crate::pattern::{BytePath, PathDefect};
use crate::program::{LiteralSet, MarkNumbered, PrefixNumbers};
use crate::reference::{
    Parameters as ReferenceParameters, Section as ReferenceSection, SectionRow as ReferenceRow,
};
use crate::registry::KindRegistry;
use crate::roster::{OwnerNames, UnbuiltMember};
use crate::spdx::{
    HALVES, Half, HalfSection, Parameters, Section, SectionRow, is_copyright_text,
    is_licence_expression,
};
use crate::surface::{DocumentDefect, SurfaceAst};
use crate::universe::{CorpusShape, decode_shape_table};

/// The policy whose parameters the fifth file carries.
const SPDX_POLICY: &str = "spdx.headers-conform";

/// The policy whose parameters the sixth file carries.
const INTERCHANGE_POLICY: &str = "interchange.envelope-conform";

/// The policy whose optional document declares owner path-name encodings.
const NAMES_POLICY: &str = "paths.names-well-formed";

/// The policy whose parameters the seventh file carries.
const REFERENCES_POLICY: &str = "references.file-paths-absent";

/// The allocated namespace of the external-value burn policy document.
pub const PUBLIC_PACK_BURN_NAMESPACE: &str = "class.linter.policy.public-pack.values-absent";

/// The directory the declared surface stands in, relative to the repository root.
pub const DIRECTORY: &str = ".linter";

/// The owner file: owner identity, the partition, the exclusion set and the may-cite relation.
pub const OWNERS_FILE: &str = "owners.toml";

/// The environment relation file.
pub const ENVIRONMENTS_FILE: &str = "environments.toml";

/// The owner-and-policy activation file.
pub const POLICIES_FILE: &str = "policies.toml";

/// The file carrying the list at each activated pair.
pub const LISTS_FILE: &str = "lists.toml";

/// The allocated namespace of the SPDX policy's instance document.
///
/// The document is found by the identity it stamps rather than by the name it
/// happens to stand under, because a namespace is a document's whole identity
/// under the ratified grammar and a filename is only where it was put
/// (´rule:lintcontracts:declarations´).
pub const SPDX_NAMESPACE: &str = "class.linter.policy.spdx";

/// The allocated namespace of the interchange policy's instance document.
pub const INTERCHANGE_NAMESPACE: &str = "class.linter.policy.interchange";

/// The allocated namespace of the path-name policy's optional instance document.
pub const PATHS_NAMESPACE: &str = "class.linter.policy.paths";

/// The allocated namespace of the file-path policy's instance document.
pub const PATH_LINKING_NAMESPACE: &str = "class.linter.policy.references.path-linking";

/// The allocated namespace of the publication policy's instance document.
pub const ASSEMBLY_PUBLICATIONS_NAMESPACE: &str = "class.linter.policy.assembly-publications";

/// The allocated namespace of the owner-name policy's instance document.
pub const OWNER_NAMES_NAMESPACE: &str = "class.linter.policy.owner.names";

/// The allocated namespace of the scenario policy's instance document.
pub const SCENARIOS_NAMESPACE: &str = "class.linter.policy.references.scenarios";

/// The allocated namespace of the division policy's instance document.
pub const DIVISIONS_NAMESPACE: &str = "class.linter.policy.references.divisions";

/// The allocated namespace of the prefix-number policy's instance document.
pub const PREFIX_NUMBERS_NAMESPACE: &str = "class.linter.policy.references.prefix-numbers";

/// The run every instance document's allocated namespace opens with.
///
/// What follows it is the domain the document declares, which is a policy
/// identifier wherever a policy has a document of its own. A census asking where
/// it walks therefore asks for its own policy by name and no compiled table of
/// filenames stands between the question and the answer
/// (´rule:lintcontracts:declarations´).
pub const POLICY_NAMESPACE: &str = "class.linter.policy.";

/// The format namespace of the owner-indexed lists document.
const LISTS_NAMESPACE: &str = "class.linter.lists";

/// The datum a policy's document writes its prose surface under.
const PROSE_DATUM: &str = "prose";

/// The datum a policy's document writes its code surface under.
const CODE_DATUM: &str = "code";

/// The whole-file surface the external-value burn policy scans.
const BURN_SURFACE_DATUM: &str = "surface";

/// The repository-relative external-value document named by the burn policy.
const BURN_VALUES_DATUM: &str = "values";

/// The policy-local prefix relation removed only from this burn family.
const BURN_EXCLUDE_DATUM: &str = "exclude";

/// The set type the SPDX document's identifier half stands over.
const IDENTIFIER_SET: &str = "identifier";

/// The set type the SPDX document's copyright half stands over.
const COPYRIGHT_SET: &str = "copyright";

/// The set type the interchange document's owner sections stand over.
const INTERCHANGE_SET: &str = "interchange-documents";

/// The set type the file-path document's owner sections stand over.
const PATH_LINKING_SET: &str = "path-references";

/// The set type the scenario document's marked ordinals stand in.
const NUMBERED_MARKS_SET: &str = "numbered-marks";

/// The set type the division document's verbatim sentences stand in.
const LITERALS_SET: &str = "literals";

/// The set type the prefix-number document's schemes stand in.
const PREFIX_NUMBERS_SET: &str = "prefix-numbers";

/// The set type the owner-name document's stripped prefixes stand in.
const NAME_PREFIX_IGNORE_SET: &str = "name-prefix-ignore";

/// The datum naming a registered crate the workspace does not yet build.
const CRATE_NAME_DATUM: &str = "crate-name";

/// The datum naming the directory an unbuilt registered crate's prose stands under.
const PACKAGE_DIRECTORY_DATUM: &str = "package-directory";

/// The file carrying the corpus universe answer and the global-ignore relation.
///
/// The loader reads it and is grounded below both declarations it supplies: the
/// directory is read physically and byte for byte, never consulting git and never
/// applying the ignore relation, including while reading this file itself
/// (´rule:lintcontracts:isolation´).
pub const SHAPE_FILE: &str = "shape.toml";

/// The declarations a snapshot requires whatever a repository activates.
///
/// Five rather than seven. The three parameter documents this loader used to
/// require by name are found by their allocated namespaces instead, and the
/// shape document joins the core on the fixed core's own argument: a member the
/// set does not name is a refusal wherever it stands, and a conditional member
/// would buy two failure modes to save writing one small file
/// (´rule:lintcontracts:isolation´).
///
/// Required is not the same set as recognized. Membership is physical: a present
/// document whose name identifies a policy declaration joins this core rather
/// than refusing beside it (´rule:lintcontracts:snapshot´), which is what
/// lets a declared surface grow a parameter document without a compiled filename
/// list growing with it.
pub const FILES: [&str; 5] = [
    OWNERS_FILE,
    ENVIRONMENTS_FILE,
    POLICIES_FILE,
    LISTS_FILE,
    SHAPE_FILE,
];

/// The name every parameter document opens with.
const POLICY_PREFIX: &str = "policy-";

/// The carrier suffix the declared surface is written in.
const TOML_SUFFIX: &str = ".toml";

/// Whether a directory entry's name is a parameter document's.
///
/// The rule stands here rather than in each reader of the directory, because two
/// modules deciding separately what a policy declaration is called are two places
/// for the answer to drift.
#[must_use]
pub fn is_policy_document(name: &str) -> bool {
    name.strip_prefix(POLICY_PREFIX)
        .and_then(|rest| rest.strip_suffix(TOML_SUFFIX))
        .is_some_and(is_declared_name)
}

/// Whether a directory entry's name is a member of the declared surface at all.
///
/// Recognition is wider than requirement and narrower than anything: the required
/// core and any parameter document. An entry that is neither is a refusal wherever
/// it stands, so the directory remains a closed surface without being a closed
/// list of filenames.
#[must_use]
pub fn is_declared_member(name: &str) -> bool {
    FILES.contains(&name) || is_policy_document(name)
}

/// One owner-and-policy pair: the unit enforcement is declared at.
///
/// The policy half is the full declared key rather than the program identifier
/// alone. A program deployed once is named by its identifier and carries no
/// family; a program a corpus deploys several times is named by its identifier
/// and the family naming one deployment, and the two deployments are two pairs
/// that can neither satisfy nor pay for one another
/// (´rule:lintcontracts:burn-families´). What grows is the pair's
/// second component and never its arity.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
pub struct Pair {
    /// The owner the policy governs.
    pub owner: String,
    /// The program governing it, or the policy namespace naming its document.
    ///
    /// Which of the two it is, is decided by the entry beside it and never
    /// guessed at: a key naming a set entry is a key into an instance document,
    /// so its middle component is that document's namespace relative to the
    /// format prefix, and a key naming none is a program's own.
    pub policy: String,
    /// The set entry naming one deployment, where the key names one.
    ///
    /// Absent is the ordinary state and is written as nothing rather than as an
    /// empty entry, so a report of a program's own pair reads exactly as it
    /// always did and no consumer has to learn a second spelling of *no entry*.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
}

impl Pair {
    /// The pair a singleton program is activated at.
    #[must_use]
    pub fn singleton(owner: impl Into<String>, policy: impl Into<String>) -> Self {
        Self {
            owner: owner.into(),
            policy: policy.into(),
            family: None,
        }
    }
}

impl fmt::Display for Pair {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.family {
            Some(family) => write!(formatter, "{} : {} ({family})", self.owner, self.policy),
            None => write!(formatter, "{} : {}", self.owner, self.policy),
        }
    }
}

/// One partition row: the region it names, the owner that region answers to, and
/// the paths it reaches.
///
/// The name is the row's own and references nothing: the owner is already the
/// type-named reference, and what the name adds is the word a report says when
/// this row is the one at fault. Two rows of one owner were otherwise tellable
/// apart only by their patterns, which is a report asking its reader to read a
/// grammar.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct OwnerRow {
    /// The region the row claims.
    pub name: String,
    /// The owner the row heads.
    pub owner: String,
    /// The paths the row names.
    pub pattern: AbnfPattern,
}

impl fmt::Display for OwnerRow {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} : {} : {}",
            self.name, self.owner, self.pattern
        )
    }
}

/// One row of the declared may-cite relation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct ReachRow {
    /// The owner whose reach the row states.
    pub owner: String,
    /// The owner it reaches.
    pub target: String,
}

/// An unchanged upstream owner explicitly excluded from all label policies.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NonParticipatingOwner {
    /// Registered owner whose files remain in the partition and census.
    pub owner: String,
    /// Why this upstream tree does not participate in label policies.
    pub reason: String,
}

/// A nested corpus whose own snapshot accounts for its prose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NestedCorpus {
    /// The owner retaining these paths in the enclosing corpus.
    pub owner: String,
    /// The normalized repository-relative directory of the nested corpus.
    pub root: String,
    /// Why this corpus is checked independently.
    pub reason: String,
}

/// One row of the declared environment relation.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct EnvironmentRow {
    /// The environment name a head is written with.
    pub environment: String,
    /// The kind token its mint carries.
    pub kind: String,
}

/// One tolerated violation identified by its readable subject.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Allowance {
    /// The readable identity of the row.
    #[serde(flatten)]
    pub subject: crate::finding::AllowanceSubject,
    /// How many occurrences of it are tolerated.
    pub maximum: u64,
}

/// One tolerated file, with the ceiling every occurrence in it counts against.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct PathCount {
    /// The file the row names.
    pub path: BytePath,
    /// How many occurrences in it are tolerated.
    pub maximum: u64,
    /// Why its registered occurrences are kept, when declared.
    pub kept: Option<String>,
}

/// The rows carried at one pair, in the codec its policy selects.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum Rows {
    /// The typed allowance codec's rows.
    Allowances(Vec<Allowance>),
    /// The legacy path-count codec's rows.
    PathCounts(Vec<PathCount>),
    /// The path-set codec's rows, each a bare path.
    Paths(Vec<BytePath>),
}

impl Rows {
    /// The codec these rows are written in.
    #[must_use]
    pub const fn codec(&self) -> Codec {
        match self {
            Self::Allowances(_) => Codec::Fingerprint,
            Self::PathCounts(_) => Codec::PathCount,
            Self::Paths(_) => Codec::PathSet,
        }
    }

    /// How many rows the list carries.
    #[must_use]
    pub const fn len(&self) -> usize {
        match self {
            Self::Allowances(rows) => rows.len(),
            Self::PathCounts(rows) => rows.len(),
            Self::Paths(rows) => rows.len(),
        }
    }

    /// Whether the list is retained and empty, which is a live statement that nothing is tolerated.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// The declared-snapshot reading selected by the command contract.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum SnapshotMode {
    /// Read every repository-local instance document exactly as declared.
    #[default]
    Normal,
    /// Permit an absent repository burn document and read the supplied
    /// outside-tree verifier input in its place.
    PublicPack {
        /// The read-only burn-value document outside the extracted tree.
        burn_input: Option<PathBuf>,
    },
}

impl SnapshotMode {
    /// Construct public-pack mode with the optional outside-tree verifier input.
    #[must_use]
    pub const fn public_pack(burn_input: Option<PathBuf>) -> Self {
        Self::PublicPack { burn_input }
    }

    /// Whether the snapshot is being read as an extracted public pack.
    #[must_use]
    pub const fn is_public_pack(&self) -> bool {
        matches!(self, Self::PublicPack { .. })
    }

    /// The outside-tree verifier input, where public-pack mode supplied one.
    #[must_use]
    pub fn burn_input(&self) -> Option<&Path> {
        match self {
            Self::Normal => None,
            Self::PublicPack { burn_input } => burn_input.as_deref(),
        }
    }
}

/// Why a snapshot is refused rather than judged.
///
/// Every variant is a defect of the snapshot as a snapshot, which is the class
/// that exits with the shared failure code and an empty stdout. A defect in how
/// the snapshot describes the repository is not here — that is a finding.
/// File fields hold member names relative to `.linter`; `file()` adds that
/// directory for the printed address. `Unreadable` may name `.linter` itself.
/// Command-line inputs retain their spelling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "refusal", rename_all = "snake_case")]
pub enum Refusal {
    /// A nested corpus keeps its own defects and its root relative to its parent.
    Nested {
        /// The one-based nested row.
        row: usize,
        /// The owner named by that row.
        owner: String,
        /// The child root relative to its parent.
        root: String,
        /// Defects reported by the child.
        refusals: Vec<Self>,
    },
    /// The caller's selected root does not exist.
    MissingRoot {
        /// The root as supplied.
        root: PathBuf,
    },
    /// The selected directory has no declaration directory.
    MissingDirectory {
        /// The requested directory, without canonicalization.
        root: PathBuf,
    },
    /// One required declaration file does not stand.
    MissingFile {
        /// The file that is not there.
        file: &'static str,
    },
    /// The declaration directory carries an entry that is none of the declared files.
    UnknownMember {
        /// The entry's name, in the reversible byte display.
        name: String,
    },
    /// A declared file could not be read.
    Unreadable {
        /// The file that could not be read.
        file: String,
        /// What the filesystem said.
        error: String,
    },
    /// The authored unpublished-label register, or its path declaration, is defective.
    Register {
        /// Full root-relative address of the authored file to edit.
        address: String,
        /// The register or path defect.
        message: String,
    },
    /// A declared file is not well-formed, which includes carrying a key the schema does not have.
    Malformed {
        /// The file that is not well-formed.
        file: &'static str,
        /// What the parser said.
        message: String,
    },
    /// A declared file carries a key the surface retired, reported with what replaced it.
    ///
    /// The key stands here rather than among the unknown ones because a reader who
    /// wrote it was not guessing: they were writing a spelling that was lawful
    /// before the ruling, and what they are owed is the sentence saying where that
    /// declaration lives now.
    Retired {
        /// The file the retired key stands in.
        file: &'static str,
        /// The row relation, if the retired spelling belongs to rows.
        relation: Option<&'static str>,
        /// The table containing the rows, if any.
        pair: Option<Pair>,
        /// One-based row ordinals sharing one repair.
        rows: Vec<usize>,
        /// The key as a retiring document spells it.
        key: &'static str,
        /// What carries the declaration under the ruling.
        replacement: String,
    },
    /// A declared file's envelope is absent or defective, so the file has made no claim to read.
    ///
    /// The envelope of a declared file is read before that file's content, and a
    /// defect refuses in the class a lexical error already occupies. A file whose
    /// envelope is malformed has not made a claim the loader can misread; it has
    /// made no claim, and there is nothing for satisfaction to hold of.
    Envelope {
        /// The declared member whose envelope failed.
        file: String,
        /// The precise envelope defect.
        message: String,
    },
    /// A row names an owner the owner list does not register.
    UnknownOwner {
        /// The file the row stands in.
        file: String,
        /// The owner the row named.
        owner: String,
    },
    /// A registered owner identifier is not a well-formed citation prefix.
    MalformedOwner {
        /// The identifier as it stood.
        owner: String,
    },
    /// The local registry cannot publish this prefix.
    MalformedExportPrefix {
        /// The prefix from the owner declaration.
        prefix: String,
    },
    /// An imported owner also claims a partition of this tree.
    ImportedPartition {
        /// The imported effective owner names, comma-separated for a roster.
        owner: String,
    },
    /// An imported prefix is also derived from a package in this workspace.
    ImportedPackage {
        /// The imported owner prefix.
        owner: String,
        /// The colliding local package.
        package: String,
        /// Whether the fallback derivation was used.
        without_naming: bool,
    },
    /// A published registry cannot be admitted.
    ImportedRegistry {
        /// The asserted or effective owner, empty when a new-form row has none yet.
        owner: String,
        /// The declared repository-relative path.
        registry: String,
        /// Why the registry was refused.
        problem: String,
    },
    /// Imported used kinds have disjoint local environment names.
    ImportedKind { registry: String, problem: String },
    /// A may-cite row states the reach every owner has to itself.
    ///
    /// Self-citation is structural rather than declared: an owner reaches its own
    /// corpus because it is that corpus, and no declaration could withhold the
    /// reach or grant it. A row spelling it is therefore not a permission but a
    /// restatement, and the surface refuses a restatement rather than carrying it
    /// — a reader meeting one would reasonably conclude that the reach depends on
    /// the row, and deleting the row would then look like a change of policy
    /// instead of the no-op it is.
    SelfReach {
        /// The owner the row names on both sides.
        owner: String,
    },
    /// A may-cite row restates universal reach to the crate-bearing root.
    StructuralRootReach {
        /// The owner stating the redundant row.
        owner: String,
        /// The crate-bearing root reached structurally.
        root: String,
    },
    /// A row states no name for the region it claims.
    NamelessRow {
        /// The file the row stands in.
        file: &'static str,
        /// The relation the row stands in.
        relation: &'static str,
        /// The row as it stood, by the declarations it did carry.
        row: String,
    },
    /// A row's name is outside the declared-name grammar.
    MalformedRowName {
        /// The file the row stands in.
        file: &'static str,
        /// The relation the row stands in.
        relation: &'static str,
        /// The name as it stood.
        name: String,
    },
    /// A set entry's text is outside the grammar its half holds a text to.
    MalformedText {
        /// The policy document containing this set.
        file: String,
        /// The half the set belongs to.
        half: &'static str,
        /// The name the entry stands under.
        name: String,
        /// The text as it stood.
        text: String,
    },
    /// An activation and the corresponding document section must stand together.
    Unpaired {
        /// The policy document, or policies.toml when no document declares the namespace.
        file: String,
        /// Owner of the activation or section.
        owner: String,
        /// Activated policy.
        policy: &'static str,
        /// Namespace expected of the policy document.
        namespace: &'static str,
        /// Which side exists.
        found: &'static str,
    },
    /// The burn-value document selected by the snapshot does not stand.
    MissingBurnDocument {
        /// The path that was selected.
        path: String,
    },
    /// The burn-value document selected by the snapshot could not be read.
    UnreadableBurnDocument {
        /// The path that was selected.
        path: String,
        /// What the filesystem said.
        error: String,
    },
    /// The burn-value document or its declared repository path is malformed.
    MalformedBurnDocument {
        /// The path or path declaration at fault.
        path: String,
        /// What the decoder said.
        message: String,
    },
    /// The burn-value document carries zero entries and would make the check vacuous.
    EmptyBurnDocument {
        /// The path that was selected.
        path: String,
    },
    /// Public-pack mode was given a verifier input that resolves inside the tree.
    BurnInputInsideTree {
        /// The outside-tree path as the caller supplied it.
        path: String,
    },
    /// A row names a policy this binary does not carry.
    UnknownPolicy {
        /// The file the row stands in.
        file: &'static str,
        /// The policy the row named.
        policy: String,
    },
    /// An activated policy lacks a prerequisite whose owner the declaration fixes.
    ///
    /// Cited-owner prerequisites are not in this class because the declaration
    /// does not name which owners the corpus actually cites. Same-owner and
    /// fixed-owner prerequisites are complete declaration facts, so letting the
    /// command run without either would run a policy from a question its owner
    /// did not fully declare.
    MissingPolicyDependency {
        /// The activated pair that requires another.
        requiring: Pair,
        /// How the prerequisite owner was obtained.
        scope: Scope,
        /// The pair the declaration omitted.
        required: Pair,
    },
    /// A policy identifier is outside the identifier grammar.
    MalformedPolicy {
        /// The identifier as it stood.
        file: &'static str,
        /// The identifier as it stood.
        policy: String,
    },
    /// A pattern is one the engine will not compile.
    MalformedPattern {
        /// The file the pattern stands in.
        file: &'static str,
        /// The pattern as it stood.
        pattern: String,
        /// What the engine said when it declined it.
        message: String,
    },
    /// An instance document said something its grammar does not admit.
    Declaration {
        /// The document the defect stands in, as the directory names it.
        document: String,
        /// The decoder's own account of the defect.
        message: String,
    },
    /// Two instance documents stamp one namespace, so neither is that identity.
    DuplicateNamespace {
        /// The namespace both claimed.
        namespace: String,
        /// The first file claiming it.
        first: String,
        /// The second file claiming it.
        second: String,
    },
    /// An owner answered a selection question with the other selection shape.
    MalformedSelection {
        /// The document the section stands in.
        file: String,
        /// The owner whose section it is.
        owner: String,
        /// The set type the section stands over.
        set: String,
    },
    /// A declared path display does not decode canonically.
    MalformedPath {
        /// The table containing the path.
        pair: Pair,
        /// The display as it stood.
        path: String,
        /// Why it does not decode.
        defect: PathDefect,
    },
    /// An environment name is empty or carries edge whitespace.
    MalformedEnvironment {
        /// The name as it stood.
        environment: String,
    },
    /// A kind token is outside the label grammar's kind production.
    MalformedKind {
        /// The token as it stood.
        kind: String,
    },
    /// A ceiling is not a positive integer, so the row tolerates nothing and says so at length.
    NonPositiveMaximum {
        /// The row the ceiling stands in.
        row: String,
    },
    /// A row stands twice, which adds nothing and hides which of the two a reader is looking at.
    DuplicateRow {
        /// The file the row stands in.
        file: &'static str,
        /// The row as it stood.
        row: String,
    },
    /// An activated pair carries no list.
    UnpairedPolicy {
        /// The pair with no list.
        pair: Pair,
    },
    /// A list stands at a pair nothing activates.
    OrphanList {
        /// The pair the list stands at.
        pair: Pair,
    },
    /// A list is written in a codec its policy does not select.
    WrongCodec {
        /// The pair the list stands at.
        pair: Pair,
        /// The codec the policy selects.
        expected: Codec,
        /// The field the table actually carried.
        found: String,
    },
    /// A path-count row names a file the inclusion relation does not attribute to the table's owner.
    OwnerPathMismatch {
        /// The pair the row stands at.
        pair: Pair,
        /// The path the row named.
        path: String,
    },
}

const PREFIX_HELP: &str = "Use LIB2-DOCS as a model. Start each hyphen-separated segment with an uppercase ASCII letter, then use uppercase ASCII letters or digits.";

impl Refusal {
    /// Each reported defect with the root containing it.
    #[must_use]
    pub fn leaves(&self) -> Vec<(String, &Self)> {
        self.map_leaves(|root, _, refusal| (root.to_owned(), refusal))
    }

    /// The file and message of each defect, with its declaring corpus.
    #[must_use]
    pub fn diagnostics(&self) -> Vec<(Option<String>, String, crate::Repair)> {
        self.map_leaves(|root, parent, refusal| {
            let repair = refusal.repair_under(root, parent);
            (
                refusal.address(root),
                repair.render(refusal.diagnosis_under(root)),
                repair,
            )
        })
    }

    fn map_leaves<'a, T>(&'a self, map: impl Fn(&str, &str, &'a Self) -> T) -> Vec<T> {
        fn collect<'a, T>(
            refusal: &'a Refusal,
            root: &str,
            parent: &str,
            map: &impl Fn(&str, &str, &'a Refusal) -> T,
            leaves: &mut Vec<T>,
        ) {
            if let Refusal::Nested {
                root: child,
                refusals,
                ..
            } = refusal
            {
                let next = if root.is_empty() {
                    child.clone()
                } else {
                    format!("{root}/{child}")
                };
                for refusal in refusals {
                    collect(refusal, &next, root, map, leaves);
                }
            } else {
                leaves.push(map(root, parent, refusal));
            }
        }
        let mut leaves = Vec::new();
        collect(self, "", "", &map, &mut leaves);
        leaves
    }

    /// The full address of this defect under the selected root.
    #[must_use]
    pub fn address(&self, root: &str) -> Option<String> {
        if !root.is_empty() && matches!(self, Self::MissingRoot { .. }) {
            return Some(root.to_owned());
        }
        self.file().map(|file| {
            if root.is_empty() {
                file
            } else {
                format!("{root}/{file}")
            }
        })
    }

    /// Render this defect at its nested root.
    #[must_use]
    pub fn render_at(&self, root: &str) -> String {
        if root.is_empty() {
            self.render_under(root, "")
        } else {
            self.local_repair().render(self.diagnosis_under(root))
        }
    }

    fn render_under(&self, root: &str, parent: &str) -> String {
        self.repair_under(root, parent)
            .render(self.diagnosis_under(root))
    }

    /// The edit available for this configuration defect at the selected root.
    #[must_use]
    pub fn repair(&self) -> crate::Repair {
        self.repair_under("", "")
    }

    fn repair_under(&self, root: &str, parent: &str) -> crate::Repair {
        if !root.is_empty()
            && matches!(
                self,
                Self::MissingRoot { .. } | Self::MissingDirectory { .. }
            )
        {
            let owners = Path::new(parent).join(DIRECTORY).join(OWNERS_FILE);
            return crate::Repair::edit(format!(
                "Restore .linter from Git, or remove the nested row from {}.",
                owners.display()
            ));
        }
        self.local_repair()
    }

    fn missing_list_repair(pair: &Pair) -> crate::Repair {
        catalogued(&pair.policy).map_or_else(
            || crate::Repair::edit("Add the missing list in .linter/lists.toml."),
            |policy| {
                crate::Repair::edit(format!(
                    "In .linter/lists.toml add [{}.{:?}{}] followed on the next line by {} = [].",
                    pair.owner,
                    pair.policy,
                    pair.family
                        .as_ref()
                        .map_or_else(String::new, |family| format!(".{family:?}")),
                    policy.codec.field()
                ))
            },
        )
    }

    fn local_repair(&self) -> crate::Repair {
        match self {
            Self::Retired { .. }
            | Self::UnknownPolicy { .. }
            | Self::Unpaired { .. }
            | Self::BurnInputInsideTree { .. }
            | Self::NonPositiveMaximum { .. } => crate::Repair::embedded(),
            Self::MissingRoot { .. } => {
                crate::Repair::edit("Pass --root with an existing repository directory.")
            }
            Self::MissingDirectory { .. } => crate::Repair::edit(
                "Run where .linter stands, or name that directory with --root. For a new project, see superloop-lint check --help.",
            ),
            Self::MissingFile { .. } => crate::Repair::edit("Create or restore this file."),
            Self::UnknownMember { .. } => crate::Repair::edit(
                "Rename it if it is a misspelt declaration. Otherwise move it out of .linter.",
            ),
            Self::Unreadable { file, .. }
                if Path::new(file)
                    .extension()
                    .is_some_and(|suffix| suffix.eq_ignore_ascii_case("toml")) =>
            {
                crate::Repair::edit(
                    "This must be readable UTF-8 text. Fix the reported cause and retry.",
                )
            }
            Self::Unreadable { .. }
            | Self::Nested { .. }
            | Self::Register { .. }
            | Self::Malformed { .. }
            | Self::Envelope { .. }
            | Self::ImportedPackage { .. }
            | Self::ImportedRegistry { .. }
            | Self::ImportedKind { .. }
            | Self::MalformedText { .. }
            | Self::MalformedBurnDocument { .. }
            | Self::MalformedPattern { .. }
            | Self::Declaration { .. }
            | Self::MalformedPath { .. }
            | Self::DuplicateRow { .. } => crate::Repair::None,
            Self::UnknownOwner { .. } => {
                crate::Repair::edit("Use an owner registered in .linter/owners.toml.")
            }
            Self::MalformedOwner { .. } | Self::MalformedExportPrefix { .. } => {
                crate::Repair::edit(PREFIX_HELP)
            }
            Self::ImportedPartition { .. } => {
                crate::Repair::edit("Assign local files to a local owner.")
            }
            Self::SelfReach { .. } => crate::Repair::edit("Remove this self-edge."),
            Self::StructuralRootReach { .. } => {
                crate::Repair::edit("Remove this redundant root edge.")
            }
            Self::NamelessRow { .. } => crate::Repair::edit("Set name on this row."),
            Self::MalformedRowName { .. } => {
                crate::Repair::edit("Use a valid row name such as main.")
            }
            Self::MissingBurnDocument { .. } => {
                crate::Repair::edit("Restore the declared input file.")
            }
            Self::UnreadableBurnDocument { .. } => {
                crate::Repair::edit("Fix the reported cause and retry.")
            }
            Self::EmptyBurnDocument { .. } => crate::Repair::edit("Supply at least one entry."),
            Self::MissingPolicyDependency { required, .. } => {
                crate::Repair::edit(format!("Activate {required} and supply its list."))
            }
            Self::MalformedPolicy { .. } => {
                crate::Repair::edit("See the policy table in the package README.")
            }
            Self::DuplicateNamespace { namespace, .. } => crate::Repair::edit(format!(
                "Merge the declarations for {namespace} into one file."
            )),
            Self::MalformedSelection { .. } => {
                crate::Repair::edit("Replace the singular reference with named rows.")
            }
            Self::MalformedEnvironment { .. } => {
                crate::Repair::edit("Correct this name in .linter/environments.toml.")
            }
            Self::MalformedKind { .. } => crate::Repair::edit(
                "Correct this name in .linter/environments.toml. Use a lowercase token such as rule.",
            ),
            Self::UnpairedPolicy { pair } => Self::missing_list_repair(pair),
            Self::OrphanList { .. } => crate::Repair::edit(
                "Activate this pair in .linter/policies.toml. If you retired it on purpose, remove the table.",
            ),
            Self::WrongCodec { .. } => crate::Repair::edit("Use the selected codec in this table."),
            Self::OwnerPathMismatch { .. } => {
                crate::Repair::edit("Move this entry to the owning pair.")
            }
        }
    }

    fn diagnosis_under(&self, root: &str) -> String {
        if let Self::MissingRoot { root: requested } | Self::MissingDirectory { root: requested } =
            self
        {
            if root.is_empty() {
                return format!("{}: {}", requested.display(), RefusalBody(self));
            }
            let diagnosis = if matches!(self, Self::MissingRoot { .. }) {
                "root does not exist"
            } else {
                "no .linter directory"
            };
            return format!("{root}: {diagnosis}");
        }
        self.address(root).map_or_else(
            || {
                let corpus = if root.is_empty() { "CORPUS" } else { root };
                format!(
                    "{corpus}: no single file is at fault: {}",
                    RefusalBody(self)
                )
            },
            |file| format!("{file}: {}", RefusalBody(self)),
        )
    }

    /// The declaration member to edit, relative to the selected root.
    #[must_use]
    pub fn file(&self) -> Option<String> {
        let member = match self {
            Self::MissingRoot { root } => return Some(root.display().to_string()),
            Self::MissingDirectory { .. } => return Some(DIRECTORY.to_owned()),
            Self::Nested { .. }
            | Self::MalformedExportPrefix { .. }
            | Self::MalformedOwner { .. }
            | Self::ImportedPartition { .. }
            | Self::ImportedPackage { .. }
            | Self::ImportedRegistry { .. }
            | Self::SelfReach { .. }
            | Self::StructuralRootReach { .. } => Some(OWNERS_FILE.to_owned()),
            Self::MissingFile { file }
            | Self::Malformed { file, .. }
            | Self::Retired { file, .. }
            | Self::NamelessRow { file, .. }
            | Self::MalformedRowName { file, .. }
            | Self::UnknownPolicy { file, .. }
            | Self::MalformedPolicy { file, .. }
            | Self::MalformedPattern { file, .. }
            | Self::DuplicateRow { file, .. } => Some((*file).to_owned()),
            Self::Register { address, .. } => return Some(address.clone()),
            Self::Unreadable { file, .. } if file == DIRECTORY => return Some(file.clone()),
            Self::UnknownMember { name } => Some(name.clone()),
            Self::Unreadable { file, .. }
            | Self::Envelope { file, .. }
            | Self::UnknownOwner { file, .. }
            | Self::MalformedSelection { file, .. }
            | Self::MalformedText { file, .. }
            | Self::Unpaired { file, .. } => Some(file.clone()),
            Self::DuplicateNamespace { .. } | Self::BurnInputInsideTree { .. } => None,
            Self::MissingBurnDocument { path }
            | Self::UnreadableBurnDocument { path, .. }
            | Self::MalformedBurnDocument { path, .. }
            | Self::EmptyBurnDocument { path } => return Some(path.clone()),
            Self::MissingPolicyDependency { .. } => Some(POLICIES_FILE.to_owned()),
            Self::Declaration { document, .. } => Some(document.clone()),
            Self::MalformedPath { .. }
            | Self::NonPositiveMaximum { .. }
            | Self::UnpairedPolicy { .. }
            | Self::OrphanList { .. }
            | Self::WrongCodec { .. }
            | Self::OwnerPathMismatch { .. } => Some(LISTS_FILE.to_owned()),
            Self::ImportedKind { .. }
            | Self::MalformedEnvironment { .. }
            | Self::MalformedKind { .. } => Some(ENVIRONMENTS_FILE.to_owned()),
        }?;
        Some(format!("{DIRECTORY}/{member}"))
    }
}

impl Refusal {
    // One exhaustive arm per variant of the refusal taxonomy, each a single
    // write. Splitting the match would scatter the renderings across several
    // functions and make an unrendered variant easy to miss.
    #[allow(
        clippy::too_many_lines,
        reason = "one arm per variant of an exhaustive refusal taxonomy"
    )]
    fn fmt_body(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Nested {
                row, owner, root, ..
            } => write!(
                formatter,
                "nested row {row} (owner {owner}, root {root}) contains refused declarations"
            ),
            Self::MissingRoot { .. } => formatter.write_str("root does not exist"),
            Self::MissingDirectory { .. } => formatter.write_str("no .linter directory"),
            Self::MissingFile { .. } => write!(formatter, "the snapshot requires this file"),
            Self::UnknownMember { .. } => {
                write!(
                    formatter,
                    "the declared surface is the required core, the shape document and enveloped policy documents, and this is none of them"
                )
            }
            Self::Unreadable { error, .. } => write!(formatter, "{error}"),
            Self::Register { message, .. }
            | Self::Malformed { message, .. }
            | Self::Envelope { message, .. }
            | Self::Declaration { message, .. } => {
                write!(formatter, "{message}")
            }
            Self::Retired {
                key,
                replacement,
                relation,
                pair,
                rows,
                ..
            } => {
                if let Some(relation) = relation {
                    if let Some(pair) = pair {
                        write!(formatter, "{pair}: ")?;
                    }
                    let ordinals = rows
                        .iter()
                        .map(usize::to_string)
                        .collect::<Vec<_>>()
                        .join(", ");
                    let noun = if rows.len() == 1 { "row" } else { "rows" };
                    if *relation == "imports" {
                        write!(
                            formatter,
                            "imports {noun} {ordinals}: the `{key}` key is retired; {replacement}"
                        )
                    } else {
                        write!(formatter, "{relation} {noun} {ordinals}: {replacement}")
                    }
                } else {
                    write!(formatter, "{key}: {replacement}")
                }
            }
            Self::UnknownOwner { owner, .. } => {
                write!(formatter, "{owner}: no such registered owner")
            }
            Self::MalformedOwner { owner } => {
                write!(formatter, "Invalid owner prefix {owner}")
            }
            Self::MalformedExportPrefix { prefix } => {
                write!(formatter, "Invalid export prefix {prefix}")
            }
            Self::ImportedPartition { owner } => {
                if owner.contains(", ") {
                    write!(formatter, "imported owners {owner} cannot take a partition")
                } else {
                    write!(formatter, "imported owner {owner} cannot take a partition")
                }
            }
            Self::ImportedPackage {
                owner,
                package,
                without_naming,
            } => write!(
                formatter,
                "imported owner {owner} collides with local package {package}{}; choose another alias in renames",
                if *without_naming {
                    " (derived without an owner naming file)"
                } else {
                    ""
                }
            ),
            Self::ImportedRegistry {
                owner,
                registry,
                problem,
            } => {
                if owner.is_empty() && registry.is_empty() {
                    write!(formatter, "import: {problem}")
                } else if owner.is_empty() {
                    write!(formatter, "import at {registry}: {problem}")
                } else if registry.is_empty() {
                    write!(formatter, "import {owner}: {problem}")
                } else {
                    write!(formatter, "import {owner} at {registry}: {problem}")
                }
            }
            Self::ImportedKind { registry, problem } => {
                write!(formatter, "import at {registry}: {problem}")
            }
            Self::SelfReach { owner } => {
                write!(
                    formatter,
                    "may_cite: {owner} : {owner}: an owner reaches itself by being itself, and the row is not written"
                )
            }
            Self::StructuralRootReach { owner, root } => write!(
                formatter,
                "may_cite: {owner} : {root}: every owner reaches the crate-bearing root structurally, and the row is not written"
            ),
            Self::NamelessRow { relation, row, .. } => write!(
                formatter,
                "{relation}: {row}: a row names the region it claims, and name is the word for it"
            ),
            Self::MalformedRowName { relation, name, .. } => write!(
                formatter,
                "{relation}: {name}: not a well-formed declared name"
            ),
            Self::MalformedText {
                half, name, text, ..
            } => {
                write!(
                    formatter,
                    "set.{half}: {name}: {text}: not a well-formed {half} text"
                )
            }
            Self::Unpaired {
                file,
                owner,
                policy,
                namespace,
                found,
            } => {
                if *found == "the section" {
                    write!(
                        formatter,
                        "{owner} : {policy}: section in {namespace} has no activation; activate this policy or remove the section"
                    )
                } else if file == POLICIES_FILE {
                    write!(
                        formatter,
                        "{owner} : {policy}: no document declares {namespace}; add it or remove this activation"
                    )
                } else {
                    write!(
                        formatter,
                        "{owner} : {policy}: document {namespace} has no section for this owner; add the section or remove this activation"
                    )
                }
            }
            Self::MissingBurnDocument { .. } => {
                write!(formatter, "the burn-value document is absent")
            }
            Self::UnreadableBurnDocument { error, .. } => {
                write!(formatter, "the burn-value document is unreadable: {error}")
            }
            Self::MalformedBurnDocument { message, .. } => {
                write!(formatter, "the burn-value document is malformed: {message}")
            }
            Self::EmptyBurnDocument { .. } => {
                write!(formatter, "the burn-value document declares zero entries")
            }
            Self::BurnInputInsideTree { path } => {
                write!(
                    formatter,
                    "public-pack --burn-input {path:?} is in the repository tree. Move the input outside the checkout and pass its new path"
                )
            }
            Self::DuplicateNamespace {
                namespace,
                first,
                second,
            } => {
                write!(
                    formatter,
                    "{namespace}: {first} and {second} both stamp this namespace"
                )
            }
            Self::MalformedSelection { owner, set, .. } => {
                write!(
                    formatter,
                    "{owner}: {set}: a section of rows is wanted here and a singular reference stands"
                )
            }
            Self::UnknownPolicy { policy, .. } => {
                write!(formatter, "{policy}: this binary catalogues no such policy")?;
                if policy
                    .split_ascii_whitespace()
                    .any(|word| word.starts_with("assembly."))
                {
                    formatter.write_str("; use assembly.publications-current")?;
                }
                let mut names: Vec<_> = crate::catalogue::CATALOG
                    .iter()
                    .map(|row| row.name)
                    .collect();
                names.sort_unstable();
                let family = policy
                    .split_whitespace()
                    .last()
                    .unwrap_or(policy)
                    .split('.')
                    .next();
                if let Some(family) = family
                    && names
                        .iter()
                        .any(|name| name.split('.').next() == Some(family))
                {
                    names.retain(|name| name.split('.').next() == Some(family));
                    return write!(formatter, ". Known {family} policies: {}", names.join(", "));
                }
                write!(formatter, ". Known policies: {}", names.join(", "))
            }
            Self::MissingPolicyDependency {
                requiring,
                scope,
                required,
            } => write!(
                formatter,
                "policy dependency: {requiring}: missing {} pair {required}",
                scope.as_str()
            ),
            Self::MalformedPolicy { policy, .. } => {
                write!(formatter, "{policy}: not a well-formed policy identifier")
            }
            Self::MalformedPattern {
                pattern, message, ..
            } => {
                write!(formatter, "{pattern}: {message}")
            }
            Self::MalformedPath { pair, path, defect } => {
                write!(formatter, "{pair}: {path}: {defect}")
            }
            Self::MalformedEnvironment { environment } => {
                write!(
                    formatter,
                    "{environment}: not a well-formed environment name"
                )
            }
            Self::MalformedKind { kind } => {
                write!(formatter, "{kind}: not a well-formed kind token")
            }
            Self::NonPositiveMaximum { row } => {
                write!(formatter, "{row}: set the ceiling to a positive integer")
            }
            Self::DuplicateRow { row, .. } => {
                write!(formatter, "{row}: the row stands twice")
            }
            Self::UnpairedPolicy { pair } => {
                write!(formatter, "{pair}: the activated pair carries no list")
            }
            Self::OrphanList { pair } => {
                write!(
                    formatter,
                    "{pair}: a list stands at a pair nothing activates"
                )
            }
            Self::WrongCodec {
                pair,
                expected,
                found,
            } => write!(
                formatter,
                "{pair}: the policy selects `{}` and the table carries `{found}`",
                expected.field()
            ),
            Self::OwnerPathMismatch { pair, path } => write!(
                formatter,
                "{pair}: {path}: the inclusion relation attributes this path elsewhere"
            ),
        }
    }
}

impl fmt::Display for Refusal {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.render_at(""))
    }
}

struct RefusalBody<'a>(&'a Refusal);

impl fmt::Display for RefusalBody<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt_body(formatter)
    }
}

/// The whole declared surface, parsed and cross-validated as one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataCitationRow {
    pub owner: String,
    pub path: BytePath,
    pub segments: Vec<TomlSegment>,
    pub entry: String,
    pub location: Location,
}

/// The whole declared surface, parsed and cross-validated as one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Snapshot {
    surface: Arc<SurfaceAst>,
    owners: Vec<String>,
    root_owner: String,
    normalized_imports: BTreeMap<String, NormalizedImport>,
    export_prefix: Option<String>,
    unpublished: Option<(PathBuf, crate::export::UnpublishedLabels)>,
    partitions: Vec<OwnerRow>,
    non_participating: Vec<NonParticipatingOwner>,
    nested: Vec<NestedCorpus>,
    shape: CorpusShape,
    may_cite: Vec<ReachRow>,
    environments: Vec<EnvironmentRow>,
    environment_extensions: Vec<EnvironmentRow>,
    reserved_kinds: BTreeSet<String>,
    reserved_extensions: BTreeSet<String>,
    omissions: BTreeMap<String, BTreeSet<String>>,
    policies: Vec<Pair>,
    deferred: Vec<DeferredPolicy>,
    lists: BTreeMap<Pair, Rows>,
    deployments: BTreeMap<(String, String), String>,
    documents: BTreeMap<String, Declaration>,
    data_citations: Vec<DataCitationRow>,
    refused: BTreeMap<String, RefusedEntry>,
    spdx: Parameters,
    interchange: InterchangeParameters,
    names: NamesParameters,
    references: ReferenceParameters,
    surfaces: BTreeMap<String, BurnSurface>,
    mode: SnapshotMode,
    external_burn: Option<ExternalBurn>,
}

/// The declaration core assembled before strict list compilation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclarationCore {
    surface: Arc<SurfaceAst>,
    owners: Vec<String>,
    root_owner: String,
    normalized_imports: BTreeMap<String, NormalizedImport>,
    export_prefix: Option<String>,
    unpublished: Option<(PathBuf, crate::export::UnpublishedLabels)>,
    partitions: Vec<OwnerRow>,
    non_participating: Vec<NonParticipatingOwner>,
    nested: Vec<NestedCorpus>,
    shape: CorpusShape,
    may_cite: Vec<ReachRow>,
    environments: Vec<EnvironmentRow>,
    environment_extensions: Vec<EnvironmentRow>,
    reserved_kinds: BTreeSet<String>,
    reserved_extensions: BTreeSet<String>,
    omissions: BTreeMap<String, BTreeSet<String>>,
    policies: Vec<Pair>,
    deferred: Vec<DeferredPolicy>,
    deployments: BTreeMap<(String, String), String>,
    documents: BTreeMap<String, Declaration>,
    data_citations: Vec<DataCitationRow>,
    refused: BTreeMap<String, RefusedEntry>,
    spdx: Parameters,
    interchange: InterchangeParameters,
    names: NamesParameters,
    references: ReferenceParameters,
    surfaces: BTreeMap<String, BurnSurface>,
    mode: SnapshotMode,
    external_burn: Option<ExternalBurn>,
}

impl DeclarationCore {
    /// Complete the core with one validator's list projection.
    pub(crate) fn with_lists(self, lists: BTreeMap<Pair, Rows>) -> Snapshot {
        Snapshot {
            surface: self.surface,
            owners: self.owners,
            root_owner: self.root_owner,
            normalized_imports: self.normalized_imports,
            export_prefix: self.export_prefix,
            unpublished: self.unpublished,
            partitions: self.partitions,
            non_participating: self.non_participating,
            nested: self.nested,
            shape: self.shape,
            may_cite: self.may_cite,
            environments: self.environments,
            environment_extensions: self.environment_extensions,
            reserved_kinds: self.reserved_kinds,
            reserved_extensions: self.reserved_extensions,
            omissions: self.omissions,
            policies: self.policies,
            deferred: self.deferred,
            lists,
            deployments: self.deployments,
            documents: self.documents,
            data_citations: self.data_citations,
            refused: self.refused,
            spdx: self.spdx,
            interchange: self.interchange,
            names: self.names,
            references: self.references,
            surfaces: self.surfaces,
            mode: self.mode,
            external_burn: self.external_burn,
        }
    }
}

impl Snapshot {
    /// Validated refused-pattern selections by local owner name.
    #[must_use]
    pub const fn refused(&self) -> &BTreeMap<String, RefusedEntry> {
        &self.refused
    }
    /// Validated literal data-citation selections from the loaded declaration.
    #[must_use]
    pub fn data_citations(&self) -> &[DataCitationRow] {
        &self.data_citations
    }
    /// Activated policies checked by a repository-local programme.
    #[must_use]
    pub fn deferred_policies(&self) -> &[DeferredPolicy] {
        &self.deferred
    }

    /// The one syntax tree this compiled snapshot projects from.
    #[must_use]
    pub(crate) const fn surface(&self) -> &Arc<SurfaceAst> {
        &self.surface
    }

    /// Whether the command selected the public-pack snapshot contract.
    #[must_use]
    pub const fn public_pack(&self) -> bool {
        self.mode.is_public_pack()
    }

    pub(crate) fn burn_input(&self) -> Option<&Path> {
        self.mode.burn_input()
    }

    /// The resolved external-value family, where its policy is activated.
    #[must_use]
    pub const fn external_burn(&self) -> Option<&ExternalBurn> {
        self.external_burn.as_ref()
    }

    /// The registered owners.
    #[must_use]
    pub fn owners(&self) -> &[String] {
        &self.owners
    }

    /// Optional unpublished resolution source declared by this repository.
    #[must_use]
    pub const fn unpublished(&self) -> Option<&(PathBuf, crate::export::UnpublishedLabels)> {
        self.unpublished.as_ref()
    }

    /// Effective imported owners, including owners with no label rows.
    #[must_use]
    pub const fn normalized_imports(&self) -> &BTreeMap<String, NormalizedImport> {
        &self.normalized_imports
    }

    /// Optional prefix used to publish this repository's local owners.
    #[must_use]
    pub fn export_prefix(&self) -> Option<&str> {
        self.export_prefix.as_deref()
    }

    /// The interchange policy's parameters, empty while the sixth file is unwritten.
    #[must_use]
    pub const fn interchange(&self) -> &InterchangeParameters {
        &self.interchange
    }

    /// The owner's path-name encoding, defaulting to UTF-8 without a document.
    #[must_use]
    pub const fn names(&self) -> &NamesParameters {
        &self.names
    }

    /// The file-path policy's parameters: one section per owner holding the pair.
    #[must_use]
    pub const fn references(&self) -> &ReferenceParameters {
        &self.references
    }

    /// The burn surface one policy's domain declares, where the corpus declared one.
    ///
    /// A domain that declared none is answered `None` rather than an empty
    /// surface, because a census walking no tree and a census nobody told where to
    /// walk are different states and only one of them is a corpus's decision.
    #[must_use]
    pub fn declared_surface(&self, domain: &str) -> Option<&BurnSurface> {
        self.surfaces.get(domain)
    }

    /// The partition relation, which must divide the post-ignore set exactly once.
    #[must_use]
    pub fn partitions(&self) -> &[OwnerRow] {
        &self.partitions
    }

    /// The declared corpus universe answer and global-ignore relation.
    ///
    /// It stands here rather than beside the loader because everything that
    /// ranges over the corpus ranges over the post-ignore universe, and a caller
    /// holding the snapshot holds the one relation that decided which paths those
    /// are (´rule:lintcontracts:isolation´).
    #[must_use]
    pub const fn shape(&self) -> &CorpusShape {
        &self.shape
    }

    /// The declared may-cite relation.
    #[must_use]
    pub fn may_cite(&self) -> &[ReachRow] {
        &self.may_cite
    }

    /// The declared environment relation.
    #[must_use]
    pub fn environments(&self) -> &[EnvironmentRow] {
        &self.environments
    }

    /// The repository-local rows extending the adopted environment relation.
    #[must_use]
    pub fn environment_extensions(&self) -> &[EnvironmentRow] {
        &self.environment_extensions
    }

    /// The kinds the adopted registry reserves for derivation.
    #[must_use]
    pub const fn reserved_kinds(&self) -> &BTreeSet<String> {
        &self.reserved_kinds
    }

    /// The kinds repository-local profiles additionally reserve for derivation.
    #[must_use]
    pub const fn reserved_extensions(&self) -> &BTreeSet<String> {
        &self.reserved_extensions
    }

    /// Build the effective kind registry from this snapshot's declarations.
    #[must_use]
    pub fn kind_registry(&self) -> KindRegistry {
        KindRegistry::from_declared(
            self.environments
                .iter()
                .map(|row| (row.environment.as_str(), row.kind.as_str())),
            self.reserved_kinds.iter().map(String::as_str),
        )
        .with_declared(
            self.environment_extensions
                .iter()
                .map(|row| (row.environment.as_str(), row.kind.as_str())),
        )
        .with_reserved(self.reserved_extensions.iter().map(String::as_str))
    }

    pub(crate) const fn omissions(&self) -> &BTreeMap<String, BTreeSet<String>> {
        &self.omissions
    }

    /// The activated owner-and-policy pairs.
    #[must_use]
    pub fn policies(&self) -> &[Pair] {
        &self.policies
    }

    /// The program a ratchet key names, where this binary catalogues one.
    ///
    /// A key naming no set entry names a program outright. A key naming one names
    /// an instance document and an entry of one of its sets, and the program is
    /// the one this binary catalogues for that set type — so a corpus may deploy a
    /// program several times without the binary being taught which deployments it
    /// has (´rule:lintcontracts:declarations´).
    #[must_use]
    pub fn program(&self, pair: &Pair) -> Option<&str> {
        pair.family.as_ref().map_or_else(
            || catalogued(&pair.policy).map(|policy| policy.name),
            |entry| {
                self.deployments
                    .get(&(pair.policy.clone(), entry.clone()))
                    .map(String::as_str)
            },
        )
    }

    /// Every ratchet key the surface carries, in the order its activations stand.
    ///
    /// The activation document's order is the file's order, because a writer that
    /// sorted the keys would rewrite a hand-authored document on its first run and
    /// tell its reader nothing about the corpus. Within one activation the keys of
    /// its deployments follow their own order, which is the one thing about them
    /// the activation does not say.
    #[must_use]
    pub fn list_keys(&self) -> Vec<Pair> {
        self.ordered(&self.lists)
    }

    /// Order a set of ratchet keys as the activation document stands.
    ///
    /// A key no activation claims comes last rather than being dropped, because a
    /// writer that silently omitted a key it could not place would delete a debt
    /// the corpus had recorded. Where the keys are the snapshot's own there is no
    /// such key, and the permissive reading — which carries the activations and
    /// not the lists — is what the tail is for.
    #[must_use]
    pub fn ordered(&self, lists: &BTreeMap<Pair, Rows>) -> Vec<Pair> {
        let mut keys = Vec::with_capacity(lists.len());

        for activation in &self.policies {
            for pair in lists.keys() {
                if pair.owner == activation.owner
                    && self.program(pair) == Some(activation.policy.as_str())
                {
                    keys.push(pair.clone());
                }
            }
        }

        for pair in lists.keys() {
            if !keys.contains(pair) {
                keys.push(pair.clone());
            }
        }

        keys
    }

    /// The list carried at each activated pair.
    #[must_use]
    pub const fn lists(&self) -> &BTreeMap<Pair, Rows> {
        &self.lists
    }

    /// The SPDX policy's parameters: the two sets and the per-owner sections.
    ///
    /// A repository that activates no SPDX pair carries two empty sets and no
    /// section.
    #[must_use]
    pub const fn spdx(&self) -> &Parameters {
        &self.spdx
    }

    /// The instance document one allocated namespace stands for.
    ///
    /// The namespace is the identity a document is found by, so a reader wanting
    /// one asks for the identity rather than for the filename its author chose.
    #[must_use]
    pub fn document(&self, namespace: &str) -> Option<&Declaration> {
        self.documents.get(namespace)
    }

    /// The marked-ordinal instances the scenario document declares, by entry name.
    ///
    /// The mark and the two ends of the bound are the corpus's and the reading they
    /// parameterize is the program's, so what comes back is the program value the
    /// census consumes rather than the three scalars it was written from.
    #[must_use]
    pub fn numbered_marks(&self) -> Vec<(String, MarkNumbered)> {
        let Some(set) = self
            .documents
            .get(SCENARIOS_NAMESPACE)
            .and_then(|document| document.set(NUMBERED_MARKS_SET))
        else {
            return Vec::new();
        };

        set.entries()
            .iter()
            .filter_map(|(name, entry)| match entry {
                SetEntry::NumberedMark(mark) => Some((name.clone(), mark.clone())),
                _ => None,
            })
            .collect()
    }

    /// The literal-set instance the division document declares.
    ///
    /// The whole set is one instance rather than one instance per sentence,
    /// because the twelve sentences are one identity scheme and a census that read
    /// them separately would order its occurrences by which sentence was asked for
    /// rather than by where they stand.
    #[must_use]
    pub fn declared_literals(&self) -> Option<LiteralSet> {
        let set = self
            .documents
            .get(DIVISIONS_NAMESPACE)
            .and_then(|document| document.set(LITERALS_SET))?;

        let values: Vec<String> = set
            .entries()
            .values()
            .filter_map(|entry| match entry {
                SetEntry::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect();

        LiteralSet::new(values).ok()
    }

    /// The prefix-number instances the prefix-number document declares, by entry name.
    ///
    /// Shielding is joined here rather than read from the document, because whether
    /// an occurrence the section grammar has already claimed belongs to that
    /// reference is a precedence configuration may neither widen nor disable.
    #[must_use]
    pub fn declared_prefix_numbers(&self) -> Vec<(String, PrefixNumbers)> {
        let Some(set) = self
            .documents
            .get(PREFIX_NUMBERS_NAMESPACE)
            .and_then(|document| document.set(PREFIX_NUMBERS_SET))
        else {
            return Vec::new();
        };

        set.entries()
            .iter()
            .filter_map(|(name, entry)| match entry {
                SetEntry::PrefixNumber(declared) => Some((
                    name.clone(),
                    PrefixNumbers::new(declared.prefix(), declared.bound().clone(), true),
                )),
                _ => None,
            })
            .collect()
    }

    /// The publication rows the assembly document declares, attributed by their tables.
    ///
    /// The owner rides on the row because the table the row stands on is what
    /// attributes it, so nothing downstream has to recover an owner from a path.
    #[must_use]
    pub fn declared_publications(&self) -> Vec<Publication> {
        let Some(document) = self.documents.get(ASSEMBLY_PUBLICATIONS_NAMESPACE) else {
            return Vec::new();
        };

        document
            .owners()
            .values()
            .flat_map(|declared| {
                declared.data().values().filter_map(|datum| match datum {
                    OwnerDatum::Publication(publication) => Some(publication.clone()),
                    _ => None,
                })
            })
            .collect()
    }

    /// The explicitly declared repository carrier and root package owner.
    #[must_use]
    pub fn root_owner(&self) -> &str {
        &self.root_owner
    }

    /// Owners explicitly taking part in no label policy.
    #[must_use]
    pub fn non_participating(&self) -> &[NonParticipatingOwner] {
        &self.non_participating
    }

    /// The declared corpora whose prose is checked through their own snapshots.
    #[must_use]
    pub fn nested(&self) -> &[NestedCorpus] {
        &self.nested
    }

    /// The owner-name reconciliation the owner-name document declares.
    ///
    /// The stripped namespace is the sole entry of the prefix-ignore set, and the
    /// unbuilt members are the owners whose naked table names a crate and a
    /// directory without naming a manifest — which is the whole of what it is to be
    /// registered and not yet built.
    #[must_use]
    pub fn declared_owner_names(&self) -> Option<OwnerNames> {
        let document = self.documents.get(OWNER_NAMES_NAMESPACE)?;

        let mut prefixes = document
            .set(NAME_PREFIX_IGNORE_SET)?
            .entries()
            .values()
            .filter_map(|entry| match entry {
                SetEntry::Text(text) => Some(text.clone()),
                _ => None,
            });

        let namespace = prefixes.next()?;

        if prefixes.next().is_some() {
            return None;
        }

        let unbuilt = document.owners().values().filter_map(|declared| {
            let (Some(OwnerDatum::Text(name)), Some(OwnerDatum::Text(directory))) = (
                declared.datum(CRATE_NAME_DATUM),
                declared.datum(PACKAGE_DIRECTORY_DATUM),
            ) else {
                return None;
            };

            Some(UnbuiltMember::new(name.clone(), directory.clone()))
        });

        Some(OwnerNames::new(namespace, unbuilt))
    }
}

fn source_document(document: &Declaration) -> String {
    document.source_file().unwrap_or(POLICIES_FILE).to_owned()
}

fn refused_parameters(
    documents: &BTreeMap<String, Declaration>,
    registered: &BTreeSet<String>,
    policies: &[Pair],
    imports: &BTreeMap<String, NormalizedImport>,
    refusals: &mut Vec<Refusal>,
) -> BTreeMap<String, RefusedEntry> {
    const POLICY: &str = "labels.refused-patterns";
    const NAMESPACE: &str = "class.linter.policy.labels.refused-patterns";
    let activated = activating(policies, POLICY);
    let local_activated: BTreeSet<String> = activated
        .iter()
        .filter(|owner| !imports.contains_key(*owner))
        .cloned()
        .collect();
    let mut selected = BTreeMap::new();
    for owner in &activated {
        if imports.contains_key(owner) {
            refusals.push(Refusal::Declaration {
                document: POLICIES_FILE.to_owned(),
                message: format!("{owner}: imported owners cannot activate {POLICY}"),
            });
        }
    }
    let Some(document) = documents.get(NAMESPACE) else {
        paired_sections(
            &BTreeSet::new(),
            &local_activated,
            refusals,
            |owner, found| Refusal::Unpaired {
                file: POLICIES_FILE.to_owned(),
                owner,
                policy: POLICY,
                namespace: NAMESPACE,
                found,
            },
        );
        return selected;
    };
    for (owner, section) in document.owners() {
        if !registered.contains(owner) {
            refusals.push(Refusal::UnknownOwner {
                file: source_document(document),
                owner: owner.clone(),
            });
            continue;
        }
        if imports.contains_key(owner) {
            refusals.push(Refusal::Declaration {
                document: source_document(document),
                message: format!("{owner}: imported owners cannot declare {POLICY} selections"),
            });
            continue;
        }
        match section.selection("refused") {
            Some(Selection::Entry(name)) => {
                if let Some(SetEntry::Refused(entry)) =
                    document.set("refused").and_then(|set| set.entry(name))
                {
                    selected.insert(owner.clone(), entry.clone());
                }
            }
            Some(Selection::Rows { .. }) | None => refusals.push(Refusal::Declaration {
                document: source_document(document),
                message: format!("{owner}: refused: a singular use selection is required"),
            }),
        }
    }
    let declared: BTreeSet<String> = document
        .owners()
        .keys()
        .filter(|owner| !imports.contains_key(*owner))
        .cloned()
        .collect();
    paired_sections(&declared, &local_activated, refusals, |owner, found| {
        Refusal::Unpaired {
            file: source_document(document),
            owner,
            policy: POLICY,
            namespace: NAMESPACE,
            found,
        }
    });
    selected
}

/// What a command found where its configuration would stand.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Configuration {
    /// A declaration stands and is not a snapshot, so the command refuses to start.
    Refused(Vec<Refusal>),
    /// A declaration stands and parses, so the command runs and judges it against the tree.
    Present(Box<Snapshot>),
}

impl Configuration {
    /// The refusals, when the configuration was refused.
    #[must_use]
    pub fn refusals(&self) -> &[Refusal] {
        match self {
            Self::Refused(refusals) => refusals,
            Self::Present(_) => &[],
        }
    }

    /// The snapshot, when one stands and parsed.
    #[must_use]
    pub fn snapshot(&self) -> Option<&Snapshot> {
        match self {
            Self::Present(snapshot) => Some(snapshot),
            Self::Refused(_) => None,
        }
    }
}

/// Read the declared configuration standing at a repository root.
///
/// The five files are read as one. Every refusal the snapshot carries is
/// collected rather than only the first, because a caller repairing a
/// declaration wants the whole available list. Broken envelopes, core files,
/// and undecodable policy documents defer checks that depend on their contents.
/// A namespace defect also defers list checks because its document was set aside.
#[must_use]
pub fn configuration(root: &Path) -> Configuration {
    configuration_with_mode(root, SnapshotMode::Normal)
}

/// Read the declared configuration under an explicit snapshot mode.
///
/// Normal mode preserves the exact repository snapshot. Public-pack mode differs
/// only for an activated external-value family whose repository document is
/// absent: that one document is then supplied by the outside-tree burn input.
#[must_use]
pub fn configuration_with_mode(root: &Path, mode: SnapshotMode) -> Configuration {
    {
        let observation_span = crate::observation_span!("configuration.load");
        crate::observation::apply_attribution(
            &observation_span,
            crate::observation::Attribution::clear(),
        );
        let _observation_guard = observation_span.clone().entered();
        {
            let configuration = configuration_with_mode_unobserved(root, mode);
            if matches!(&configuration, Configuration::Refused(_)) {
                crate::observation::refuse(
                    &observation_span,
                    crate::observation::FailureClass::Configuration,
                );
            }
            configuration
        }
    }
}

fn configuration_with_mode_unobserved(root: &Path, mode: SnapshotMode) -> Configuration {
    let directory = root.join(DIRECTORY);

    let entries = match crate::observation::destination::read_path(root, &directory)
        .and_then(std::fs::read_dir)
    {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            let refusal = match std::fs::metadata(root) {
                Ok(metadata) if metadata.is_dir() => Refusal::MissingDirectory {
                    root: root.to_owned(),
                },
                Err(cause) if cause.kind() == std::io::ErrorKind::NotFound => {
                    Refusal::MissingRoot {
                        root: root.to_owned(),
                    }
                }
                result => Refusal::Unreadable {
                    file: DIRECTORY.to_owned(),
                    error: result.err().unwrap_or(error).to_string(),
                },
            };
            return Configuration::Refused(vec![refusal]);
        }
        Err(error) => {
            return Configuration::Refused(vec![Refusal::Unreadable {
                file: DIRECTORY.to_owned(),
                error: error.to_string(),
            }]);
        }
    };

    let entries = entries.map(|entry| {
        entry.map(|entry| {
            let name = entry.file_name();
            let is_directory =
                (name == "imports").then(|| entry.file_type().map(|kind| kind.is_dir()));
            (name, is_directory)
        })
    });
    let (present, mut refusals) = classify_declaration_entries(entries);

    for file in FILES {
        if !present.contains(file) {
            refusals.push(Refusal::MissingFile { file });
        }
    }

    if !refusals.is_empty() {
        return Configuration::Refused(refusals);
    }

    match load(root, &directory, mode, &present) {
        Ok((core, lists)) => {
            let snapshot = core.with_lists(lists);
            let refusals = policy_dependency_refusals(&snapshot);

            if refusals.is_empty() {
                Configuration::Present(Box::new(snapshot))
            } else {
                Configuration::Refused(refusals)
            }
        }
        Err(refusals) => Configuration::Refused(refusals),
    }
}

/// Missing prerequisites whose owner is fixed by the declaration itself.
fn policy_dependency_refusals(snapshot: &Snapshot) -> Vec<Refusal> {
    let declared: BTreeSet<&Pair> = snapshot.policies.iter().collect();
    let mut refusals = Vec::new();

    for requiring in &snapshot.policies {
        let Some(policy) = catalogued(&requiring.policy) else {
            continue;
        };

        for dependency in policy.dependencies {
            let owner = match dependency.scope {
                Scope::SameOwner => requiring.owner.as_str(),
                Scope::FixedOwner => snapshot.root_owner(),
                Scope::CitedOwner => continue,
            };
            let required = Pair::singleton(owner, dependency.policy);

            if !declared.contains(&required) {
                refusals.push(Refusal::MissingPolicyDependency {
                    requiring: requiring.clone(),
                    scope: dependency.scope,
                    required,
                });
            }
        }
    }

    refusals
}

/// Render a directory entry's name in the reversible display.
fn display_name(name: &std::ffi::OsStr) -> String {
    BytePath::from_bytes(os_bytes(name)).map_or_else(|_| String::from("?"), |path| path.display())
}

/// A directory entry name's bytes, without a lossy conversion.
#[cfg(unix)]
fn os_bytes(name: &std::ffi::OsStr) -> Vec<u8> {
    use std::os::unix::ffi::OsStrExt;

    name.as_bytes().to_vec()
}

/// A directory entry name's bytes, without a lossy conversion.
#[cfg(not(unix))]
fn os_bytes(name: &std::ffi::OsStr) -> Vec<u8> {
    name.to_str().unwrap_or_default().as_bytes().to_vec()
}

/// The owner file's shape.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOwners {
    /// The allocated schema label carried by the owner file's envelope.
    #[serde(default, rename = "namespace")]
    _namespace: String,
    /// The owner schema's version triple.
    #[serde(default, rename = "version")]
    _version: [u64; 3],
    owners: Vec<String>,
    #[serde(default)]
    export_prefix: Option<String>,
    /// Explicit repository carrier, validated against the registered owners.
    #[serde(default)]
    root_owner: Option<String>,
    #[serde(default)]
    non_participating: Vec<NonParticipatingOwner>,
    #[serde(default)]
    nested: Vec<NestedCorpus>,
    /// Imported owners cite a registry in place of taking a partition.
    #[serde(default)]
    imports: Vec<RawImportRow>,
    /// Optional public-cut citation resolution source, relative to this repository.
    #[serde(default)]
    unpublished: Option<String>,
    /// The relation dividing the universe among owners, optional in the shape
    /// only so that its absence can be said in the surface's own words.
    #[serde(default)]
    partitions: Option<Vec<RawOwnerRow>>,
    /// The retired spelling of that relation, admitted here to refuse it by name.
    ///
    /// A document written before the ruling was not guessing, so what its author
    /// is owed is the sentence saying which word carries the declaration now.
    /// Leaving the key to the unknown-field refusal would name it and stop there.
    #[serde(default)]
    inclusions: Option<Vec<RawOwnerRow>>,
    may_cite: Vec<RawReachRow>,
}

/// One imported owner and its published registry document.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawImportRow {
    #[serde(default)]
    owner: Option<String>,
    registry: String,
    #[serde(default)]
    prefix: Option<String>,
    #[serde(default)]
    renames: BTreeMap<String, String>,
    #[serde(default)]
    partition: Option<String>,
}

/// One exported local owner under its effective name in this repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NormalizedImport {
    /// Owner as published in the source registry.
    pub source_owner: String,
    /// Registry path relative to the importing repository.
    pub registry: String,
    /// The source registry's rows for this owner.
    pub labels: Vec<crate::export::LabelRow>,
}

/// The rows of the partition relation, under the one word that declares it.
///
/// The relation divides the universe among owners exactly once, and the word says
/// so. The retired spelling refuses with its successor rather than being read as a
/// synonym, because a surface carrying both words for one relation is a surface
/// where the meaning depends on which the reader learnt first — and writing both
/// is the retired one standing, so it refuses there too. Writing neither refuses
/// as well: a partition nobody wrote is not an empty partition, it is a universe
/// nobody divided.
fn declared_partition<'a>(raw: &'a RawOwners, refusals: &mut Vec<Refusal>) -> &'a [RawOwnerRow] {
    match (&raw.partitions, &raw.inclusions) {
        (_, Some(_)) => refusals.push(Refusal::Retired {
            file: OWNERS_FILE,
            relation: None,
            pair: None,
            rows: Vec::new(),
            key: "inclusions",
            replacement: "the relation divides the universe among owners exactly once, and partitions is the word for it. Rename inclusions to partitions in .linter/owners.toml".to_owned(),
        }),
        (Some(rows), None) => return rows,
        (None, None) => refusals.push(Refusal::Malformed {
            file: OWNERS_FILE,
            message: String::from("partitions: the owner file declares the relation that divides the universe"),
        }),
    }

    &[]
}

/// One raw partition row.
///
/// The name is optional in the shape only so that its absence can be refused in
/// the surface's own words. A row written before the ruling was not guessing,
/// and what its author is owed is the sentence saying that a partition row names
/// the region it claims — not the parser's account of a field it wanted.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOwnerRow {
    #[serde(default)]
    name: Option<String>,
    owner: String,
    pattern: String,
}

/// One raw may-cite row.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawReachRow {
    owner: String,
    target: String,
}

/// The environment file's shape.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEnvironments {
    /// The allocated schema label carried by the environment file's envelope.
    #[serde(default, rename = "namespace")]
    _namespace: String,
    /// The environment schema's version triple.
    #[serde(default, rename = "version")]
    _version: [u64; 3],
    #[serde(default)]
    reserved_kinds: Vec<String>,
    #[serde(default)]
    reserved_extensions: Vec<String>,
    environments: Vec<RawEnvironmentRow>,
    #[serde(default)]
    extensions: Vec<RawEnvironmentRow>,
}

/// One raw environment row.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawEnvironmentRow {
    environment: String,
    kind: String,
}

/// The activation file's shape.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPolicies {
    /// The allocated schema label carried by the activation file's envelope.
    #[serde(default, rename = "namespace")]
    _namespace: String,
    /// The activation schema's version triple.
    #[serde(default, rename = "version")]
    _version: [u64; 3],
    policies: Vec<RawPair>,
    #[serde(default)]
    omitted_label_checks: Vec<RawOmissions>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawOmissions {
    owners: Vec<String>,
    policies: Vec<String>,
}

pub const LABEL_CHECKS: [&str; 7] = [
    "labels.mints-unique",
    "labels.mints-kind-conform",
    "labels.citations-local-resolve",
    "labels.citations-import-form",
    "labels.citations-imported-resolve",
    "labels.citations-layer-conform",
    "labels.generated-regions-conform",
];

fn label_omissions(
    rows: Vec<RawOmissions>,
    policies: &[Pair],
    refusals: &mut Vec<Refusal>,
) -> BTreeMap<String, BTreeSet<String>> {
    let eligible = activating(policies, "labels.mints-well-formed");
    let mut declared = BTreeMap::new();
    let mut refuse = |message: String| {
        refusals.push(Refusal::Malformed {
            file: POLICIES_FILE,
            message: format!("omitted_label_checks: {message}"),
        });
    };
    for row in rows {
        let mut names = BTreeSet::new();
        if row.owners.is_empty() || row.policies.is_empty() {
            refuse("each row needs at least one owner and one policy".into());
        }
        for policy in row.policies {
            if !LABEL_CHECKS.contains(&policy.as_str()) {
                refuse(format!("unknown label check {policy}"));
            } else if !names.insert(policy.clone()) {
                refuse(format!("repeated label check {policy}"));
            }
        }
        for owner in row.owners {
            if !eligible.contains(&owner) {
                refuse(format!(
                    "{owner} does not activate labels.mints-well-formed. Remove it from this row."
                ));
            } else if declared.insert(owner.clone(), names.clone()).is_some() {
                refuse(format!("repeated owner {owner}"));
            }
        }
    }
    declared
}

/// One raw activation row: an owner and the program it activates.
///
/// A programme names the repository-local checker for an uncatalogued policy.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct RawPair {
    owner: String,
    policy: String,
    programme: Option<toml::Value>,
}

/// A repository-local checker, declared explicitly rather than silently skipped.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeferredPolicy {
    /// The activating owner.
    pub owner: String,
    /// The policy this binary does not catalogue.
    pub policy: String,
    /// The tracked repository directory containing the checker.
    pub package: String,
    /// The checker executable's name.
    pub binary: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Programme {
    package: String,
    binary: String,
}

/// Project one core schema from the surface's single parsed document.
fn read_ast_file<T: serde::de::DeserializeOwned>(
    surface: &SurfaceAst,
    file: &'static str,
    refusals: &mut Vec<Refusal>,
) -> Option<T> {
    let Some(document) = surface.document(file) else {
        refusals.push(Refusal::Unreadable {
            file: file.to_owned(),
            error: String::from("No such file or directory"),
        });

        return None;
    };

    match document.deserialize() {
        Ok(value) => Some(value),
        Err(DocumentDefect::Unreadable(error)) => {
            refusals.push(Refusal::Unreadable {
                file: file.to_owned(),
                error,
            });

            None
        }
        Err(DocumentDefect::Malformed(message)) => {
            refusals.push(Refusal::Malformed { file, message });

            None
        }
    }
}

/// Project the corpus shape from its already-parsed surface document.
fn read_shape(surface: &SurfaceAst, refusals: &mut Vec<Refusal>) -> Option<CorpusShape> {
    let document = surface.document(SHAPE_FILE)?;
    let text = match document.strict_text() {
        Ok(text) => text,
        Err(DocumentDefect::Unreadable(error)) => {
            refusals.push(Refusal::Unreadable {
                file: SHAPE_FILE.to_owned(),
                error,
            });

            return None;
        }
        Err(DocumentDefect::Malformed(_)) => return None,
    };

    let decoded = document.table().map_or_else(
        |message| {
            Err(vec![crate::universe::ShapeDefect::Malformed(
                message.to_owned(),
            )])
        },
        |table| decode_shape_table(table, text),
    );

    match decoded {
        Ok(shape) => Some(shape),
        Err(defects) => {
            for defect in defects {
                refusals.push(Refusal::Declaration {
                    document: SHAPE_FILE.to_owned(),
                    message: defect.to_string(),
                });
            }

            None
        }
    }
}

/// Parse and cross-validate the files standing in a declaration directory.
///
/// The list file is validated against the other declarations.
///
/// The envelope of every declared file is read before any of them is
/// interpreted, and a defect refuses the command entire. The requirement is
/// unconditional and constitutional: it holds of the declared files because they
/// are the configuration, not because the configuration says so, so it is
/// checked before any activation is known and whether or not a single owner
/// holds the pair the policy is declared at.
#[allow(
    clippy::too_many_lines,
    reason = "one atomic assembly of every member in the declared snapshot"
)]
fn load(
    root: &Path,
    directory: &Path,
    mode: SnapshotMode,
    members: &BTreeSet<String>,
) -> Result<(DeclarationCore, BTreeMap<Pair, Rows>), Vec<Refusal>> {
    // A file that is not a well-formed document is left to the parser's own
    // refusal, where it always stood. The envelope requirement joins the class a
    // lexical error already occupies rather than absorbing it: both refuse the
    // same way and neither reaches a verdict, and between two texts of one class
    // the parser's is the one that tells a reviewer what to repair. So the
    // envelope is asked of the declared files that are documents, which is every
    // file of which the question can be asked at all.
    // Membership is physical, so the envelope question is asked of every present
    // member rather than of a compiled filename list. A document this loader reads
    // nothing out of is still a member of the surface, and a member whose envelope
    // does not identify it has made no claim any reader could check.
    let surface = Arc::new(SurfaceAst::read(directory, members.iter().cloned()));
    let envelopes: Vec<Refusal> = surface
        .documents()
        .flat_map(|(file, document)| {
            if document.table().is_err() {
                return Vec::new();
            }
            document.text().map_or_else(
                |_| Vec::new(),
                |text| {
                    declared_defects_from_parsed(text)
                        .into_iter()
                        .map(|message| Refusal::Envelope {
                            file: file.to_owned(),
                            message,
                        })
                        .collect()
                },
            )
        })
        .collect();

    if !envelopes.is_empty() {
        return Err(envelopes);
    }

    let mut refusals = Vec::new();

    let raw_owners: Option<RawOwners> = read_ast_file(&surface, OWNERS_FILE, &mut refusals);
    let raw_environments: Option<RawEnvironments> =
        read_ast_file(&surface, ENVIRONMENTS_FILE, &mut refusals);
    let raw_policies: Option<RawPolicies> = read_ast_file(&surface, POLICIES_FILE, &mut refusals);

    // The shape document is read through the one decoder that owns its schema,
    // and the loader reading it is grounded below both declarations it supplies:
    // the directory is read physically, never consulting git and never applying
    // the ignore relation, including here (´rule:lintcontracts:isolation´).
    let shape = read_shape(&surface, &mut refusals);

    let (Some(raw_owners), Some(raw_environments), Some(raw_policies), Some(shape)) =
        (raw_owners, raw_environments, raw_policies, shape)
    else {
        return Err(refusals);
    };

    let registered = registered_owners(&raw_owners.owners, &mut refusals);
    let root_owner = match &raw_owners.root_owner {
        Some(owner) if registered.contains(owner) => owner.clone(),
        Some(owner) => {
            refusals.push(Refusal::UnknownOwner {
                file: OWNERS_FILE.to_owned(),
                owner: owner.clone(),
            });
            String::new()
        }
        None => {
            refusals.push(Refusal::Malformed {
                file: OWNERS_FILE,
                message: String::from(
                    "missing root owner declaration; add root_owner = \"OWNER\" at top level in this file, replacing OWNER with a name in owners",
                ),
            });
            String::new()
        }
    };

    let declared = declared_partition(&raw_owners, &mut refusals);
    let partitions = owner_rows(declared, "partitions", &registered, &mut refusals);
    let may_cite = reach_rows(&raw_owners.may_cite, &registered, &mut refusals);
    let environments = environment_rows(&raw_environments.environments, &mut refusals);
    let environment_extensions = environment_rows(&raw_environments.extensions, &mut refusals);
    let reserved_kinds = reserved_kind_set(
        &raw_environments.reserved_kinds,
        "reserved_kinds",
        &mut refusals,
    );
    let reserved_extensions = reserved_kind_set(
        &raw_environments.reserved_extensions,
        "reserved_extensions",
        &mut refusals,
    );
    let kinds = crate::export::KindRelation::from_rows(
        &environments,
        &environment_extensions,
        &reserved_kinds,
        &reserved_extensions,
    );
    let export_prefix = raw_owners.export_prefix.filter(|prefix| {
        if crate::label::Prefix::parse(prefix).is_some() {
            true
        } else {
            refusals.push(Refusal::MalformedExportPrefix {
                prefix: prefix.clone(),
            });
            false
        }
    });
    let normalized_imports = imported_rows(
        root,
        &raw_owners.imports,
        &registered,
        raw_owners.root_owner.as_deref().unwrap_or_default(),
        &partitions,
        &raw_owners.non_participating,
        &raw_owners.nested,
        &raw_policies.policies,
        &kinds,
        &mut refusals,
    );
    let nested = nested_corpora(
        root,
        &raw_owners.nested,
        &registered,
        &partitions,
        &raw_owners.imports,
        &normalized_imports,
        &mut refusals,
    );
    let unpublished = raw_owners.unpublished.as_deref().and_then(|path| {
        match unpublished_rows(root, path, &registered) {
            Ok(document) => Some((PathBuf::from(path), document)),
            Err(defect) => {
                let (address, message) = match defect {
                    RegisterDefect::Path(message) => (
                        format!("{DIRECTORY}/{OWNERS_FILE}"),
                        format!("unpublished register {path:?}: {message}"),
                    ),
                    RegisterDefect::Content(message) => (path.to_owned(), message),
                };
                refusals.push(Refusal::Register { address, message });
                None
            }
        }
    });
    let (policies, deferred) =
        activation_pairs(root, &raw_policies.policies, &registered, &mut refusals);
    let omissions = label_omissions(raw_policies.omitted_label_checks, &policies, &mut refusals);
    let non_participating = non_participating_owners(
        &raw_owners.non_participating,
        &registered,
        &policies,
        &deferred,
        &mut refusals,
    );
    let raw_lists = read_list_document(&surface, &deferred, &mut refusals);

    // Every instance document is decoded before any of them is read, because the
    // relations between them are asked over the union rather than through a
    // privileged file, and a document found by its namespace has to be found
    // before it can be asked for (´rule:lintcontracts:isolation´).
    let Some((documents, namespace_defect)) =
        declared_documents_from_ast(&surface, members, &mut refusals)
    else {
        return Err(refusals);
    };
    if let Some(document) = documents.get(OWNER_NAMES_NAMESPACE) {
        let valid = document.set(NAME_PREFIX_IGNORE_SET).is_some_and(|set| {
            set.entries().len() == 1
                && set
                    .entries()
                    .values()
                    .all(|entry| matches!(entry, SetEntry::Text(_)))
        });
        if !valid {
            refusals.push(Refusal::Declaration {
                document: source_document(document),
                message: "name-prefix-ignore must contain exactly one text entry; delete the document or use one empty text entry for no prefix stripping".to_owned(),
            });
        }
    }
    let data_citations = compile_data_citation_rows(&surface, &documents, &policies, &mut refusals);
    let refused = refused_parameters(
        &documents,
        &registered,
        &policies,
        &normalized_imports,
        &mut refusals,
    );

    let deployments = deployments(
        &documents,
        corpus_prefix(&list_namespace_from_ast(&surface, &mut refusals)),
    );

    let spdx = spdx_parameters(&documents, &registered, &policies, &mut refusals);
    let interchange = interchange_parameters(&documents, &registered, &policies, &mut refusals);
    let names = names_parameters(&documents, &registered, &policies, &mut refusals);
    let references = references_parameters(&documents, &registered, &policies, &mut refusals);
    let surfaces = surface_parameters(&documents, &registered, &mut refusals);
    let external_burn = external_burn_parameters(
        root,
        &mode,
        &documents,
        &registered,
        &policies,
        &mut refusals,
    );

    // Lists may name a declaration in the document just set aside, so their
    // comparison cannot speak for this snapshot.
    if namespace_defect {
        return Err(refusals);
    }

    let lists = match raw_lists {
        Some(raw_lists) => list_tables(
            &raw_lists.tables,
            &registered,
            &policies,
            &deployments,
            &partitions,
            &mut refusals,
        ),
        None => BTreeMap::new(),
    };

    if !refusals.is_empty() {
        return Err(refusals);
    }

    let core = DeclarationCore {
        surface,
        owners: raw_owners.owners,
        root_owner,
        normalized_imports,
        export_prefix,
        unpublished,
        partitions,
        non_participating,
        nested,
        shape,
        may_cite,
        environments,
        environment_extensions,
        reserved_kinds,
        reserved_extensions,
        omissions,
        policies,
        deferred,
        deployments,
        documents,
        data_citations,
        refused,
        spdx,
        interchange,
        names,
        references,
        surfaces,
        mode,
        external_burn,
    };

    Ok((core, lists))
}

#[derive(Deserialize)]
struct DataCitationSpans {
    #[serde(default)]
    owners: BTreeMap<String, BTreeMap<String, DataCitationIncludeSpans>>,
}

#[derive(Deserialize)]
struct DataCitationIncludeSpans {
    #[serde(default)]
    include: Vec<toml::Spanned<toml::Value>>,
}

/// Compile literal paths and declaration locations once from the loaded syntax.
#[expect(
    clippy::too_many_lines,
    reason = "the snapshot compiles declaration rows and their source spans together"
)]
fn compile_data_citation_rows(
    surface: &SurfaceAst,
    documents: &BTreeMap<String, Declaration>,
    policies: &[Pair],
    refusals: &mut Vec<Refusal>,
) -> Vec<DataCitationRow> {
    let mut compiled = Vec::new();
    let active: Vec<&Pair> = policies
        .iter()
        .filter(|pair| pair.policy == crate::subscribe::DATA_CITATIONS_POLICY)
        .collect();
    if active.is_empty() && !documents.contains_key("class.linter.policy.labels.data-citations") {
        return compiled;
    }
    let Some(document) = documents.get("class.linter.policy.labels.data-citations") else {
        for owner in active.iter().map(|pair| &pair.owner) {
            refusals.push(Refusal::Unpaired {
                file: POLICIES_FILE.to_owned(),
                owner: owner.clone(),
                policy: crate::subscribe::DATA_CITATIONS_POLICY,
                namespace: "class.linter.policy.labels.data-citations",
                found: "the activated pair",
            });
        }
        return compiled;
    };
    let declaration_name = source_document(document);
    let declaration_path = Path::new(".linter").join(&declaration_name);
    let text = surface
        .document(&declaration_name)
        .and_then(|document| document.strict_text().ok())
        .unwrap_or("");
    let spans = match toml::from_str::<DataCitationSpans>(text) {
        Ok(spans) => spans,
        Err(error) => {
            refusals.push(Refusal::Declaration {
                document: declaration_name.clone(),
                message: format!("cannot locate data citation rows: {error}"),
            });
            return compiled;
        }
    };
    let set = document.set("toml-citation");
    for (owner, declaration) in document.owners() {
        if declaration.selection("toml-citation").is_some()
            && !active.iter().any(|pair| pair.owner == *owner)
        {
            refusals.push(Refusal::Declaration {
                document: declaration_name.clone(),
                message: format!(
                    "{owner}: toml-citation section has no labels.data-citations activation"
                ),
            });
        }
    }
    for pair in &active {
        let Some(Selection::Rows { admitted, exclude }) = document
            .owner(&pair.owner)
            .and_then(|owner| owner.selection("toml-citation"))
        else {
            refusals.push(Refusal::Declaration {
                document: declaration_name.clone(),
                message: format!(
                    "{}: active policy needs toml-citation include rows",
                    pair.owner
                ),
            });
            continue;
        };
        if admitted.is_empty() {
            refusals.push(Refusal::Declaration {
                document: declaration_name.clone(),
                message: format!(
                    "{}: active policy has no toml-citation include rows",
                    pair.owner
                ),
            });
        }
        if !exclude.is_empty() {
            refusals.push(Refusal::Declaration {
                document: declaration_name.clone(),
                message: format!(
                    "{}: toml-citation exclusions are not part of the literal-file slice",
                    pair.owner
                ),
            });
        }
    }
    for (owner, declaration) in document.owners() {
        let Some(Selection::Rows { admitted, .. }) = declaration.selection("toml-citation") else {
            continue;
        };
        let locations = spans
            .owners
            .get(owner)
            .and_then(|owner| owner.get("toml-citation"))
            .map_or(&[][..], |selection| selection.include.as_slice());
        for (index, row) in admitted.iter().enumerate() {
            let branches = row.pattern().branches();
            let path = match branches.as_slice() {
                [branch] if branch.is_complete() => {
                    BytePath::from_bytes(branch.bytes().to_vec()).ok()
                }
                _ => None,
            };
            let path = path.filter(|path| {
                std::str::from_utf8(path.as_bytes()).is_ok_and(|text| {
                    Path::new(text)
                        .extension()
                        .is_some_and(|extension| extension == "toml")
                })
            });
            let Some(path) = path else {
                refusals.push(Refusal::Declaration {
                    document: declaration_name.clone(),
                    message: format!(
                        "{owner}: {}: pattern must name one literal normalized repository-relative TOML file",
                        row.name()
                    ),
                });
                continue;
            };
            let Some(name) = row.entry() else {
                refusals.push(Refusal::Declaration {
                    document: declaration_name.clone(),
                    message: format!(
                        "{owner}: {}: data citation row has no set entry",
                        row.name()
                    ),
                });
                continue;
            };
            let Some(Some(SetEntry::TomlCitation(segments))) = set.map(|set| set.entry(name))
            else {
                refusals.push(Refusal::Declaration {
                    document: declaration_name.clone(),
                    message: format!(
                        "{owner}: {}: unknown data citation set entry {name}",
                        row.name()
                    ),
                });
                continue;
            };
            let Some(source_row) = locations.get(index) else {
                refusals.push(Refusal::Declaration {
                    document: declaration_name.clone(),
                    message: format!(
                        "{owner}: {}: declaration row has no source span",
                        row.name()
                    ),
                });
                continue;
            };
            let offset = source_row.span().start;
            if active.iter().any(|pair| pair.owner == *owner) {
                compiled.push(DataCitationRow {
                    owner: owner.to_owned(),
                    path,
                    segments: segments.clone(),
                    entry: format!("{}.{}", row.name(), name),
                    location: Location::new(&declaration_path, text, offset),
                });
            }
        }
    }
    compiled
}

/// Decode every instance document from the surface's single parsed tree.
fn declared_documents_from_ast(
    surface: &SurfaceAst,
    members: &BTreeSet<String>,
    refusals: &mut Vec<Refusal>,
) -> Option<(BTreeMap<String, Declaration>, bool)> {
    let mut documents: BTreeMap<String, Declaration> = BTreeMap::new();
    let mut undecodable = false;
    let mut namespace_defect = false;

    for name in members {
        if !is_policy_document(name) {
            continue;
        }

        let Some(document) = surface.document(name) else {
            continue;
        };

        let _text = match document.strict_text() {
            Ok(text) => text,
            Err(DocumentDefect::Unreadable(error)) => {
                refusals.push(Refusal::Unreadable {
                    file: name.clone(),
                    error,
                });

                undecodable = true;
                continue;
            }
            Err(DocumentDefect::Malformed(_)) => {
                undecodable = true;
                continue;
            }
        };

        let decoded = match document.table() {
            Ok(table) => Declaration::decode_table(table),
            Err(message) => Err(vec![crate::declaration::DeclarationDefect::Malformed {
                message: message.to_owned(),
            }]),
        };

        match decoded {
            Ok(declaration) => {
                if !declaration.namespace().starts_with(POLICY_NAMESPACE) {
                    namespace_defect = true;
                    refusals.push(Refusal::Declaration {
                        document: name.clone(),
                        message: format!(
                            "unknown policy namespace: {}; expected prefix {POLICY_NAMESPACE}",
                            declaration.namespace()
                        ),
                    });

                    continue;
                }

                if documents.contains_key(declaration.namespace()) {
                    namespace_defect = true;
                    refusals.push(Refusal::DuplicateNamespace {
                        namespace: declaration.namespace().to_owned(),
                        first: documents
                            .get(declaration.namespace())
                            .map_or_else(|| POLICIES_FILE.to_owned(), source_document),
                        second: name.clone(),
                    });

                    continue;
                }

                documents.insert(
                    declaration.namespace().to_owned(),
                    declaration.with_source_file(name),
                );
            }
            Err(defects) => {
                undecodable = true;
                for defect in defects {
                    refusals.push(Refusal::Declaration {
                        document: name.clone(),
                        message: defect.to_string(),
                    });
                }
            }
        }
    }

    // Namespace defects keep the first decoded document and permit pairing hints.
    // Missing decoded content leaves no sound basis for those checks.
    (!undecodable).then_some((documents, namespace_defect))
}

/// The owners whose activation of one program the activation document declares.
fn activating(policies: &[Pair], program: &str) -> BTreeSet<String> {
    policies
        .iter()
        .filter(|pair| pair.policy == program && pair.family.is_none())
        .map(|pair| pair.owner.clone())
        .collect()
}

/// Hold an instance document's owner sections and its program's activations equal.
///
/// Equality in both directions, and for the reason it always had: a section for an
/// owner holding no pair declares a requirement nothing reads, and a pair whose
/// owner has no section activates a verdict with no parameters to form it over.
/// A written section is declared whether or not it was read, since what is wrong
/// with it is refused where it is written.
/// Non-application for one owner is the omission of both, which is the ratified
/// grammar's only way of saying it (´rule:lintcontracts:declarations´).
fn paired_sections(
    declared: &BTreeSet<String>,
    activated: &BTreeSet<String>,
    refusals: &mut Vec<Refusal>,
    unpaired: impl Fn(String, &'static str) -> Refusal,
) {
    for owner in activated.difference(declared) {
        refusals.push(unpaired(owner.clone(), "the activated pair"));
    }

    for owner in declared.difference(activated) {
        refusals.push(unpaired(owner.clone(), "the section"));
    }
}

/// The pattern rows one owner declares over one set type, as a pair of lists.
///
/// A selection written as the singular reference is no selection over files at
/// all, so an owner declaring one where a section is wanted has answered a
/// different question and refuses rather than being read as an empty list.
fn selected_rows<'a>(
    document: &str,
    owner: &str,
    set: &str,
    declaration: &'a OwnerDeclaration,
    refusals: &mut Vec<Refusal>,
) -> Option<(&'a [PatternRow], &'a [PatternRow])> {
    match declaration.selection(set) {
        Some(Selection::Rows { admitted, exclude }) => Some((admitted, exclude)),
        Some(Selection::Entry(_)) => {
            refusals.push(Refusal::MalformedSelection {
                file: document.to_owned(),
                owner: owner.to_owned(),
                set: set.to_owned(),
            });

            None
        }
        None => Some((&[], &[])),
    }
}

/// Read the SPDX policy's instance document: its two sets and its owner sections.
///
/// The names are already held to the declared-name grammar and the include
/// references already resolved by the grammar's own decoder, so what remains here
/// is the half only this policy can judge — that an identifier entry is a licence
/// expression and a copyright entry is a copyright text — together with the
/// pairing every instance document is held to.
fn spdx_parameters(
    documents: &BTreeMap<String, Declaration>,
    registered: &BTreeSet<String>,
    policies: &[Pair],
    refusals: &mut Vec<Refusal>,
) -> Parameters {
    let activated = activating(policies, SPDX_POLICY);

    let Some(document) = documents.get(SPDX_NAMESPACE) else {
        paired_sections(&BTreeSet::new(), &activated, refusals, |owner, found| {
            Refusal::Unpaired {
                file: POLICIES_FILE.to_owned(),
                owner,
                policy: SPDX_POLICY,
                namespace: SPDX_NAMESPACE,
                found,
            }
        });

        return Parameters::new(BTreeMap::new(), BTreeMap::new(), BTreeMap::new());
    };

    let identifiers = spdx_set(document, Half::Identifier, IDENTIFIER_SET, refusals);
    let copyrights = spdx_set(document, Half::Copyright, COPYRIGHT_SET, refusals);

    let mut sections = BTreeMap::new();

    for (owner, declaration) in document.owners() {
        if !registered.contains(owner) {
            refusals.push(Refusal::UnknownOwner {
                file: source_document(document),
                owner: owner.clone(),
            });

            continue;
        }

        let halves = HALVES.map(|half| {
            let set = match half {
                Half::Identifier => IDENTIFIER_SET,
                Half::Copyright => COPYRIGHT_SET,
            };

            let Some((admitted, exclude)) = selected_rows(
                &source_document(document),
                owner,
                set,
                declaration,
                refusals,
            ) else {
                return HalfSection::new(Vec::new(), Vec::new());
            };

            HalfSection::new(section_rows(exclude), partition_rows(admitted))
        });

        let [identifier, copyright] = halves;

        sections.insert(owner.clone(), Section::new(identifier, copyright));
    }

    let declared: BTreeSet<String> = document
        .owners()
        .keys()
        .filter(|owner| registered.contains(*owner))
        .cloned()
        .collect();

    paired_sections(&declared, &activated, refusals, |owner, found| {
        Refusal::Unpaired {
            file: source_document(document),
            owner,
            policy: SPDX_POLICY,
            namespace: SPDX_NAMESPACE,
            found,
        }
    });

    Parameters::new(identifiers, copyrights, sections)
}

/// Read one half's set, holding every entry to the text shape that half requires.
fn spdx_set(
    document: &Declaration,
    half: Half,
    set: &str,
    refusals: &mut Vec<Refusal>,
) -> BTreeMap<String, String> {
    let mut entries = BTreeMap::new();

    let Some(declared) = document.set(set) else {
        return entries;
    };

    for (name, entry) in declared.entries() {
        let SetEntry::Text(text) = entry else {
            refusals.push(Refusal::MalformedText {
                file: source_document(document),
                half: half.as_str(),
                name: name.clone(),
                text: String::from("a parameterized entry where this half holds a text"),
            });

            continue;
        };

        let well_formed = match half {
            Half::Identifier => is_licence_expression(text),
            Half::Copyright => is_copyright_text(text),
        };

        if !well_formed {
            refusals.push(Refusal::MalformedText {
                file: source_document(document),
                half: half.as_str(),
                name: name.clone(),
                text: text.clone(),
            });

            continue;
        }

        entries.insert(name.clone(), text.clone());
    }

    entries
}

/// Carry decoded exclusion rows into the header policy's own row type.
fn section_rows(rows: &[PatternRow]) -> Vec<SectionRow> {
    rows.iter()
        .map(|row| SectionRow::new(row.name().to_owned(), row.pattern().clone()))
        .collect()
}

/// Carry decoded partition rows into the header policy's own row type.
///
/// A partition row carries the entry of its half's set, and the decoder refuses
/// one that does not, so a row arriving here without one is dropped rather than
/// given a reference this module would have to invent.
fn partition_rows(rows: &[PatternRow]) -> Vec<SectionRow> {
    rows.iter()
        .filter_map(|row| {
            row.entry().map(|entry| {
                SectionRow::carrying(
                    row.name().to_owned(),
                    entry.to_owned(),
                    row.pattern().clone(),
                )
            })
        })
        .collect()
}

/// Read the interchange policy's instance document: its owner sections.
///
/// The document carries no set, and that is the ratified answer rather than an
/// omission: which carrier types are in domain is compiled meaning, so a declared
/// list of them would be a second authority over one relation with nothing able to
/// say which of the two had drifted (´rule:lintcontracts:declarations´).
fn interchange_parameters(
    documents: &BTreeMap<String, Declaration>,
    registered: &BTreeSet<String>,
    policies: &[Pair],
    refusals: &mut Vec<Refusal>,
) -> InterchangeParameters {
    let activated = activating(policies, INTERCHANGE_POLICY);

    let Some(document) = documents.get(INTERCHANGE_NAMESPACE) else {
        paired_sections(&BTreeSet::new(), &activated, refusals, |owner, found| {
            Refusal::Unpaired {
                file: POLICIES_FILE.to_owned(),
                owner,
                policy: INTERCHANGE_POLICY,
                namespace: INTERCHANGE_NAMESPACE,
                found,
            }
        });

        return InterchangeParameters::default();
    };

    let mut sections = BTreeMap::new();

    for (owner, declaration) in document.owners() {
        if !registered.contains(owner) {
            refusals.push(Refusal::UnknownOwner {
                file: source_document(document),
                owner: owner.clone(),
            });

            continue;
        }

        let Some((include, exclude)) = selected_rows(
            &source_document(document),
            owner,
            INTERCHANGE_SET,
            declaration,
            refusals,
        ) else {
            continue;
        };

        sections.insert(
            owner.clone(),
            InterchangeSection {
                exclude: interchange_rows(exclude),
                include: glossed(declaration, INTERCHANGE_SET).then(|| interchange_rows(include)),
            },
        );
    }

    let declared: BTreeSet<String> = document
        .owners()
        .keys()
        .filter(|owner| registered.contains(*owner))
        .cloned()
        .collect();

    paired_sections(&declared, &activated, refusals, |owner, found| {
        Refusal::Unpaired {
            file: source_document(document),
            owner,
            policy: INTERCHANGE_POLICY,
            namespace: INTERCHANGE_NAMESPACE,
            found,
        }
    });

    InterchangeParameters { sections }
}

/// Read the path-name policy's optional document, defaulting to UTF-8 if absent.
///
/// The document exists to say when a house wants another encoding. Its absence
/// therefore leaves every activated owner under the usual UTF-8 answer without
/// refusing any pair. Once written, each activated owner needs one section and
/// each section needs its pair, so the written answer has no silent gaps.
fn names_parameters(
    documents: &BTreeMap<String, Declaration>,
    registered: &BTreeSet<String>,
    policies: &[Pair],
    refusals: &mut Vec<Refusal>,
) -> NamesParameters {
    let Some(document) = documents.get(PATHS_NAMESPACE) else {
        return NamesParameters::default();
    };

    let activated = activating(policies, NAMES_POLICY);
    let mut encodings = BTreeMap::new();

    for (owner, declaration) in document.owners() {
        if !registered.contains(owner) {
            refusals.push(Refusal::UnknownOwner {
                file: source_document(document),
                owner: owner.clone(),
            });
            continue;
        }

        let encoding = match declaration.datum("encoding") {
            Some(OwnerDatum::Text(text)) => {
                if let Some(encoding) = Encoding::parse(text) {
                    encoding
                } else {
                    refusals.push(Refusal::Declaration {
                        document: source_document(document),
                        message: format!(
                            "{owner}: encoding: {text}: not an encoding this policy reads"
                        ),
                    });
                    continue;
                }
            }
            None => Encoding::default(),
            Some(OwnerDatum::Publication(_) | OwnerDatum::Fields(_)) => {
                refusals.push(Refusal::Declaration {
                    document: source_document(document),
                    message: format!("{owner}: encoding: a text datum is required"),
                });
                continue;
            }
        };

        encodings.insert(owner.clone(), encoding);
    }

    let declared: BTreeSet<String> = document
        .owners()
        .keys()
        .filter(|owner| registered.contains(*owner))
        .cloned()
        .collect();
    paired_sections(&declared, &activated, refusals, |owner, found| {
        Refusal::Unpaired {
            file: source_document(document),
            owner,
            policy: NAMES_POLICY,
            namespace: PATHS_NAMESPACE,
            found,
        }
    });

    NamesParameters { encodings }
}

/// Whether an owner's section over one set declares a gloss at all.
///
/// An absent gloss and an empty one are deliberately different: an absent gloss
/// owes nothing, while an empty one is the claim that the governed set is empty
/// and is judged like any other claim. The ratified grammar carries that
/// difference in the presence of the key, which the decoder preserves by giving an
/// undeclared relation no rows rather than an empty list.
fn glossed(declaration: &OwnerDeclaration, set: &str) -> bool {
    matches!(declaration.selection(set), Some(Selection::Rows { admitted, .. }) if !admitted.is_empty())
}

/// Carry decoded pattern rows into the envelope policy's own row type.
fn interchange_rows(rows: &[PatternRow]) -> Vec<InterchangeRow> {
    rows.iter()
        .map(|row| InterchangeRow {
            name: row.name().to_owned(),
            pattern: row.pattern().clone(),
        })
        .collect()
}

/// Read the file-path policy's instance document: its owner sections.
///
/// Its whole declaration is an exclude-only owner section over a type no set
/// declares, which decodes because an exclude row's name labels the exclusion
/// itself and promises nothing about a set. What the policy requires, and which
/// sources it reads at all, are the program's own (´rule:lintcontracts:isolation´).
fn references_parameters(
    documents: &BTreeMap<String, Declaration>,
    registered: &BTreeSet<String>,
    policies: &[Pair],
    refusals: &mut Vec<Refusal>,
) -> ReferenceParameters {
    let activated = activating(policies, REFERENCES_POLICY);

    let Some(document) = documents.get(PATH_LINKING_NAMESPACE) else {
        paired_sections(&BTreeSet::new(), &activated, refusals, |owner, found| {
            Refusal::Unpaired {
                file: POLICIES_FILE.to_owned(),
                owner,
                policy: REFERENCES_POLICY,
                namespace: PATH_LINKING_NAMESPACE,
                found,
            }
        });

        return ReferenceParameters::default();
    };

    let mut sections = BTreeMap::new();

    for (owner, declaration) in document.owners() {
        if !registered.contains(owner) {
            refusals.push(Refusal::UnknownOwner {
                file: source_document(document),
                owner: owner.clone(),
            });

            continue;
        }

        let Some((include, exclude)) = selected_rows(
            &source_document(document),
            owner,
            PATH_LINKING_SET,
            declaration,
            refusals,
        ) else {
            continue;
        };

        sections.insert(
            owner.clone(),
            ReferenceSection {
                exclude: reference_rows(exclude),
                include: glossed(declaration, PATH_LINKING_SET).then(|| reference_rows(include)),
            },
        );
    }

    let declared: BTreeSet<String> = document
        .owners()
        .keys()
        .filter(|owner| registered.contains(*owner))
        .cloned()
        .collect();

    paired_sections(&declared, &activated, refusals, |owner, found| {
        Refusal::Unpaired {
            file: source_document(document),
            owner,
            policy: REFERENCES_POLICY,
            namespace: PATH_LINKING_NAMESPACE,
            found,
        }
    });

    ReferenceParameters { sections }
}

/// Read the external-value burn policy, its local exclusion, and its effective document.
fn external_burn_parameters(
    root: &Path,
    mode: &SnapshotMode,
    documents: &BTreeMap<String, Declaration>,
    registered: &BTreeSet<String>,
    policies: &[Pair],
    refusals: &mut Vec<Refusal>,
) -> Option<ExternalBurn> {
    let activated = activating(policies, PUBLIC_PACK_BURN_POLICY);
    let document = documents.get(PUBLIC_PACK_BURN_NAMESPACE);
    let declared: BTreeSet<String> = document.map_or_else(BTreeSet::new, |document| {
        document.owners().keys().cloned().collect()
    });

    paired_sections(&declared, &activated, refusals, |owner, found| {
        Refusal::Unpaired {
            file: document.map_or_else(|| POLICIES_FILE.to_owned(), source_document),
            owner,
            policy: PUBLIC_PACK_BURN_POLICY,
            namespace: PUBLIC_PACK_BURN_NAMESPACE,
            found,
        }
    });

    let document = document?;

    if document.owners().len() > 1 {
        refusals.push(Refusal::Declaration {
            document: source_document(document),
            message: String::from("two owners declare this burn family"),
        });
        return None;
    }

    let mut resolved = None;

    for (owner, declaration) in document.owners() {
        if !registered.contains(owner) {
            refusals.push(Refusal::Declaration {
                document: source_document(document),
                message: format!("{owner}: no such registered owner"),
            });

            continue;
        }

        let Some(surface_datum) = required_burn_datum(
            declaration,
            owner,
            BURN_SURFACE_DATUM,
            &source_document(document),
            refusals,
        ) else {
            continue;
        };
        let Some(values_path) = required_burn_text(
            declaration,
            owner,
            BURN_VALUES_DATUM,
            &source_document(document),
            refusals,
        ) else {
            continue;
        };
        let Some(pack_only) =
            burn_activation(declaration, owner, &source_document(document), refusals)
        else {
            continue;
        };
        if let Err(defect) = BytePath::decode(values_path) {
            refusals.push(Refusal::Declaration {
                document: source_document(document),
                message: format!("owners.{owner}.values: {values_path:?}: the repository-relative path is malformed: {defect}"),
            });
            continue;
        }

        let surface = surface_places(
            &source_document(document),
            owner,
            BURN_SURFACE_DATUM,
            Some(surface_datum),
            refusals,
        );
        let excluded = excluded_patterns(
            &source_document(document),
            owner,
            BURN_EXCLUDE_DATUM,
            declaration.datum(BURN_EXCLUDE_DATUM),
            refusals,
        )
        .into_iter()
        .map(Exclusion::Declared)
        .collect();
        if pack_only && !mode.is_public_pack() {
            continue;
        }
        let Some((values, source, source_kind)) = effective_burn_values(
            root,
            values_path,
            &source_document(document),
            mode,
            refusals,
        ) else {
            continue;
        };
        let external = ExternalBurn::new(surface, excluded, values, source, source_kind);

        resolved = Some(external);
    }

    resolved
}

/// Validate the closed burn-policy vocabulary before selecting its execution mode.
fn burn_activation(
    declaration: &OwnerDeclaration,
    owner: &str,
    source_file: &str,
    refusals: &mut Vec<Refusal>,
) -> Option<bool> {
    let unknown: Vec<_> = declaration
        .data()
        .keys()
        .chain(declaration.selections().keys())
        .filter(|key| {
            !matches!(
                key.as_str(),
                "surface" | "values" | "exclude" | "activation"
            )
        })
        .collect();
    if !unknown.is_empty() || !declaration.selections().is_empty() {
        refusals.push(Refusal::Declaration {
            document: source_file.to_owned(),
            message: format!(
                "owners.{owner}: unknown fields or selections in burn policy: {unknown:?}"
            ),
        });
        return None;
    }
    match declaration.datum("activation") {
        None => Some(false),
        Some(OwnerDatum::Text(value)) if value == "public-pack" => Some(true),
        Some(_) => {
            refusals.push(Refusal::Declaration {
                document: source_file.to_owned(),
                message: format!("owners.{owner}.activation: expected the string public-pack"),
            });
            None
        }
    }
}

/// Require one datum from the external burn policy's owner table.
fn required_burn_datum<'a>(
    declaration: &'a OwnerDeclaration,
    owner: &str,
    key: &str,
    source_file: &str,
    refusals: &mut Vec<Refusal>,
) -> Option<&'a OwnerDatum> {
    let datum = declaration.datum(key);

    if datum.is_none() {
        refusals.push(Refusal::Declaration {
            document: source_file.to_owned(),
            message: format!("owners.{owner}.{key}: this burn policy requires the datum"),
        });
    }

    datum
}

/// Require one string datum from the external burn policy's owner table.
fn required_burn_text<'a>(
    declaration: &'a OwnerDeclaration,
    owner: &str,
    key: &str,
    source_file: &str,
    refusals: &mut Vec<Refusal>,
) -> Option<&'a str> {
    let datum = required_burn_datum(declaration, owner, key, source_file, refusals)?;

    match datum {
        OwnerDatum::Text(text) => Some(text),
        OwnerDatum::Publication(_) | OwnerDatum::Fields(_) => {
            refusals.push(Refusal::Declaration {
                document: source_file.to_owned(),
                message: format!("owners.{owner}.{key}: a document path is a string"),
            });

            None
        }
    }
}

/// Resolve and decode the repository document, or its public-pack fallback.
fn effective_burn_values(
    root: &Path,
    declared_path: &str,
    source_file: &str,
    mode: &SnapshotMode,
    refusals: &mut Vec<Refusal>,
) -> Option<(Vec<crate::burn::BurnValue>, String, BurnSourceKind)> {
    if let Err(defect) = BytePath::decode(declared_path) {
        refusals.push(Refusal::Declaration {
            document: source_file.to_owned(),
            message: format!(
                "values: {declared_path:?}: the repository-relative path is malformed: {defect}"
            ),
        });

        return None;
    }

    let repository_path = root.join(declared_path);

    match crate::observation::destination::read_text(root, &repository_path) {
        Ok(source) => decode_burn_values(
            &source,
            declared_path.to_owned(),
            BurnSourceKind::Repository,
            refusals,
        ),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound && mode.is_public_pack() => {
            let Some(external_path) = mode.burn_input() else {
                refusals.push(Refusal::MissingBurnDocument {
                    path: declared_path.to_owned(),
                });

                return None;
            };

            read_external_burn_values(root, external_path, refusals)
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            refusals.push(Refusal::MissingBurnDocument {
                path: declared_path.to_owned(),
            });

            None
        }
        Err(error) => {
            refusals.push(Refusal::UnreadableBurnDocument {
                path: declared_path.to_owned(),
                error: error.to_string(),
            });

            None
        }
    }
}

/// Read and validate a public-pack verifier input outside the repository tree.
fn read_external_burn_values(
    root: &Path,
    path: &Path,
    refusals: &mut Vec<Refusal>,
) -> Option<(Vec<crate::burn::BurnValue>, String, BurnSourceKind)> {
    let display = path.to_string_lossy().into_owned();
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            refusals.push(Refusal::MissingBurnDocument { path: display });

            return None;
        }
        Err(error) => {
            refusals.push(Refusal::UnreadableBurnDocument {
                path: display,
                error: error.to_string(),
            });

            return None;
        }
    };

    let resolved_root = std::fs::canonicalize(root);
    let resolved_input = std::fs::canonicalize(path);

    match (resolved_root, resolved_input) {
        (Ok(root), Ok(input)) if input.starts_with(&root) => {
            refusals.push(Refusal::BurnInputInsideTree { path: display });

            None
        }
        (Ok(_), Ok(_)) => decode_burn_values(&source, display, BurnSourceKind::External, refusals)
            .map(|(values, _, kind)| (values, path.to_string_lossy().into_owned(), kind)),
        (_, Err(error)) | (Err(error), _) => {
            refusals.push(Refusal::UnreadableBurnDocument {
                path: display,
                error: error.to_string(),
            });

            None
        }
    }
}

/// Decode one selected value document and translate its defect into a refusal.
fn decode_burn_values(
    source: &str,
    path: String,
    source_kind: BurnSourceKind,
    refusals: &mut Vec<Refusal>,
) -> Option<(Vec<crate::burn::BurnValue>, String, BurnSourceKind)> {
    match decode_external_values(source) {
        Ok(values) => Some((values, path, source_kind)),
        Err(BurnDocumentDefect::Malformed(message)) => {
            refusals.push(Refusal::MalformedBurnDocument { path, message });

            None
        }
        Err(BurnDocumentDefect::Empty) => {
            refusals.push(Refusal::EmptyBurnDocument { path });

            None
        }
    }
}

/// Read every policy document for the burn surface it declares, by its domain.
///
/// The surfaces are gathered over the union of the documents rather than out of a
/// privileged one, because which policies census a corpus is the corpus's to say
/// and a loader holding a list of them would be holding that answer twice. A
/// document declaring neither half is a document about something else and
/// contributes nothing here (´rule:lintcontracts:declarations´).
fn surface_parameters(
    documents: &BTreeMap<String, Declaration>,
    registered: &BTreeSet<String>,
    refusals: &mut Vec<Refusal>,
) -> BTreeMap<String, BurnSurface> {
    let mut surfaces = BTreeMap::new();

    for (namespace, declaration) in documents {
        let Some(domain) = namespace.strip_prefix(POLICY_NAMESPACE) else {
            continue;
        };

        for (owner, declared) in declaration.owners() {
            let prose = declared.datum(PROSE_DATUM);
            let code = declared.datum(CODE_DATUM);
            let exclude = declared.datum(BURN_EXCLUDE_DATUM);

            if prose.is_none() && code.is_none() {
                continue;
            }

            if !registered.contains(owner) {
                refusals.push(Refusal::Declaration {
                    document: source_document(declaration),
                    message: format!("{owner}: no such registered owner"),
                });

                continue;
            }

            let prose = surface_places(
                &source_document(declaration),
                owner,
                PROSE_DATUM,
                prose,
                refusals,
            );
            let code = surface_places(
                &source_document(declaration),
                owner,
                CODE_DATUM,
                code,
                refusals,
            );
            let excluded = excluded_patterns(
                &source_document(declaration),
                owner,
                BURN_EXCLUDE_DATUM,
                exclude,
                refusals,
            );

            if surfaces
                .insert(
                    domain.to_owned(),
                    BurnSurface::new(owner.clone(), prose, code).with_excluded(excluded),
                )
                .is_some()
            {
                refusals.push(Refusal::Declaration {
                    document: source_document(declaration),
                    message: String::from("two owners declare this policy's surface"),
                });
            }
        }
    }

    surfaces
}

/// The places one half of a declared surface opens with.
///
/// A surface is written as a pattern for the reason every reach in this surface
/// is: a run of alternatives is one statement rather than a list a reader has to
/// keep aligned, and the engine that compiles it is the engine that compiles the
/// partition beside it.
fn surface_places(
    namespace: &str,
    owner: &str,
    key: &str,
    datum: Option<&OwnerDatum>,
    refusals: &mut Vec<Refusal>,
) -> Vec<Place> {
    let Some(pattern) = owner_pattern(namespace, owner, key, datum, refusals) else {
        return Vec::new();
    };

    areas::places(&pattern)
}

/// Read one owner's surface or exclusion datum as a pattern.
fn owner_pattern(
    namespace: &str,
    owner: &str,
    key: &str,
    datum: Option<&OwnerDatum>,
    refusals: &mut Vec<Refusal>,
) -> Option<AbnfPattern> {
    let datum = datum?;

    let OwnerDatum::Text(source) = datum else {
        refusals.push(Refusal::Declaration {
            document: namespace.to_owned(),
            message: format!("owners.{owner}.{key}: a surface is a pattern"),
        });

        return None;
    };

    match AbnfPattern::parse(source) {
        Ok(pattern) => Some(pattern),
        Err(defect) => {
            refusals.push(Refusal::Declaration {
                document: namespace.to_owned(),
                message: format!("owners.{owner}.{key}: {source}: {defect}"),
            });

            None
        }
    }
}

/// The exact patterns a policy-local exclusion names.
///
/// Shortening a surface opening enlarges its reach, but shortening an
/// exclusion would omit paths its pattern does not admit and silently shrink
/// the census. Keep the compiled pattern for the path decision instead.
fn excluded_patterns(
    namespace: &str,
    owner: &str,
    key: &str,
    datum: Option<&OwnerDatum>,
    refusals: &mut Vec<Refusal>,
) -> Vec<AbnfPattern> {
    let Some(pattern) = owner_pattern(namespace, owner, key, datum, refusals) else {
        return Vec::new();
    };

    vec![pattern]
}

/// Carry decoded pattern rows into the file-path policy's own row type.
fn reference_rows(rows: &[PatternRow]) -> Vec<ReferenceRow> {
    rows.iter()
        .map(|row| ReferenceRow {
            name: row.name().to_owned(),
            pattern: row.pattern().clone(),
        })
        .collect()
}

/// Validate the owner list, returning the set every other row is checked against.
fn registered_owners(owners: &[String], refusals: &mut Vec<Refusal>) -> BTreeSet<String> {
    let mut registered = BTreeSet::new();

    for owner in owners {
        if Prefix::parse(owner).is_none() {
            refusals.push(Refusal::MalformedOwner {
                owner: owner.clone(),
            });
            continue;
        }

        if !registered.insert(owner.clone()) {
            refusals.push(Refusal::DuplicateRow {
                file: OWNERS_FILE,
                row: owner.clone(),
            });
        }
    }

    registered
}

fn classify_declaration_entries(
    entries: impl Iterator<Item = std::io::Result<(std::ffi::OsString, Option<std::io::Result<bool>>)>>,
) -> (BTreeSet<String>, Vec<Refusal>) {
    let mut present = BTreeSet::new();
    let mut refusals = Vec::new();
    let mut unknown = Vec::new();
    for entry in entries {
        match entry {
            Err(error) => refusals.push(Refusal::Unreadable {
                file: DIRECTORY.to_owned(),
                error: error.to_string(),
            }),
            Ok((_, Some(Err(error)))) => refusals.push(Refusal::Unreadable {
                file: "imports".to_owned(),
                error: error.to_string(),
            }),
            Ok((_, Some(Ok(true)))) => {}
            Ok((name, None)) if name.to_str().is_some_and(is_declared_member) => {
                present.insert(name.to_string_lossy().into_owned());
            }
            Ok((name, Some(Ok(false)) | None)) => unknown.push(display_name(&name)),
        }
    }
    unknown.sort();
    refusals.extend(
        unknown
            .into_iter()
            .map(|name| Refusal::UnknownMember { name }),
    );
    (present, refusals)
}

fn disjoint_imported_kinds(
    document: &crate::export::VersionedRegistryDocument,
    local_relation: &crate::export::KindRelation,
) -> Vec<String> {
    let (imported_relation, used) = match document {
        crate::export::VersionedRegistryDocument::V1(value) => (
            &value.kinds,
            value
                .labels
                .iter()
                .map(|label| label.kind.as_str())
                .collect::<BTreeSet<_>>(),
        ),
        crate::export::VersionedRegistryDocument::V2(value) => (
            &value.kinds,
            value
                .labels
                .iter()
                .map(|label| label.kind.as_str())
                .collect::<BTreeSet<_>>(),
        ),
    };
    used.into_iter().filter_map(|kind| {
        let names = |relation: &crate::export::KindRelation| relation.environments.iter()
            .chain(&relation.extensions)
            .filter(|entry| entry.kind == kind)
            .map(|entry| entry.environment.clone())
            .collect::<BTreeSet<_>>();
        let imported = names(imported_relation);
        let local = names(local_relation);
        (!imported.is_empty() && !local.is_empty() && imported.is_disjoint(&local)).then(|| {
            format!(
                "kind {kind} has imported environment names [{}] and local environment names [{}]; add an extensions row {{ environment = \"{}\", kind = \"{kind}\" }} to .linter/environments.toml, or use a compatible registry",
                imported.iter().cloned().collect::<Vec<_>>().join(", "),
                local.iter().cloned().collect::<Vec<_>>().join(", "),
                imported.iter().next().cloned().unwrap_or_default()
            )
        })
    }).collect()
}

/// Read every external registry before the snapshot can be accepted.
#[expect(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "imports validate the complete owner roster and its local roles together"
)]
fn imported_rows(
    root: &Path,
    rows: &[RawImportRow],
    registered: &BTreeSet<String>,
    root_owner: &str,
    partitions: &[OwnerRow],
    non_participating: &[NonParticipatingOwner],
    nested: &[NestedCorpus],
    policies: &[RawPair],
    kinds: &crate::export::KindRelation,
    refusals: &mut Vec<Refusal>,
) -> BTreeMap<String, NormalizedImport> {
    let mut normalized: BTreeMap<String, NormalizedImport> = BTreeMap::new();
    for (index, row) in rows.iter().enumerate() {
        if let Some(owner) = &row.owner {
            let registry_literal = toml::Value::String(row.registry.clone()).to_string();
            let owner_literal = toml::Value::String(owner.clone()).to_string();
            refusals.push(Refusal::Retired {
                file: OWNERS_FILE,
                relation: Some("imports"),
                pair: None,
                rows: vec![index + 1],
                key: "owner",
                replacement: format!("replace the row with {{ registry = {registry_literal}, renames = {{ {owner} = {owner_literal} }} }}. The rename key {owner} asserts that the exporting repository's registry exports {owner}. The new form also accepts version-two registries. Update any template that generates this file, and keep the owner's registration and `may_cite` edges. Before conversion, delete imported-owner policy activations, `non_participating` attachments, and their list tables."),
            });
            continue;
        }
        let path = Path::new(&row.registry);
        if row.registry.is_empty()
            || !path
                .components()
                .all(|part| matches!(part, std::path::Component::Normal(_)))
        {
            refusals.push(Refusal::ImportedRegistry {
                owner: String::new(),
                registry: row.registry.clone(),
                problem: "registry path must stay under the repository root".to_owned(),
            });
            continue;
        }
        let loaded = (|| {
            let path = crate::observation::destination::read_file(root, &root.join(path))
                .map_err(|error| format!("unreadable registry: {error}"))?;
            let text = std::fs::read_to_string(path)
                .map_err(|error| format!("unreadable registry: {error}"))?;
            let document = crate::export::VersionedRegistryDocument::parse(&text)?;
            Ok(document)
        })();
        match loaded {
            Ok(document) => {
                let problems = disjoint_imported_kinds(&document, kinds);
                if !problems.is_empty() {
                    refusals.extend(problems.into_iter().map(|problem| Refusal::ImportedKind {
                        registry: row.registry.clone(),
                        problem,
                    }));
                    continue;
                }
                let (local_owners, source_prefix) = match &document {
                    crate::export::VersionedRegistryDocument::V1(value) => {
                        (vec![value.source.owner.clone()], None)
                    }
                    crate::export::VersionedRegistryDocument::V2(value) => (
                        value.source.owners.clone(),
                        Some(value.source.export_prefix.as_str()),
                    ),
                };
                let unknown_keys: Vec<_> = row
                    .renames
                    .keys()
                    .filter(|name| !local_owners.contains(name))
                    .collect();
                if !unknown_keys.is_empty() {
                    refusals.push(Refusal::ImportedRegistry {
                        owner: String::new(),
                        registry: row.registry.clone(),
                        problem: format!(
                            "unknown rename keys {}; available local owners: {}",
                            unknown_keys
                                .iter()
                                .map(|name| name.as_str())
                                .collect::<Vec<_>>()
                                .join(", "),
                            local_owners.join(", ")
                        ),
                    });
                    continue;
                }
                if row
                    .prefix
                    .as_deref()
                    .is_some_and(|prefix| crate::label::Prefix::parse(prefix).is_none())
                {
                    refusals.push(Refusal::ImportedRegistry {
                        owner: String::new(),
                        registry: row.registry.clone(),
                        problem: format!(
                            "invalid import prefix {}. {PREFIX_HELP}",
                            row.prefix.as_deref().unwrap_or_default()
                        ),
                    });
                    continue;
                }
                if let Some((source_owner, effective)) = row
                    .renames
                    .iter()
                    .find(|(_, effective)| crate::label::Prefix::parse(effective).is_none())
                {
                    refusals.push(Refusal::ImportedRegistry {
                        owner: effective.clone(),
                        registry: row.registry.clone(),
                        problem: format!(
                            "source owner {source_owner}, effective owner {effective}: invalid alias prefix {effective}. {PREFIX_HELP}"
                        ),
                    });
                    continue;
                }
                if row.partition.is_some() {
                    let owners = local_owners
                        .iter()
                        .map(|source_owner| {
                            row.renames.get(source_owner).cloned().unwrap_or_else(|| {
                                row.prefix.as_deref().or(source_prefix).map_or_else(
                                    || source_owner.clone(),
                                    |prefix| format!("{prefix}-{source_owner}"),
                                )
                            })
                        })
                        .collect::<Vec<_>>();
                    refusals.push(Refusal::ImportedPartition {
                        owner: owners.join(", "),
                    });
                    continue;
                }
                let mut row_names = BTreeSet::new();
                for source_owner in &local_owners {
                    let effective = row.renames.get(source_owner).cloned().unwrap_or_else(|| {
                        row.prefix.as_deref().or(source_prefix).map_or_else(
                            || source_owner.clone(),
                            |prefix| format!("{prefix}-{source_owner}"),
                        )
                    });
                    if partitions.iter().any(|part| part.owner == effective) {
                        refusals.push(Refusal::ImportedRegistry {
                            owner: effective.clone(), registry: row.registry.clone(),
                            problem: format!("source owner {source_owner}, effective owner {effective} claims a local partition row"),
                        });
                        continue;
                    }
                    let problem = if crate::label::Prefix::parse(&effective).is_none() {
                        Some(format!(
                            "invalid effective owner prefix {effective}. {PREFIX_HELP}"
                        ))
                    } else if !registered.contains(&effective) {
                        Some("effective owner is not registered in owners".to_owned())
                    } else if !row_names.insert(effective.clone()) {
                        Some(format!(
                            "effective owner collides with another source owner in registry {}",
                            row.registry
                        ))
                    } else if let Some(previous) = normalized.get(&effective) {
                        Some(format!(
                            "effective owner collides with source owner {} in registry {}",
                            previous.source_owner, previous.registry
                        ))
                    } else if effective == root_owner {
                        Some("effective owner claims the local root_owner role".to_owned())
                    } else if non_participating.iter().any(|part| part.owner == effective) {
                        Some("effective owner claims a local non_participating row".to_owned())
                    } else if nested.iter().any(|part| part.owner == effective) {
                        Some("nested rows require a local owner for the child partition; use a separate imported alias for external definitions".to_owned())
                    } else if policies.iter().any(|part| part.owner == effective) {
                        Some("effective owner claims a local policy activation row".to_owned())
                    } else {
                        None
                    };
                    if let Some(problem) = problem {
                        refusals.push(Refusal::ImportedRegistry {
                            owner: effective.clone(), registry: row.registry.clone(),
                            problem: format!("source owner {source_owner}, effective owner {effective}: {problem}"),
                        });
                        continue;
                    }
                    let labels = match &document {
                        crate::export::VersionedRegistryDocument::V1(value) => value.labels.clone(),
                        crate::export::VersionedRegistryDocument::V2(value) => value
                            .labels
                            .iter()
                            .filter(|label| label.owner == *source_owner)
                            .map(|label| crate::export::LabelRow {
                                label: label.label.clone(),
                                head: label.head.clone(),
                                kind: label.kind.clone(),
                                file: label.file.clone(),
                            })
                            .collect(),
                    };
                    normalized.insert(
                        effective,
                        NormalizedImport {
                            source_owner: source_owner.clone(),
                            registry: row.registry.clone(),
                            labels,
                        },
                    );
                }
            }
            Err(problem) => refusals.push(Refusal::ImportedRegistry {
                owner: String::new(),
                registry: row.registry.clone(),
                problem,
            }),
        }
    }
    normalized
}

/// Validate one named owner-and-pattern relation.
///
/// A partition's rows name its parts, so the name is required, held to the
/// declared-name grammar, and unique in the relation: two parts answering to one
/// name make the report that names the part unreadable, exactly as two identical
/// rows do.
fn owner_rows(
    rows: &[RawOwnerRow],
    relation: &'static str,
    registered: &BTreeSet<String>,
    refusals: &mut Vec<Refusal>,
) -> Vec<OwnerRow> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();
    let mut named = BTreeSet::new();

    for row in rows {
        let Some(name) = row.name.clone() else {
            refusals.push(Refusal::NamelessRow {
                file: OWNERS_FILE,
                relation,
                row: format!("{} : {}", row.owner, row.pattern),
            });

            continue;
        };

        if !is_declared_name(&name) {
            refusals.push(Refusal::MalformedRowName {
                file: OWNERS_FILE,
                relation,
                name,
            });

            continue;
        }

        if !named.insert(name.clone()) {
            refusals.push(Refusal::DuplicateRow {
                file: OWNERS_FILE,
                row: format!("{relation}: {name}"),
            });

            continue;
        }

        if !registered.contains(&row.owner) {
            refusals.push(Refusal::UnknownOwner {
                file: OWNERS_FILE.to_owned(),
                owner: row.owner.clone(),
            });

            continue;
        }

        let pattern = match AbnfPattern::parse(&row.pattern) {
            Ok(pattern) => pattern,
            Err(defect) => {
                refusals.push(Refusal::MalformedPattern {
                    file: OWNERS_FILE,
                    pattern: row.pattern.clone(),
                    message: defect.to_string(),
                });

                continue;
            }
        };

        if !seen.insert((row.owner.clone(), pattern.source().to_owned())) {
            refusals.push(Refusal::DuplicateRow {
                file: OWNERS_FILE,
                row: format!("{relation}: {} : {}", row.owner, pattern),
            });

            continue;
        }

        parsed.push(OwnerRow {
            name,
            owner: row.owner.clone(),
            pattern,
        });
    }

    parsed
}

/// Validate the declared may-cite relation's shape.
///
/// The relation states the reach an owner has to *other* owners. Its reach to
/// itself is not among the things a declaration can say, because it does not
/// follow from any row: an owner is its own corpus, and there is no arrangement
/// of this file under which it stops being one. A row saying so is refused
/// rather than absorbed, so that what the file contains is the set of decisions
/// somebody actually made.
fn reach_rows(
    rows: &[RawReachRow],
    registered: &BTreeSet<String>,
    refusals: &mut Vec<Refusal>,
) -> Vec<ReachRow> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();

    for row in rows {
        for owner in [&row.owner, &row.target] {
            if !registered.contains(owner) {
                refusals.push(Refusal::UnknownOwner {
                    file: OWNERS_FILE.to_owned(),
                    owner: owner.clone(),
                });
            }
        }

        if row.owner == row.target {
            refusals.push(Refusal::SelfReach {
                owner: row.owner.clone(),
            });

            continue;
        }

        if !seen.insert((row.owner.clone(), row.target.clone())) {
            refusals.push(Refusal::DuplicateRow {
                file: OWNERS_FILE,
                row: format!("may_cite: {} : {}", row.owner, row.target),
            });

            continue;
        }

        parsed.push(ReachRow {
            owner: row.owner.clone(),
            target: row.target.clone(),
        });
    }

    parsed
}

/// Validate the declared environment relation's shape.
fn environment_rows(
    rows: &[RawEnvironmentRow],
    refusals: &mut Vec<Refusal>,
) -> Vec<EnvironmentRow> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();

    for row in rows {
        if !is_environment_name(&row.environment) {
            refusals.push(Refusal::MalformedEnvironment {
                environment: row.environment.clone(),
            });

            continue;
        }

        if !is_kind_token(&row.kind) {
            refusals.push(Refusal::MalformedKind {
                kind: row.kind.clone(),
            });

            continue;
        }

        if !seen.insert((row.environment.clone(), row.kind.clone())) {
            refusals.push(Refusal::DuplicateRow {
                file: ENVIRONMENTS_FILE,
                row: format!("{} : {}", row.environment, row.kind),
            });

            continue;
        }

        parsed.push(EnvironmentRow {
            environment: row.environment.clone(),
            kind: row.kind.clone(),
        });
    }

    parsed
}

/// Validate one declared set of reserved kind tokens.
fn reserved_kind_set(
    kinds: &[String],
    relation: &str,
    refusals: &mut Vec<Refusal>,
) -> BTreeSet<String> {
    let mut parsed = BTreeSet::new();

    for kind in kinds {
        if !is_kind_token(kind) {
            refusals.push(Refusal::MalformedKind { kind: kind.clone() });

            continue;
        }

        if !parsed.insert(kind.clone()) {
            refusals.push(Refusal::DuplicateRow {
                file: ENVIRONMENTS_FILE,
                row: format!("{relation}: {kind}"),
            });
        }
    }

    parsed
}

/// Whether an environment name is a nonempty name with no edge whitespace or line break.
fn is_environment_name(name: &str) -> bool {
    !name.is_empty() && name.trim() == name && !name.contains(['\n', '\r'])
}

/// Whether a kind token is a word of the label grammar.
fn is_kind_token(kind: &str) -> bool {
    !kind.is_empty()
        && kind
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit())
}

/// Validate the activation pairs against the owner list and this binary's catalog.
fn activation_pairs(
    root: &Path,
    rows: &[RawPair],
    registered: &BTreeSet<String>,
    refusals: &mut Vec<Refusal>,
) -> (Vec<Pair>, Vec<DeferredPolicy>) {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut deferred = Vec::new();
    let mut seen = BTreeSet::new();

    for row in rows {
        if !registered.contains(&row.owner) {
            refusals.push(Refusal::UnknownOwner {
                file: POLICIES_FILE.to_owned(),
                owner: row.owner.clone(),
            });

            continue;
        }

        if !is_policy_identifier(&row.policy) {
            refusals.push(Refusal::MalformedPolicy {
                file: POLICIES_FILE,
                policy: row.policy.clone(),
            });

            continue;
        }

        if catalogued(&row.policy).is_none() && row.programme.is_none() {
            refusals.push(Refusal::UnknownPolicy {
                file: POLICIES_FILE,
                policy: row.policy.clone(),
            });

            continue;
        }

        let pair = Pair::singleton(row.owner.clone(), row.policy.clone());

        if !seen.insert(pair.clone()) {
            refusals.push(Refusal::DuplicateRow {
                file: POLICIES_FILE,
                row: pair.to_string(),
            });

            continue;
        }

        if let Some(value) = &row.programme {
            match repository_programme(root, row, value) {
                Ok(programme) => deferred.push(DeferredPolicy {
                    owner: row.owner.clone(),
                    policy: row.policy.clone(),
                    package: programme.package,
                    binary: programme.binary,
                }),
                Err(message) => refusals.push(Refusal::Malformed {
                    file: POLICIES_FILE,
                    message: format!("{pair}: {message}"),
                }),
            }
        } else {
            parsed.push(pair);
        }
    }

    (parsed, deferred)
}

fn repository_programme(
    root: &Path,
    row: &RawPair,
    value: &toml::Value,
) -> Result<Programme, String> {
    let programme: Programme = value.clone().try_into().map_err(|_| {
        String::from(
            "malformed programme; expected { package = \"packages/NAME\", binary = \"NAME\" }",
        )
    })?;
    if catalogued(&row.policy).is_some() {
        return Err(String::from(
            "programme cannot claim a policy this binary catalogues",
        ));
    }
    if programme.binary.trim().is_empty() {
        return Err(String::from("programme binary must not be empty"));
    }
    let package = &programme.package;
    let normal = !package.is_empty()
        && package
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..");
    let prefix = format!("{package}/");
    let tracked = superloop_publication_profile::tracked_paths(root).map_err(|_| {
        format!(
            "programme package {package:?}: cannot enumerate the repository's tracked paths required by the tracked-directory check"
        )
    })?;
    let inside = root
        .canonicalize()
        .ok()
        .zip(root.join(package).canonicalize().ok())
        .is_some_and(|(root, directory)| directory.starts_with(root));
    if !normal
        || !inside
        || !root.join(package).is_dir()
        || !tracked.iter().any(|path| path.starts_with(&prefix))
    {
        return Err(format!(
            "programme package {package:?} is not a tracked directory of the repository"
        ));
    }
    Ok(programme)
}

/// Read lists, validating only the outer shape of deferred rows.
///
/// # Errors
/// Returns the document or shape refusal without decoding deferred row contents.
fn read_list_document(
    surface: &SurfaceAst,
    deferred: &[DeferredPolicy],
    refusals: &mut Vec<Refusal>,
) -> Option<crate::surface::ListDocument> {
    let table = read_ast_file::<toml::Table>(surface, LISTS_FILE, refusals)?;
    let table = if deferred.is_empty() {
        table
    } else {
        match catalogued_list_table(surface, deferred) {
            Ok(table) => table,
            Err(messages) => {
                refusals.extend(messages.into_iter().map(|message| Refusal::Declaration {
                    document: LISTS_FILE.to_owned(),
                    message,
                }));
                return None;
            }
        }
    };
    match crate::surface::ListDocument::decode(toml::Value::Table(table)) {
        Ok(lists) => Some(lists),
        Err(defects) => {
            for defect in defects {
                match defect.issue {
                    crate::surface::ListIssue::RetiredAllowances(rows) => {
                        refusals.push(Refusal::Retired {
                            file: LISTS_FILE,
                            relation: Some("allowances"),
                            pair: Some(Pair {
                                owner: defect.owner,
                                policy: defect.policy,
                                family: defect.family,
                            }),
                            rows,
                            key: "fingerprint",
                            replacement: crate::surface::RETIRED_ALLOWANCES_REPAIR.to_owned(),
                        });
                    }
                    crate::surface::ListIssue::Malformed(message) => {
                        let context = if defect.owner.is_empty() {
                            String::new()
                        } else {
                            format!("{} : {}: ", defect.owner, defect.policy)
                        };
                        let family = defect
                            .family
                            .map_or_else(String::new, |name| format!("family {name}: "));
                        refusals.push(Refusal::Declaration {
                            document: LISTS_FILE.to_owned(),
                            message: format!("{context}{family}{message}"),
                        });
                    }
                }
            }
            None
        }
    }
}

pub fn catalogued_list_table(
    surface: &SurfaceAst,
    deferred: &[DeferredPolicy],
) -> Result<toml::Table, Vec<String>> {
    let mut table = surface
        .document(LISTS_FILE)
        .ok_or_else(|| vec![String::from("missing lists document")])?
        .table()
        .map_err(|error| vec![error.to_owned()])?
        .clone();
    let mut errors = Vec::new();
    for row in deferred {
        let owner = table
            .get_mut(&row.owner)
            .and_then(toml::Value::as_table_mut);
        let list = owner.and_then(|owner| owner.remove(&row.policy));
        let valid = list
            .as_ref()
            .and_then(toml::Value::as_table)
            .is_some_and(|list| {
                list.len() == 1
                    && ["path_counts", "allowances"].iter().any(|field| {
                        list.get(*field)
                            .and_then(toml::Value::as_array)
                            .is_some_and(|rows| rows.iter().all(toml::Value::is_table))
                    })
            });
        if !valid {
            errors.push(format!(
                "{} : {}: deferred list must be a table with path_counts or allowances rows",
                row.owner, row.policy
            ));
        }
    }
    if errors.is_empty() {
        Ok(table)
    } else {
        Err(errors)
    }
}

/// The format prefix a ratchet key's middle component is relative to.
///
/// The validated list namespace supplies the prefix shared by policy instances,
/// so the shorter key form is independent of the adopting corpus
/// (´rule:lintcontracts:declarations´).
fn corpus_prefix(namespace: &str) -> Option<&str> {
    let (prefix, _own) = namespace.rsplit_once('.')?;

    (!prefix.is_empty()).then_some(prefix)
}

/// Read and validate the list namespace from the already-parsed surface tree.
fn list_namespace_from_ast(surface: &SurfaceAst, refusals: &mut Vec<Refusal>) -> String {
    let namespace = surface
        .document(LISTS_FILE)
        .and_then(|document| document.table().ok())
        .and_then(|table| {
            table
                .get("namespace")
                .and_then(toml::Value::as_str)
                .map(ToOwned::to_owned)
        });

    if let Some(actual) = &namespace
        && actual != LISTS_NAMESPACE
    {
        refusals.push(Refusal::Declaration {
            document: LISTS_FILE.to_owned(),
            message: format!("unknown lists namespace: {actual}; expected {LISTS_NAMESPACE}"),
        });
    }

    namespace.unwrap_or_default()
}

/// Every deployment the instance documents declare, by the key that names it.
///
/// A deployment is a set entry of a document whose set type this binary
/// catalogues a program for, keyed as a ratchet key spells it: the document's
/// namespace relative to the format prefix, then the entry. Which entries exist is
/// the corpus's to say, so nothing here is compiled but the map from set type to
/// program (´rule:lintcontracts:declarations´).
fn deployments(
    documents: &BTreeMap<String, Declaration>,
    prefix: Option<&str>,
) -> BTreeMap<(String, String), String> {
    let mut deployed = BTreeMap::new();

    for (namespace, declaration) in documents {
        let relative = prefix
            .and_then(|prefix| namespace.strip_prefix(prefix))
            .map_or_else(
                || namespace.clone(),
                |rest| rest.trim_start_matches('.').to_owned(),
            );

        for (set, declared) in declaration.sets() {
            if set == "refused" {
                continue;
            }
            let Some(program) = program_of(set) else {
                continue;
            };

            for entry in declared.entries().keys() {
                deployed.insert((relative.clone(), entry.clone()), program.to_owned());
            }
        }
    }

    deployed
}

/// The program a ratchet key names, where the surface declares one.
///
/// A key naming no set entry names a program outright; a key naming one names a
/// deployment, and the deployments are what the instance documents declared.
fn keyed_program(pair: &Pair, deployed: &BTreeMap<(String, String), String>) -> Option<String> {
    pair.family.as_ref().map_or_else(
        || catalogued(&pair.policy).map(|policy| policy.name.to_owned()),
        |entry| deployed.get(&(pair.policy.clone(), entry.clone())).cloned(),
    )
}

/// Validate the list tables against the activations and the codecs their programs select.
///
/// Two directions, as they always were, and the relation between them has widened
/// by exactly what the ratified grammar widened: an activation is covered by at
/// least one key rather than by exactly one, because a program acting on a
/// declared set acts once per entry the corpus deployed and each of those
/// deployments earns a ratchet of its own (´rule:lintcontracts:declarations´).
fn list_tables(
    raw: &BTreeMap<String, BTreeMap<String, crate::surface::ListEntry>>,
    registered: &BTreeSet<String>,
    policies: &[Pair],
    deployed: &BTreeMap<(String, String), String>,
    partitions: &[OwnerRow],
    refusals: &mut Vec<Refusal>,
) -> BTreeMap<Pair, Rows> {
    let activated: BTreeSet<&Pair> = policies.iter().collect();
    let mut tables = BTreeMap::new();
    let mut covered: BTreeSet<Pair> = BTreeSet::new();

    for (owner, per_policy) in raw {
        if !registered.contains(owner) {
            refusals.push(Refusal::UnknownOwner {
                file: LISTS_FILE.to_owned(),
                owner: owner.clone(),
            });

            continue;
        }

        for (policy, entry) in per_policy {
            // One list stands at a program this corpus deploys once and one table
            // of lists stands at a document whose entries it deploys several
            // times, so both shapes reduce to the same question asked once per
            // key: the entry is part of the key rather than a column inside a
            // shared table.
            let lists: Vec<(Option<String>, &crate::surface::ListTable)> = match entry {
                crate::surface::ListEntry::Singleton(list) => vec![(None, list)],
                crate::surface::ListEntry::Instanced(entries) => entries
                    .iter()
                    .map(|(entry, list)| (Some(entry.clone()), list))
                    .collect(),
            };

            for (family, list) in lists {
                if policy == "labels.refused-patterns" && family.is_some() {
                    refusals.push(Refusal::Declaration {
                        document: LISTS_FILE.to_owned(),
                        message: format!("{owner}.{policy}: family lists are unavailable; use the singleton allowance table"),
                    });
                    continue;
                }
                let pair = Pair {
                    owner: owner.clone(),
                    policy: policy.clone(),
                    family,
                };

                let Some(program) = keyed_program(&pair, deployed) else {
                    refusals.push(if is_policy_identifier(policy) || pair.family.is_some() {
                        Refusal::UnknownPolicy {
                            file: LISTS_FILE,
                            policy: pair.to_string(),
                        }
                    } else {
                        Refusal::MalformedPolicy {
                            file: LISTS_FILE,
                            policy: policy.clone(),
                        }
                    });

                    continue;
                };

                let activation = Pair::singleton(owner.clone(), program.clone());

                if !activated.contains(&activation) {
                    refusals.push(Refusal::OrphanList { pair });

                    continue;
                }

                let Some(catalogued) = catalogued(&program) else {
                    continue;
                };

                let Some(rows) = codec_rows(
                    &pair,
                    &program,
                    catalogued.codec,
                    list,
                    partitions,
                    refusals,
                ) else {
                    continue;
                };

                covered.insert(activation);
                tables.insert(pair, rows);
            }
        }
    }

    for pair in policies {
        if !covered.contains(pair) {
            refusals.push(Refusal::UnpairedPolicy { pair: pair.clone() });
        }
    }

    tables
}

/// Read one list table in the codec its policy selects, refusing every other shape.
fn codec_rows(
    pair: &Pair,
    program: &str,
    codec: Codec,
    list: &crate::surface::ListTable,
    partitions: &[OwnerRow],
    refusals: &mut Vec<Refusal>,
) -> Option<Rows> {
    let written: Vec<&'static str> = [
        (list.allowances.is_some(), Codec::Fingerprint),
        (list.path_counts.is_some(), Codec::PathCount),
        (list.paths.is_some(), Codec::PathSet),
    ]
    .into_iter()
    .filter(|(present, _codec)| *present)
    .map(|(_present, codec)| codec.field())
    .collect();

    let found = match written.as_slice() {
        [field] => *field,
        [] => "nothing",
        _ => "several",
    };

    match (codec, &list.allowances, &list.path_counts, &list.paths) {
        (Codec::Fingerprint, Some(rows), None, None) => {
            Some(Rows::Allowances(allowance_rows(pair, rows, refusals)))
        }
        (Codec::PathCount, None, Some(rows), None) => Some(Rows::PathCounts(path_count_rows(
            pair, program, rows, partitions, refusals,
        ))),
        (Codec::PathSet, None, None, Some(rows)) => Some(Rows::Paths(path_rows(
            pair, program, rows, partitions, refusals,
        ))),
        _ => {
            refusals.push(Refusal::WrongCodec {
                pair: pair.clone(),
                expected: codec,
                found: found.to_owned(),
            });

            None
        }
    }
}

/// Validate one typed allowance list.
fn allowance_rows(
    pair: &Pair,
    rows: &[crate::surface::AllowanceRow],
    refusals: &mut Vec<Refusal>,
) -> Vec<Allowance> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();

    for (index, row) in rows.iter().enumerate() {
        let identity = format!("{} {:?}", row.subject.finding, row.subject.fields);

        let Some(maximum) = positive(row.maximum) else {
            refusals.push(Refusal::NonPositiveMaximum {
                row: format!("{pair}: allowance row {}: {identity}", index + 1),
            });

            continue;
        };

        if !seen.insert(row.subject.clone()) {
            refusals.push(Refusal::DuplicateRow {
                file: LISTS_FILE,
                row: format!("{pair}: allowance row {}: {identity}", index + 1),
            });

            continue;
        }

        parsed.push(Allowance {
            subject: row.subject.clone(),
            maximum,
        });
    }

    parsed.sort();
    parsed
}

/// Validate one path-count list.
///
/// A row is held to owner containment exactly when its policy divides the owner
/// partition. A census declared over the corpus root does not: it reaches every
/// share at once, so its ratchet is one repository-wide artifact filed under the
/// owner who activated it, and holding each of its rows to that owner's
/// attribution would refuse the very table the census earned
/// (´rule:lintcontracts:ownership´).
fn path_count_rows(
    pair: &Pair,
    program: &str,
    rows: &[crate::surface::PathCountRow],
    partitions: &[OwnerRow],
    refusals: &mut Vec<Refusal>,
) -> Vec<PathCount> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();

    for row in rows {
        let path = match BytePath::decode(&row.path) {
            Ok(path) => path,
            Err(defect) => {
                refusals.push(Refusal::MalformedPath {
                    pair: pair.clone(),
                    path: row.path.clone(),
                    defect,
                });

                continue;
            }
        };

        let Some(maximum) = positive(row.maximum) else {
            refusals.push(Refusal::NonPositiveMaximum {
                row: format!("{pair}: {}", path.display()),
            });

            continue;
        };

        if row
            .kept
            .as_ref()
            .is_some_and(|reason| reason.trim().is_empty())
        {
            refusals.push(Refusal::Malformed {
                file: LISTS_FILE,
                message: format!("{pair}: {}: a kept reason is non-empty", path.display()),
            });

            continue;
        }

        if !seen.insert(path.clone()) {
            refusals.push(Refusal::DuplicateRow {
                file: LISTS_FILE,
                row: format!("{pair}: {}", path.display()),
            });

            continue;
        }

        if !spans_corpus(program) && !attributed_to(&path, &pair.owner, partitions) {
            refusals.push(Refusal::OwnerPathMismatch {
                pair: pair.clone(),
                path: path.display(),
            });

            continue;
        }

        parsed.push(PathCount {
            path,
            maximum,
            kept: row.kept.clone(),
        });
    }

    parsed.sort();
    parsed
}

/// Validate one path-set list.
///
/// A row is a bare path and carries no ceiling, because the identity holds at
/// most one violation and a ceiling that could only ever be one would encode
/// nothing. The path is held to the same two rules a path-count row's is: it
/// decodes canonically, and it is filed under the owner the inclusion relation
/// attributes it to.
fn path_rows(
    pair: &Pair,
    program: &str,
    rows: &[String],
    partitions: &[OwnerRow],
    refusals: &mut Vec<Refusal>,
) -> Vec<BytePath> {
    let mut parsed = Vec::with_capacity(rows.len());
    let mut seen = BTreeSet::new();

    for row in rows {
        let path = match BytePath::decode(row) {
            Ok(path) => path,
            Err(defect) => {
                refusals.push(Refusal::MalformedPath {
                    pair: pair.clone(),
                    path: row.clone(),
                    defect,
                });

                continue;
            }
        };

        if !seen.insert(path.clone()) {
            refusals.push(Refusal::DuplicateRow {
                file: LISTS_FILE,
                row: format!("{pair}: {}", path.display()),
            });

            continue;
        }

        if !spans_corpus(program) && !attributed_to(&path, &pair.owner, partitions) {
            refusals.push(Refusal::OwnerPathMismatch {
                pair: pair.clone(),
                path: path.display(),
            });

            continue;
        }

        parsed.push(path);
    }

    parsed.sort();
    parsed
}

/// Validate explicit abstention without weakening any other owner's prose admission.
fn non_participating_owners(
    rows: &[NonParticipatingOwner],
    registered: &BTreeSet<String>,
    policies: &[Pair],
    deferred: &[DeferredPolicy],
    refusals: &mut Vec<Refusal>,
) -> Vec<NonParticipatingOwner> {
    let mut seen = BTreeSet::new();
    for row in rows {
        let problem = if !registered.contains(&row.owner) {
            Some("owner must be registered")
        } else if !seen.insert(&row.owner) {
            Some("owner must occur only once")
        } else if row.reason.trim().is_empty() {
            Some("reason must not be empty")
        } else if policies
            .iter()
            .any(|pair| pair.owner == row.owner && pair.policy.starts_with("labels."))
            || deferred
                .iter()
                .any(|pair| pair.owner == row.owner && pair.policy.starts_with("labels."))
        {
            Some("owner must activate no labels.* policy")
        } else {
            None
        };
        if let Some(problem) = problem {
            refusals.push(Refusal::Malformed {
                file: OWNERS_FILE,
                message: format!("non_participating owner {}: {problem}", row.owner),
            });
        }
    }
    rows.to_vec()
}

/// Validate the evidence behind each independently checked nested corpus.
fn nested_corpora(
    root: &Path,
    rows: &[NestedCorpus],
    registered: &BTreeSet<String>,
    partitions: &[OwnerRow],
    imports: &[RawImportRow],
    normalized_imports: &BTreeMap<String, NormalizedImport>,
    refusals: &mut Vec<Refusal>,
) -> Vec<NestedCorpus> {
    let mut nested = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        let imported = normalized_imports.contains_key(&row.owner)
            || imports.iter().any(|import| import.owner.as_deref() == Some(row.owner.as_str()))
            || imports.iter().any(|import| import.renames.values().any(|name| name == &row.owner))
            || refusals.iter().any(|refusal| matches!(refusal, Refusal::ImportedRegistry { owner, .. } if owner == &row.owner));
        let problem = if imported {
            continue;
        } else if !registered.contains(&row.owner) {
            Some("owner is not registered")
        } else if let Err(problem) = nested_directory(root, row, partitions) {
            Some(problem)
        } else if row.reason.trim().is_empty() {
            Some("reason must not be empty")
        } else {
            None
        };
        if let Some(problem) = problem {
            refusals.push(Refusal::Malformed {
                file: OWNERS_FILE,
                message: format!(
                    "nested[{}] (owner {}, root {}): {problem}",
                    index + 1,
                    row.owner,
                    row.root
                ),
            });
        } else {
            let nested_root = root.join(&row.root);
            // The nested loader distinguishes an absent checkout from a
            // checkout whose declaration directory is missing.
            if let Err(error) = crate::observation::destination::read_path(root, &nested_root)
                && error.kind() != std::io::ErrorKind::NotFound
            {
                refusals.push(Refusal::Malformed {
                    file: OWNERS_FILE,
                    message: error.to_string(),
                });
                continue;
            }
            match configuration(&nested_root) {
                Configuration::Present(_) => {
                    nested.push(row.clone());
                }
                Configuration::Refused(child) => refusals.push(Refusal::Nested {
                    row: index + 1,
                    owner: row.owner.clone(),
                    root: row.root.clone(),
                    refusals: child,
                }),
            }
        }
    }
    nested
}

fn nested_directory(
    root: &Path,
    row: &NestedCorpus,
    partitions: &[OwnerRow],
) -> Result<(), &'static str> {
    const DIRECTORY: &str =
        "root must be a normalized relative directory inside the owner's partitions";
    if row.root.is_empty()
        || row
            .root
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
        || Path::new(&row.root).is_absolute()
    {
        return Err(DIRECTORY);
    }
    let Ok(base) = root.canonicalize() else {
        return Err("cannot resolve the repository directory");
    };
    // Check every existing component. A tracked but absent checkout must
    // receive a restoration diagnostic without following any alias outside.
    let mut directory = base.clone();
    for component in row.root.split('/') {
        directory.push(component);
        match std::fs::symlink_metadata(&directory) {
            Ok(metadata) if metadata.is_dir() => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => break,
            Err(_) => return Err("cannot inspect a directory in the nested root"),
            Ok(_) => return Err(DIRECTORY),
        }
    }
    let (tracked, findings) = crate::plan::git_tracked(&base);
    let prefix = format!("{}/", row.root);
    if !findings.is_empty() {
        return Err("cannot enumerate the repository's tracked paths for the nested root");
    }
    let owners = format!("{prefix}.linter/owners.toml");
    if !tracked
        .iter()
        .any(|path| path.as_bytes() == owners.as_bytes())
    {
        return Err("root must hold a tracked .linter/owners.toml");
    }
    if !tracked
        .iter()
        .filter(|path| path.as_bytes().starts_with(prefix.as_bytes()))
        .all(|path| attributed_to(path, &row.owner, partitions))
    {
        return Err(DIRECTORY);
    }
    Ok(())
}

/// Whether the inclusion relation attributes a declared path to exactly this owner.
///
/// The question is asked of the declaration alone and never of the tree, so a row
/// naming a file that has since been deleted is still attributed. What it catches
/// is a row filed under the wrong owner, which is a defect of the snapshot rather
/// than a disagreement with the repository.
fn attributed_to(path: &BytePath, owner: &str, partitions: &[OwnerRow]) -> bool {
    let mut matched = partitions
        .iter()
        .filter(|row| row.pattern.admits_path(path));

    match (matched.next(), matched.next()) {
        (Some(row), None) => row.owner == owner,
        _ => false,
    }
}

/// A ceiling, when it is the positive integer a row requires.
const fn positive(maximum: i64) -> Option<u64> {
    if maximum >= 1 {
        Some(maximum.cast_unsigned())
    } else {
        None
    }
}

enum RegisterDefect {
    Path(String),
    Content(String),
}

fn unpublished_rows(
    root: &Path,
    path: &str,
    registered: &BTreeSet<String>,
) -> Result<crate::export::UnpublishedLabels, RegisterDefect> {
    if !superloop_publication_profile::safe_path(path) {
        return Err(RegisterDefect::Path(
            "path must stay under the repository root and must not start with an ASCII letter and a colon".to_owned(),
        ));
    }
    let resolved = crate::observation::destination::read_file(root, &root.join(path))
        .map_err(|error| RegisterDefect::Path(error.to_string()))?;
    let text = std::fs::read_to_string(resolved)
        .map_err(|error| RegisterDefect::Content(error.to_string()))?;
    let document =
        crate::export::UnpublishedLabels::parse(&text).map_err(RegisterDefect::Content)?;
    if let Some(row) = document
        .labels
        .iter()
        .find(|row| !registered.contains(&row.owner))
    {
        return Err(RegisterDefect::Content(format!(
            "unpublished register owner {:?} for label {:?} is not registered",
            row.owner, row.label
        )));
    }
    Ok(document)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Refusal, classify_declaration_entries, excluded_patterns};
    use crate::declaration::{AbnfPattern, OwnerDatum};

    /// Entry and directory read errors retain their address while unknown names sort independently of iteration order.
    /// ´test:unit:declaration-entry-errors-and-unknown-names-are-stable´
    #[test]
    fn declaration_entry_errors_and_unknown_names_are_stable() {
        let entries = [
            Ok(("z-last".into(), None)),
            Ok((
                "imports".into(),
                Some(Err(std::io::Error::other("entry vanished"))),
            )),
            Err(std::io::Error::other("listing interrupted")),
            Ok(("a-first".into(), None)),
        ];
        let (_, refusals) = classify_declaration_entries(entries.into_iter());
        assert_eq!(refusals[0].file().as_deref(), Some(".linter/imports"));
        assert_eq!(refusals[1].file().as_deref(), Some(".linter"));
        assert!(matches!(&refusals[2], Refusal::UnknownMember { name } if name == "a-first"));
        assert!(matches!(&refusals[3], Refusal::UnknownMember { name } if name == "z-last"));
        let root = tempfile::tempdir().expect("directory fixture");
        std::fs::write(root.path().join(".linter"), "not a directory")
            .expect("non-directory declaration entry");
        assert!(matches!(
            super::configuration(root.path()).refusals(),
            [Refusal::Unreadable { file, .. }] if file == ".linter"
        ));
    }

    /// A non-text exclusion datum is refused as a pattern at its owner key.
    ///
    /// ´claim:snapshot:a-non-text-exclusion-datum-is-refused-as-a-pattern´
    /// ´test:unit:a-non-text-exclusion-datum-is-refused-as-a-pattern´
    #[test]
    fn a_non_text_exclusion_datum_is_refused_as_a_pattern() {
        let datum = OwnerDatum::Fields(BTreeMap::new());
        let mut refusals = Vec::new();
        let patterns = excluded_patterns(
            "fictional.namespace",
            "PROJECTA",
            "exclude",
            Some(&datum),
            &mut refusals,
        );

        assert_eq!(patterns, Vec::new());
        assert_eq!(
            refusals,
            [Refusal::Declaration {
                document: "fictional.namespace".to_owned(),
                message: "owners.PROJECTA.exclude: a surface is a pattern".to_owned(),
            }]
        );
    }

    /// A defective exclusion pattern reports its source and parser defect at its owner key.
    ///
    /// ´claim:snapshot:a-defective-exclusion-pattern-is-refused-with-its-defect´
    /// ´test:unit:a-defective-exclusion-pattern-is-refused-with-its-defect´
    #[test]
    fn a_defective_exclusion_pattern_is_refused_with_its_defect() {
        let source = "(";
        let defect = AbnfPattern::parse(source).expect_err("a lone parenthesis is a defect");
        let datum = OwnerDatum::Text(source.to_owned());
        let mut refusals = Vec::new();
        let patterns = excluded_patterns(
            "fictional.namespace",
            "PROJECTA",
            "exclude",
            Some(&datum),
            &mut refusals,
        );

        assert_eq!(patterns, Vec::new());
        assert_eq!(
            refusals,
            [Refusal::Declaration {
                document: "fictional.namespace".to_owned(),
                message: format!("owners.PROJECTA.exclude: {source}: {defect}"),
            }]
        );
    }
}
