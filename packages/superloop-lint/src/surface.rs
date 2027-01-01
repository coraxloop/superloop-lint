// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Lossless syntax for the physically declared surface.
//!
//! A surface document is read and parsed once. The tree retains the original
//! bytes and text beside the parsed TOML table, so validators can project typed
//! views without reopening the file and writers can keep owner-authored bytes.
//! The tree assigns no policy meaning: strict compilation and recovery-oriented
//! audit remain separate consumers of the same syntax.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`retired_allowance_rows_report_every_position`] |  | One decoding pass names every retired row in a table, even when a row's maximum is malformed. |
//! | [`retired_and_malformed_allowances_report_together`] |  | A malformed typed row and a retired row are reported together without separator breaks. |
//! | [`typed_allowance_requires_exact_subject_fields`] |  | A typed allowance accepts its exact subject fields and rejects an extra path field. |
//! | [`empty_singleton_and_reserved_family_names_keep_their_shapes`] |  | Empty singleton and family allowance lists retain their shapes, while nonempty unsupported family allowances refuse. |
//! | [`broken_families_keep_separate_defects`] | surface | Two independent family defects survive decoding as two results. |

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Deserializer, de::Error};

/// Every declared document after one physical read and at most one TOML parse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SurfaceAst {
    documents: BTreeMap<String, DocumentAst>,
}

impl SurfaceAst {
    /// Read the named members beneath one declaration directory.
    #[must_use]
    pub(crate) fn read(directory: &Path, members: impl IntoIterator<Item = String>) -> Self {
        let documents = members
            .into_iter()
            .map(|name| {
                let document = DocumentAst::read(&directory.join(&name));

                (name, document)
            })
            .collect();

        Self { documents }
    }

    /// One document by its physical member name.
    #[must_use]
    pub(crate) fn document(&self, name: &str) -> Option<&DocumentAst> {
        self.documents.get(name)
    }

    /// The documents in their physical-name order.
    pub(crate) fn documents(&self) -> impl Iterator<Item = (&str, &DocumentAst)> {
        self.documents
            .iter()
            .map(|(name, document)| (name.as_str(), document))
    }
}

/// One document's lossless bytes and its single syntax result.
#[derive(Debug, Clone)]
pub enum DocumentAst {
    /// The member could not be read at all.
    Unreadable {
        /// The filesystem's original error text.
        message: String,
    },
    /// The member has bytes but they do not form UTF-8 text.
    NonUtf8 {
        /// The bytes exactly as read.
        bytes: Vec<u8>,
        /// The text produced by the audit reader's established conversion.
        audit_message: String,
    },
    /// The member is text, with either one parsed table or one lexical defect.
    Text {
        /// The bytes exactly as read.
        bytes: Vec<u8>,
        /// The source text exactly as read.
        text: String,
        /// The single TOML parse result.
        table: Result<toml::Table, String>,
    },
}

impl PartialEq for DocumentAst {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Unreadable { message: left }, Self::Unreadable { message: right }) => {
                left == right
            }
            (Self::NonUtf8 { bytes: left, .. }, Self::NonUtf8 { bytes: right, .. })
            | (Self::Text { bytes: left, .. }, Self::Text { bytes: right, .. }) => left == right,
            (Self::Unreadable { .. } | Self::NonUtf8 { .. } | Self::Text { .. }, _) => false,
        }
    }
}

impl Eq for DocumentAst {}

impl DocumentAst {
    fn read(path: &Path) -> Self {
        let directory = path.parent().and_then(Path::parent).unwrap_or(path);
        let bytes = match crate::observation::destination::read_file(directory, path)
            .and_then(std::fs::read)
        {
            Ok(bytes) => bytes,
            Err(error) => {
                return Self::Unreadable {
                    message: error.to_string(),
                };
            }
        };

        let text = match String::from_utf8(bytes.clone()) {
            Ok(text) => text,
            Err(error) => {
                return Self::NonUtf8 {
                    bytes,
                    audit_message: error.to_string(),
                };
            }
        };

        let table = toml::from_str(&text).map_err(|error| error.to_string());

        Self::Text { bytes, text, table }
    }

    /// The exact member bytes, when the member could be read.
    pub(crate) fn bytes(&self) -> Result<&[u8], &str> {
        match self {
            Self::Unreadable { message } => Err(message),
            Self::NonUtf8 { bytes, .. } | Self::Text { bytes, .. } => Ok(bytes),
        }
    }

    /// The exact member text, when it is UTF-8.
    pub(crate) fn text(&self) -> Result<&str, &str> {
        match self {
            Self::Unreadable { message } => Err(message),
            Self::NonUtf8 { audit_message, .. } => Err(audit_message),
            Self::Text { text, .. } => Ok(text),
        }
    }

    /// The source text under the strict reader's established error classes.
    pub(crate) fn strict_text(&self) -> Result<&str, DocumentDefect> {
        match self {
            Self::Unreadable { message } => Err(DocumentDefect::Unreadable(message.clone())),
            Self::NonUtf8 { .. } => Err(DocumentDefect::Unreadable(String::from(
                "stream did not contain valid UTF-8",
            ))),
            Self::Text { text, .. } => Ok(text),
        }
    }

    /// The parsed table, or the lexical defect from the document's one parse.
    pub(crate) fn table(&self) -> Result<&toml::Table, &str> {
        match self {
            Self::Unreadable { message } => Err(message),
            Self::NonUtf8 { audit_message, .. } => Err(audit_message),
            Self::Text { table, .. } => table.as_ref().map_err(String::as_str),
        }
    }

    /// Project one typed view from the parsed table without parsing again.
    pub(crate) fn deserialize<T>(&self) -> Result<T, DocumentDefect>
    where
        T: serde::de::DeserializeOwned,
    {
        match self {
            Self::Unreadable { message } => Err(DocumentDefect::Unreadable(message.clone())),
            Self::NonUtf8 { .. } => Err(DocumentDefect::Unreadable(String::from(
                "stream did not contain valid UTF-8",
            ))),
            Self::Text {
                table: Err(message),
                ..
            } => Err(DocumentDefect::Malformed(message.clone())),
            Self::Text {
                text,
                table: Ok(table),
                ..
            } => table
                .clone()
                .try_into()
                .map_err(|mut error: toml::de::Error| {
                    error.set_input(Some(text));
                    DocumentDefect::Malformed(error.to_string())
                }),
        }
    }
}

/// Why a strict typed projection could not be formed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DocumentDefect {
    /// The source was absent, unreadable, or not UTF-8 text.
    Unreadable(String),
    /// The source was not TOML or did not have the requested typed shape.
    Malformed(String),
}

/// The one syntax tree for all list tables.
#[derive(Debug)]
pub struct ListDocument {
    /// The allocated schema label carried by the list file's envelope.
    pub(crate) _namespace: String,
    /// The list schema's version triple.
    pub(crate) _version: [u64; 3],
    /// Each owner's tables, keyed by the program or deployed instance.
    pub(crate) tables: BTreeMap<String, BTreeMap<String, ListEntry>>,
}

#[derive(Deserialize)]
struct RawListDocument {
    #[serde(default, rename = "namespace")]
    namespace: String,
    #[serde(default, rename = "version")]
    version: [u64; 3],
    #[serde(flatten)]
    tables: BTreeMap<String, BTreeMap<String, toml::Value>>,
}

/// A list defect retains its table and its classification until the loader maps it.
#[derive(Debug)]
pub struct ListDecodeDefect {
    pub owner: String,
    pub policy: String,
    pub family: Option<String>,
    pub issue: ListIssue,
}

/// A malformed list value or a grouped retired allowance spelling.
#[derive(Debug)]
pub enum ListIssue {
    Malformed(String),
    RetiredAllowances(Vec<usize>),
}

pub const RETIRED_ALLOWANCES_REPAIR: &str = "fingerprint allowance rows are retired; remove the listed rows, then run superloop-lint burn --audit for the named owner and policy and repair the reported findings";

impl ListDocument {
    /// Decode independent list tables and return every shape defect.
    pub fn decode(value: toml::Value) -> Result<Self, Vec<ListDecodeDefect>> {
        let raw: RawListDocument = value.try_into().map_err(|error: toml::de::Error| {
            vec![ListDecodeDefect {
                owner: String::new(),
                policy: String::new(),
                family: None,
                issue: ListIssue::Malformed(error.to_string().trim_end().to_owned()),
            }]
        })?;
        let mut tables = BTreeMap::new();
        let mut errors: Vec<ListDecodeDefect> = Vec::new();
        for (owner, policies) in raw.tables {
            let mut decoded: BTreeMap<String, ListEntry> = BTreeMap::new();
            for (policy, value) in policies {
                match ListEntry::decode(value) {
                    Ok(entry) => {
                        decoded.insert(policy.clone(), entry);
                    }
                    Err(defects) => {
                        errors.extend(defects.into_iter().map(|(family, issue)| {
                            ListDecodeDefect {
                                owner: owner.clone(),
                                policy: policy.clone(),
                                family,
                                issue,
                            }
                        }));
                    }
                }
            }
            tables.insert(owner, decoded);
        }
        if !errors.is_empty() {
            return Err(errors);
        }
        Ok(Self {
            _namespace: raw.namespace,
            _version: raw.version,
            tables,
        })
    }
}

/// One singleton list or one list per declared family.
#[derive(Debug)]
pub enum ListEntry {
    /// The list of a program this corpus deploys once.
    Singleton(ListTable),
    /// One list per declared family of a multiply deployed program.
    Instanced(BTreeMap<String, ListTable>),
}

impl ListEntry {
    fn decode(value: toml::Value) -> Result<Self, Vec<(Option<String>, ListIssue)>> {
        let Some(table) = value.as_table() else {
            return Err(vec![(
                None,
                ListIssue::Malformed(
                    "list entry requires a singleton table with allowances, path_counts, \
             or paths, or a family table of such singleton tables"
                        .into(),
                ),
            )]);
        };
        let family_map = table.values().any(toml::Value::is_table)
            && !["allowances", "path_counts", "paths"]
                .iter()
                .any(|key| table.get(*key).is_some_and(|value| !value.is_table()));
        if family_map {
            let mut families = BTreeMap::new();
            let mut errors = Vec::new();
            for (name, family) in table {
                let decoded = match decode_list_table(family.clone()) {
                    Ok(decoded) => decoded,
                    Err(issues) => {
                        errors.extend(issues.into_iter().map(|issue| (Some(name.clone()), issue)));
                        continue;
                    }
                };
                if decoded
                    .allowances
                    .as_ref()
                    .is_some_and(|rows| !rows.is_empty())
                {
                    errors.push((
                        Some(name.clone()),
                        ListIssue::Malformed(
                            "non-empty allowance rows require an owner-policy key without a family"
                                .into(),
                        ),
                    ));
                    continue;
                }
                families.insert(name.clone(), decoded);
            }
            if !errors.is_empty() {
                return Err(errors);
            }
            Ok(Self::Instanced(families))
        } else {
            decode_list_table(value)
                .map(Self::Singleton)
                .map_err(|issues| issues.into_iter().map(|issue| (None, issue)).collect())
        }
    }
}

fn decode_list_table(value: toml::Value) -> Result<ListTable, Vec<ListIssue>> {
    let Some(table) = value.as_table() else {
        return Err(vec![ListIssue::Malformed(
            "list entry requires a singleton table with allowances, path_counts, \
             or paths, or a family table of such singleton tables"
                .into(),
        )]);
    };
    let mut issues = Vec::new();
    if let Some(rows) = table.get("allowances").and_then(toml::Value::as_array) {
        let mut retired = Vec::new();
        for (index, row) in rows.iter().enumerate() {
            if row.get("fingerprint").is_some() {
                retired.push(index + 1);
                continue;
            }
            let decoded: Result<AllowanceRow, toml::de::Error> = row.clone().try_into();
            if let Err(error) = decoded {
                issues.push(ListIssue::Malformed(format!(
                    "allowances row {}: typed allowances require finding, its exact subject fields, and a positive maximum: {}",
                    index + 1,
                    error.to_string().trim_end()
                )));
            }
        }
        if !retired.is_empty() {
            issues.insert(0, ListIssue::RetiredAllowances(retired));
        }
    }
    if !issues.is_empty() {
        return Err(issues);
    }
    value.try_into().map_err(|error: toml::de::Error| {
        vec![ListIssue::Malformed(format!(
            "list entry requires a singleton table with allowances, path_counts, \
             or paths, or a family table of such singleton tables: {}",
            error.to_string().trim_end()
        ))]
    })
}

/// One raw table retaining row order, duplicates, and undecoded identities.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListTable {
    pub(crate) allowances: Option<Vec<AllowanceRow>>,
    pub(crate) path_counts: Option<Vec<PathCountRow>>,
    pub(crate) paths: Option<Vec<String>>,
}

/// One decoded typed allowance.
#[derive(Debug)]
pub struct AllowanceRow {
    pub(crate) subject: crate::finding::AllowanceSubject,
    pub(crate) maximum: i64,
}

impl<'de> Deserialize<'de> for AllowanceRow {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let value = toml::Value::deserialize(deserializer)?;
        let Some(mut table) = value.as_table().cloned() else {
            return Err(D::Error::custom("allowance row must be an inline table"));
        };
        let maximum = table
            .remove("maximum")
            .and_then(|v| v.as_integer())
            .ok_or_else(|| D::Error::custom("maximum must be a positive integer"))?;
        let Some(finding) = table
            .remove("finding")
            .and_then(|v| v.as_str().map(str::to_owned))
        else {
            return Err(D::Error::custom(
                "finding is required for a typed allowance",
            ));
        };
        let Some(expected) = allowance_fields(&finding, table.contains_key("target_owner")) else {
            return Err(D::Error::custom(format!("unknown finding {finding:?}")));
        };
        let mut fields = std::collections::BTreeMap::new();
        for field in expected {
            let Some(value) = table.remove(*field) else {
                return Err(D::Error::custom(format!(
                    "finding {finding}: missing {field}; expected {}",
                    expected.join(", ")
                )));
            };
            let decoded = if *field == "labels" {
                let Some(values) = value.as_array() else {
                    return Err(D::Error::custom(format!(
                        "finding {finding}: labels must be an array of parsed labels"
                    )));
                };
                let mut labels = Vec::new();
                for value in values {
                    let Some(label) = value.as_str() else {
                        return Err(D::Error::custom(format!(
                            "finding {finding}: labels must contain strings"
                        )));
                    };
                    if crate::label::Label::parse(label).is_none() {
                        return Err(D::Error::custom(format!(
                            "finding {finding}: labels contains invalid label {label:?}"
                        )));
                    }
                    labels.push(label.to_owned());
                }
                if labels.windows(2).any(|pair| pair[0] >= pair[1]) {
                    return Err(D::Error::custom(format!(
                        "finding {finding}: labels must be sorted and unique"
                    )));
                }
                crate::finding::SubjectField::Labels(labels)
            } else {
                let Some(text) = value.as_str() else {
                    return Err(D::Error::custom(format!(
                        "finding {finding}: {field} must be a string"
                    )));
                };
                if text.is_empty()
                    || (*field == "pattern" && !crate::catalogue::is_declared_name(text))
                    || (*field == "label" || *field == "found_label")
                        && crate::label::Label::parse(text).is_none()
                {
                    return Err(D::Error::custom(format!(
                        "finding {finding}: {field} must be a nonempty valid subject"
                    )));
                }
                crate::finding::SubjectField::Scalar(text.to_owned())
            };
            fields.insert((*field).to_owned(), decoded);
        }
        if let Some(field) = table.keys().next() {
            return Err(D::Error::custom(format!(
                "finding {finding}: unexpected {field}; expected {}",
                expected.join(", ")
            )));
        }
        Ok(Self {
            subject: crate::finding::AllowanceSubject { finding, fields },
            maximum,
        })
    }
}

fn allowance_fields(finding: &str, qualified: bool) -> Option<&'static [&'static str]> {
    Some(match finding {
        "duplicate_mint"
        | "unwarranted_reserved_kind"
        | "dead_unpublished_label"
        | "headless_mint"
        | "uncatalogued_head"
        | "misclassified_head"
        | "dangling_generated_citation"
        | "bare_generated_occurrence"
        | "missing_inventory_label"
        | "misplaced_inventory_label"
        | "orphan_todo_label"
        | "orphan_legacy_label"
        | "duplicate_claim_mint"
        | "unresolved_claim_citation"
        | "uncatalogued_pinning_program"
        | "refused_constant_value"
        | "missing_constant_warrant"
        | "unfulfilled_outline_entry"
        | "stale_head_title"
        | "unclaimed_head"
        | "doubly_claimed_head"
        | "untrackable_document"
        | "unknown_outline_entry"
        | "participating_tracking_cell" => &["label"],
        "unresolved_citation" if !qualified => &["label"],
        "unresolved_citation"
        | "unresolved_citation_wanting_import"
        | "unresolved_citation_blocked_import"
        | "unreached_import"
        | "policy_import" => &["label", "target_owner"],
        "self_qualified_import" | "non_parenthesized_import" | "unregistered_prefix" => {
            &["label", "prefix"]
        }
        "untracked_part" | "unread_tests" => &["path"],
        "wrong_inventory_label" => &["label", "found_label"],
        "colliding_derivation" | "defective_claim_line" => &["asset", "labels"],
        "unfixable_standard_place" | "underivable_asset_name" | "missing_claim_statement" => {
            &["asset"]
        }
        "reach_declaration_divergence" | "reach_declaration_omission" => &["corpus"],
        "mintless_head" => &["head"],
        "data_citation_bad_value" | "data_citation_missing_key" => &["entry", "key_path"],
        "refused_date"
        | "refused_commit_id"
        | "refused_path"
        | "refused_relative_link"
        | "refused_word" => &["text"],
        "refused_pattern" => &["pattern", "text"],
        _ => return None,
    })
}

/// One undecoded path-count row.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PathCountRow {
    pub(crate) path: String,
    pub(crate) maximum: i64,
    pub(crate) kept: Option<String>,
}

#[cfg(test)]
mod list_diagnostic_tests {
    use super::ListDocument;

    fn decode(text: &str) -> Result<ListDocument, String> {
        let value = toml::from_str::<toml::Value>(text).map_err(|error| error.to_string())?;
        ListDocument::decode(value).map_err(|defects| {
            defects
                .into_iter()
                .map(|defect| {
                    let family = defect
                        .family
                        .map_or_else(String::new, |name| format!("family {name}: "));
                    format!(
                        "{} : {}: {family}{}",
                        defect.owner,
                        defect.policy,
                        match defect.issue {
                            super::ListIssue::Malformed(message) => message,
                            super::ListIssue::RetiredAllowances(rows) =>
                                format!("retired allowance rows {rows:?}"),
                        }
                    )
                })
                .collect::<Vec<_>>()
                .join("; ")
        })
    }

    /// One decoding pass names every retired row in a table, even when a row's maximum is malformed.
    /// ´test:unit:retired-allowance-rows-report-every-position´
    #[test]
    fn retired_allowance_rows_report_every_position() {
        let text = "[DOCS.\"labels.mints-well-formed\"]\nallowances = [{ fingerprint = \"sha256:00\", maximum = \"one\" }, { fingerprint = \"sha256:11\", maximum = 1 }]\n[DOCS.\"labels.mints-kind-conform\"]\nallowances = [{ fingerprint = \"sha256:22\", maximum = 1 }]\n";
        let error = decode(text).expect_err("retired rows");
        let message = error;
        assert!(
            message.contains("retired allowance rows [1, 2]"),
            "{message}"
        );
        assert!(
            message.contains("labels.mints-kind-conform: retired allowance rows [1]"),
            "{message}"
        );
    }

    /// A malformed typed row and a retired row are reported together without separator breaks.
    /// ´test:unit:retired-and-malformed-allowances-report-together´
    #[test]
    fn retired_and_malformed_allowances_report_together() {
        let text = "[DOCS.\"labels.mints-well-formed\"]\nallowances = [{ fingerprint = \"sha256:00\", maximum = 1 }, { finding = \"duplicate_mint\", maximum = 1 }]\n";
        let error = decode(text).expect_err("both rows refuse");
        let message = error;
        assert!(message.contains("retired allowance rows [1]"), "{message}");
        assert!(message.contains("allowances row 2: typed"), "{message}");
        assert!(!message.contains("\n; "), "{message}");
    }

    /// A typed allowance accepts its exact subject fields and rejects an extra path field.
    /// ´test:unit:typed-allowance-requires-exact-subject-fields´
    #[test]
    fn typed_allowance_requires_exact_subject_fields() {
        let valid = "[DOCS.\"labels.citations-local-resolve\"]\nallowances = [{ finding = \"unresolved_citation_blocked_import\", label = \"rule:transport:framing\", target_owner = \"TRANSPORT\", maximum = 3 }]\n";
        let document: ListDocument = decode(valid).expect("typed allowance");
        let super::ListEntry::Singleton(table) =
            &document.tables["DOCS"]["labels.citations-local-resolve"]
        else {
            panic!("singleton")
        };
        assert_eq!(
            table.allowances.as_ref().expect("rows")[0].subject.finding,
            "unresolved_citation_blocked_import"
        );
        let surplus = valid.replace("maximum = 3", "path = \"docs/a.md\", maximum = 3");
        let error = decode(&surplus).expect_err("surplus field");
        assert!(error.contains("unexpected path"), "{error}");
    }

    /// Empty singleton and family allowance lists retain their shapes, while nonempty unsupported family allowances refuse.
    /// ´test:unit:empty-singleton-and-reserved-family-names-keep-their-shapes´
    #[test]
    fn empty_singleton_and_reserved_family_names_keep_their_shapes() {
        let empty: ListDocument =
            decode("[DOCS.\"labels.mints-well-formed\"]\n").expect("empty singleton");
        assert!(matches!(
            empty.tables["DOCS"]["labels.mints-well-formed"],
            super::ListEntry::Singleton(_)
        ));
        let families: ListDocument = decode("[DOCS.\"legacy.todos\".paths]\npath_counts = []\n[DOCS.\"legacy.todos\".allowances]\npath_counts = []\n[DOCS.\"legacy.todos\".path_counts]\npath_counts = []\n").expect("reserved family names");
        assert!(matches!(
            families.tables["DOCS"]["legacy.todos"],
            super::ListEntry::Instanced(_)
        ));
        let empty_allowance: ListDocument =
            decode("[DOCS.\"labels.mints-well-formed\".sample]\nallowances = []\n")
                .expect("empty family allowance");
        assert!(matches!(
            empty_allowance.tables["DOCS"]["labels.mints-well-formed"],
            super::ListEntry::Instanced(_)
        ));
        let nonempty = "[DOCS.\"labels.mints-well-formed\".sample]\nallowances = [{ finding = \"duplicate_mint\", label = \"rule:transport:framing\", maximum = 1 }]\n";
        let error = decode(nonempty).expect_err("nonempty family allowance");
        let message = error;
        assert!(message.contains("DOCS"), "{message}");
        assert!(message.contains("labels.mints-well-formed"), "{message}");
        assert!(message.contains("family sample"), "{message}");
        assert!(message.contains("non-empty allowance rows"), "{message}");
        let typo = decode("[DOCS.\"labels.mints-well-formed\"]\nallowance = []\n")
            .expect_err("unknown singleton field");
        assert!(typo.contains("allowance"), "{typo}");
        assert!(!typo.contains("family allowance"), "{typo}");
    }

    /// Two independent family defects survive decoding as two results.
    /// ´claim:surface:broken-families-keep-separate-defects´
    /// ´test:unit:broken-families-keep-separate-defects´
    #[test]
    fn broken_families_keep_separate_defects() {
        let text = "[DOCS.\"legacy.todos\".alpha]\nallowances = [{ finding = \"duplicate_mint\", label = \"rule:transport:framing\", maximum = 1 }]\n[DOCS.\"legacy.todos\".beta]\nallowances = [{ finding = \"duplicate_mint\", label = \"rule:transport:framing\", maximum = 1 }]\n";
        let value = toml::from_str::<toml::Value>(text).expect("valid TOML");
        let defects = ListDocument::decode(value).expect_err("family allowances refuse");
        assert_eq!(defects.len(), 2);
        assert_eq!(defects[0].family.as_deref(), Some("alpha"));
        assert_eq!(defects[1].family.as_deref(), Some("beta"));
    }
}
