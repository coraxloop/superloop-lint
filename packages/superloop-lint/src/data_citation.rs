// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Selected TOML values are one authored citation carrier.

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`malformed_selected_toml_counts_read_and_parse_failure`] |  | A malformed selected source is acquired, then fails exactly one TOML parse. |
//! | [`broken_data_sources_cannot_be_appended`] |  | Syntax and decoding failures both leave the selected source incomparable. |
//! | [`two_rows_acquire_one_toml_source_twice`] |  | Two declaration rows acquire the same source twice. This pins current logical observation accounting, not a requirement to read twice. A future shared source cache can update these counts. |
//! | [`own_owner_values_are_selected_without_touching_metadata`] |  | Selecting a same-owner TOML value yields one citation at its source line and ignores unselected metadata. |
//! | [`check_resolves_an_own_owner_data_citation`] |  | A selected same-owner TOML citation resolves to the local prose mint without findings. |
//! | [`data_citation_resolves_without_a_minted_source_graph_edge`] |  | A data citation resolves to its target without creating a source-graph edge when its source is not minted. |
//! | [`export_and_reverse_lookup_include_toml_without_changing_graph_counts`] |  | A TOML citation appears in export and reverse lookup with its location while the prose graph citation count stays zero. |
//! | [`included_toml_citation_resolves_an_unpublished_definition_for_public_cut`] |  | A public cut can resolve an included TOML citation to a removed private definition through the unpublished registry. |
//! | [`imported_address_resolves_target_and_reports_root_policy_reach`] |  | A TOML address naming another local owner's label resolves, and is still reported because the root owner may not cite another local owner. |
//! | [`dependency_harvest_includes_a_declared_toml_import`] |  | Dependency harvesting includes the declared TOML import edge with its source location. |
//! | [`unknown_owner_and_missing_label_keep_resolution_findings`] |  | An address with an unknown owner is reported as an unregistered prefix, and one whose label nobody mints as an unresolved citation. |
//! | [`moved_owner_repair_uses_toml_address_spelling`] |  | When a TOML address names the wrong owner, the suggested repair names the owner that mints the label, in the TOML form. |
//! | [`imported_address_without_declared_reach_is_refused`] |  | A non-root TOML citation to another owner reports missing reach until the owner edge is declared. |
//! | [`root_toml_citation_to_a_member_is_refused_as_prose_reach`] |  | A root TOML citation to a member still receives a prose reach refusal, even when the owner declaration names an edge. |
//! | [`imported_moved_label_repair_is_blocked_by_prose_reach`] |  | A moved imported label does not receive a repair suggestion when prose reach forbids the target owner. |
//! | [`moved_label_repair_prefers_an_admissible_owner`] |  | When both local and forbidden imported owners could repair a moved label, the suggestion selects the admissible local owner. |
//! | [`malformed_selected_values_and_missing_keys_are_findings`] |  | A mixed TOML array with malformed selected values and missing keys reports the bad values and missing keys separately. |
//! | [`non_string_values_and_nested_array_paths_are_checked`] |  | Nested array selection accepts a string citation and reports a selected numeric value as bad data. |
//! | [`mixed_shape_wildcard_and_missing_index_raise_findings`] |  | A wildcard over the wrong TOML shape and a missing array index produce distinct findings while valid sites remain selected. |
//! | [`unselected_metadata_of_every_toml_type_remains_data`] |  | Unselected TOML metadata of different value types produces no citation findings while the selected value remains a site. |
//! | [`malformed_source_and_empty_citation_values_fail_without_scanning_metadata`] |  | An empty selected citation and a malformed TOML source produce bad-value findings without treating metadata as citations. |
//! | [`selected_file_read_failure_keeps_the_io_reason`] |  | A selected TOML file that vanishes after planning names the path and the command for staging its deletion. |
//! | [`owner_mismatch_is_a_finding_before_value_decoding`] |  | When a selected TOML file belongs to another owner, ownership mismatch is the only finding even if its value is malformed or the file disappears. |
//! | [`declaration_findings_belong_to_the_declaring_owner`] |  | An absent-file finding is attributed to the owner that declared the TOML citation row. |
//! | [`empty_array_and_absent_file_have_distinct_findings`] |  | An empty selected array is reported as an empty selection, and a missing file as absent. |
//! | [`absent_file_points_to_the_loaded_declaration_member`] |  | An absent TOML file points to the loaded declaration member that selected it. |
//! | [`declaration_row_spans_distinguish_repeated_patterns_and_basic_strings`] |  | Repeated declaration patterns retain distinct nonzero offsets even with basic strings in the same row. |
//! | [`ignored_file_is_not_treated_as_an_absent_file`] |  | An ignored TOML source reports its exclusion instead of an absent-file finding. |
//! | [`quoted_dotted_keys_inline_tables_and_unicode_keep_concrete_locations`] |  | Quoted dotted keys, inline tables, and preceding Unicode keep the selected value's concrete line, column, and key path. |
//! | [`equal_values_at_distinct_array_positions_remain_distinct_sites`] |  | Two equal TOML values at different array positions remain two citation sites. |
//! | [`overlapping_declarations_deduplicate_values_and_keep_both_selectors`] |  | Overlapping TOML declarations retain both selecting entries on one value site without duplicating that site. |
//! | [`invalid_literal_path_and_general_pattern_refuse_configuration`] |  | A data-citation row is refused unless its selector begins with a key, its pattern names one literal TOML path inside the repository, and it has no exclusion. |
//! | [`set_only_declaration_loads_but_unactivated_owner_section_refuses`] |  | A parameter-only TOML declaration loads, while an owner section without its activated policy refuses. |
//! | [`typed_allowance_tolerates_one_bad_data_value`] |  | Appending a typed allowance for one bad selected TOML value makes the next check report it as tolerated. |
//! | [`family_deployed_data_citation_allowance_stays_unavailable`] |  | Appending an unsupported family data-citation allowance reports the skipped target and preserves the list bytes. |
//! | [`stale_endpoint_allowance_keeps_the_resolution_finding_visible`] |  | A matching allowance leaves the unresolved TOML endpoint visible as a tolerated finding. |
//! | [`nested_toml_spans_locate_values_and_keep_quoted_keys_whole`] |  | The span of a nested TOML value covers exactly its source text, and a key containing a dot or a quote is shown as one quoted key. |

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde::de::{MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::adoption::Owner;
use crate::declaration::TomlSegment;
use crate::finding::{Finding, Location};
use crate::label::{Label, Prefix};
use crate::observation::{WorkCounter, add_work};
use crate::occurrence::{Form, Occurrence, Syntax};
use crate::plan::{ExecutionPlan, PathParticipation, WriteGuardPlan};

/// One selected citation, ready for the engine's common resolution pass.
pub struct Site {
    pub owner: Owner,
    pub occurrence: Occurrence,
}

enum Node {
    Table(BTreeMap<String, toml::Spanned<Self>>),
    Array(Vec<toml::Spanned<Self>>),
    String(String),
    Other,
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct NodeVisitor;

        impl<'de> Visitor<'de> for NodeVisitor {
            type Value = Node;

            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("a TOML value")
            }

            fn visit_map<M: MapAccess<'de>>(self, mut access: M) -> Result<Self::Value, M::Error> {
                let mut entries = BTreeMap::new();
                while let Some(key) = access.next_key::<String>()? {
                    if key == "$__toml_private_datetime" {
                        let _datetime: String = access.next_value()?;
                        return Ok(Node::Other);
                    }
                    let value = access.next_value()?;
                    entries.insert(key, value);
                }
                Ok(Node::Table(entries))
            }

            fn visit_seq<S: SeqAccess<'de>>(self, mut access: S) -> Result<Self::Value, S::Error> {
                let mut entries = Vec::new();
                while let Some(value) = access.next_element()? {
                    entries.push(value);
                }
                Ok(Node::Array(entries))
            }

            fn visit_string<E: serde::de::Error>(self, value: String) -> Result<Self::Value, E> {
                Ok(Node::String(value))
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<Self::Value, E> {
                Ok(Node::String(value.to_owned()))
            }

            fn visit_bool<E: serde::de::Error>(self, _: bool) -> Result<Self::Value, E> {
                Ok(Node::Other)
            }

            fn visit_i64<E: serde::de::Error>(self, _: i64) -> Result<Self::Value, E> {
                Ok(Node::Other)
            }

            fn visit_u64<E: serde::de::Error>(self, _: u64) -> Result<Self::Value, E> {
                Ok(Node::Other)
            }

            fn visit_f64<E: serde::de::Error>(self, _: f64) -> Result<Self::Value, E> {
                Ok(Node::Other)
            }
        }

        deserializer.deserialize_any(NodeVisitor)
    }
}

/// Select declared literal files through the compiled corpus and owner partition.
pub fn collect(plan: &ExecutionPlan) -> (Vec<Site>, Vec<Finding>) {
    let _stage = crate::observation_span!("labels.read").entered();
    collect_parts(
        plan.root(),
        plan.snapshot(),
        plan.topology(),
        plan.labels().adoption(),
    )
}

/// Select the same sites for a writer's narrower compiled guard.
pub fn collect_guard(plan: WriteGuardPlan<'_>) -> (Vec<Site>, Vec<Finding>) {
    let _stage = crate::observation_span!("labels.read").entered();
    collect_parts(
        plan.root(),
        plan.snapshot(),
        plan.topology(),
        plan.labels().adoption(),
    )
}

#[expect(
    clippy::too_many_lines,
    reason = "selection keeps declaration, file and value findings in source order"
)]
fn collect_parts(
    root_path: &Path,
    snapshot: &crate::snapshot::Snapshot,
    topology: &crate::plan::TopologyPlan,
    adoption: &crate::adoption::Adoption,
) -> (Vec<Site>, Vec<Finding>) {
    let mut sites = Vec::new();
    let mut findings = Vec::new();
    let corpus = topology.corpus();
    let partition = topology.partition();
    let mut selected = BTreeSet::new();
    for row in snapshot.data_citations() {
        let path = &row.path;
        let literal = String::from_utf8_lossy(path.as_bytes());
        let declaration = row.entry.clone();
        let declaration_location = row.location.clone();
        let owner = &row.owner;
        match corpus.participation(path) {
            PathParticipation::Absent => {
                findings.push(Finding::DataCitationAbsentFile {
                    path: literal.to_string(),
                    owner: owner.clone(),
                    entry: declaration,
                    location: declaration_location,
                });
                continue;
            }
            PathParticipation::Ignored => {
                let exclusions = snapshot
                    .shape()
                    .ignore()
                    .iter()
                    .filter(|row| row.pattern().admits_path(path))
                    .map(|row| row.name().to_owned())
                    .collect();
                findings.push(Finding::DataCitationIgnoredFile {
                    path: literal.to_string(),
                    owner: owner.clone(),
                    entry: declaration,
                    exclusions,
                    location: declaration_location,
                });
                continue;
            }
            PathParticipation::Participating => {}
        }
        if corpus.missing().contains(path) {
            findings.push(Finding::DataCitationAbsentFile {
                path: literal.to_string(),
                owner: owner.clone(),
                entry: declaration,
                location: declaration_location,
            });
            continue;
        }
        if partition.owner(path) != Some(owner.as_str()) {
            findings.push(Finding::DataCitationOwnerMismatch {
                path: literal.to_string(),
                owner: owner.clone(),
                actual: partition.owner(path).map(str::to_owned),
                entry: declaration,
                location: declaration_location,
            });
            continue;
        }
        let native = Path::new(literal.as_ref()).to_path_buf();
        add_work(WorkCounter::ReadAttempts, 1);
        add_work(WorkCounter::ReadOriginalAttempts, 1);
        let text =
            match crate::observation::destination::read_text(root_path, &root_path.join(&native)) {
                Ok(text) => text,
                Err(error) => {
                    add_work(WorkCounter::ReadFailures, 1);
                    findings.push(Finding::input_failure(&native, &error));
                    continue;
                }
            };
        add_work(WorkCounter::FilesRead, 1);
        let bytes = u64::try_from(text.len()).unwrap_or(u64::MAX);
        add_work(WorkCounter::BytesRead, bytes);
        add_work(WorkCounter::ReadOriginalBytes, bytes);
        let parsed = {
            let _parse = crate::observation_span!("reader.toml").entered();
            add_work(WorkCounter::ParseAttempts, 1);
            add_work(WorkCounter::ParseTomlAttempts, 1);
            let parsed = toml::from_str::<BTreeMap<String, toml::Spanned<Node>>>(&text);
            if parsed.is_err() {
                add_work(WorkCounter::ParseFailures, 1);
                add_work(WorkCounter::ParseTomlFailures, 1);
            }
            parsed
        };
        let root = match parsed {
            Ok(root) => root,
            Err(error) => {
                findings.push(Finding::SourceParseFailure {
                    path: crate::pattern::display_path(&native),
                    message: format!("malformed TOML source: {error}"),
                });
                continue;
            }
        };
        let mut selected_here = 0;
        let mut path_keys = Vec::new();
        let mut walker = Walker {
            text: &text,
            path: &native,
            owner,
            entry: &declaration,
            adoption,
            seen: &mut selected,
            count: &mut selected_here,
            sites: &mut sites,
            findings: &mut findings,
        };
        walker.table(&root, &row.segments, 0, &mut path_keys);
        if selected_here == 0 {
            findings.push(Finding::DataCitationEmptySelection {
                path: literal.to_string(),
                owner: owner.clone(),
                entry: declaration,
                location: Location::new(&native, &text, 0),
            });
        }
    }
    (sites, findings)
}

struct Walker<'a> {
    text: &'a str,
    path: &'a Path,
    owner: &'a str,
    entry: &'a str,
    adoption: &'a crate::adoption::Adoption,
    seen: &'a mut BTreeSet<(String, usize)>,
    count: &'a mut usize,
    sites: &'a mut Vec<Site>,
    findings: &'a mut Vec<Finding>,
}

impl Walker<'_> {
    fn location(&self, keys: &[String], offset: usize) -> Location {
        Location::new(self.path, self.text, offset).with_data(
            path_display_keys(keys),
            self.entry.to_owned(),
            self.owner.to_owned(),
        )
    }

    fn bad_value(&mut self, value: String, keys: &[String], offset: usize) {
        let location = self.location(keys, offset);
        self.findings.push(Finding::DataCitationBadValue {
            value,
            key_path: path_display_keys(keys),
            owner: self.owner.to_owned(),
            entry: self.entry.to_owned(),
            location,
        });
    }

    fn table(
        &mut self,
        table: &BTreeMap<String, toml::Spanned<Node>>,
        segments: &[TomlSegment],
        containing_offset: usize,
        keys: &mut Vec<String>,
    ) {
        let Some((segment, rest)) = segments.split_first() else {
            return;
        };
        if let TomlSegment::Key(key) = segment {
            if let Some(node) = table.get(key) {
                keys.push(key.clone());
                self.walk(node, rest, keys);
                keys.pop();
            } else {
                let key_path = path_display(keys, key);
                self.findings.push(Finding::DataCitationMissingKey {
                    key_path: key_path.clone(),
                    owner: self.owner.to_owned(),
                    entry: self.entry.to_owned(),
                    location: Location::new(self.path, self.text, containing_offset).with_data(
                        key_path,
                        self.entry.to_owned(),
                        self.owner.to_owned(),
                    ),
                });
            }
        } else {
            self.bad_value(
                "path must begin with a key segment".to_owned(),
                keys,
                containing_offset,
            );
        }
    }

    fn walk(
        &mut self,
        node: &toml::Spanned<Node>,
        segments: &[TomlSegment],
        keys: &mut Vec<String>,
    ) {
        if segments.is_empty() {
            *self.count += 1;
            let location = self.location(keys, node.span().start);
            if !self
                .seen
                .insert((crate::pattern::display_path(self.path), node.span().start))
            {
                if let Some(site) = self.sites.iter_mut().find(|site| {
                    site.occurrence.location().path() == self.path
                        && site.occurrence.location().offset() == node.span().start
                }) {
                    site.occurrence.record_data_entry(self.entry);
                }
                if let Some(Finding::DataCitationBadValue { location, .. }) =
                    self.findings.iter_mut().find(|finding| {
                        matches!(finding,
                            Finding::DataCitationBadValue { location, .. }
                                if location.path() == self.path && location.offset() == node.span().start)
                    })
                {
                    location.record_data_entry(self.entry);
                }
                return;
            }
            let Node::String(value) = node.get_ref() else {
                self.bad_value("non-string value".to_owned(), keys, node.span().start);
                return;
            };
            let Some((target_owner, label)) = value.split_once("::") else {
                self.bad_value(value.clone(), keys, node.span().start);
                return;
            };
            let Some(label) = Label::parse(label) else {
                self.bad_value(value.clone(), keys, node.span().start);
                return;
            };
            let form = if target_owner == self.owner {
                Form::SameOwnerCitation
            } else {
                let known = Owner::new(target_owner);
                let prefix = self
                    .adoption
                    .prefix_of_owner(&known)
                    .cloned()
                    .or_else(|| Prefix::parse(target_owner));
                let Some(prefix) = prefix else {
                    self.bad_value(value.clone(), keys, node.span().start);
                    return;
                };
                Form::ImportedCitation { prefix }
            };
            self.sites.push(Site {
                owner: Owner::new(self.owner),
                occurrence: Occurrence::new(form, label, Syntax::Prose, location),
            });
            return;
        }
        match (node.get_ref(), &segments[0]) {
            (Node::Table(table), TomlSegment::Key(_)) => {
                self.table(table, segments, node.span().start, keys);
            }
            (Node::Array(array), TomlSegment::Index(index)) => {
                if let Some(child) = array.get(*index) {
                    keys.push(index.to_string());
                    self.walk(child, &segments[1..], keys);
                    keys.pop();
                } else {
                    self.bad_value(
                        format!("array has no selected index {index}"),
                        keys,
                        node.span().start,
                    );
                }
            }
            (Node::Array(array), TomlSegment::Each) => {
                for (index, child) in array.iter().enumerate() {
                    keys.push(index.to_string());
                    self.walk(child, &segments[1..], keys);
                    keys.pop();
                }
            }
            _ => self.bad_value(
                "selected TOML value has the wrong shape for the next segment".to_owned(),
                keys,
                node.span().start,
            ),
        }
    }
}

fn path_display(keys: &[String], missing: &str) -> String {
    let mut parts = keys.to_vec();
    parts.push(missing.to_owned());
    path_display_keys(&parts)
}

fn path_display_keys(keys: &[String]) -> String {
    keys.iter()
        .map(|key| {
            if key
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_' || byte == b'-')
            {
                key.clone()
            } else {
                toml::Value::String(key.clone()).to_string()
            }
        })
        .collect::<Vec<_>>()
        .join(".")
}

#[cfg(test)]
mod tests {
    use super::{Node, collect, path_display_keys};
    use std::collections::BTreeMap;
    use std::fs;

    use crate::declaration::AbnfPattern;
    use crate::finding::Finding;
    use crate::occurrence::Form;
    use crate::plan::ExecutionPlan;
    use crate::snapshot::{OwnerRow, Pair, configuration};
    use crate::test_support::{declare_surface, initialise_and_track, track_all};

    /// A malformed selected source is acquired, then fails exactly one TOML parse.
    ///
    /// # Panics
    /// Panics only if the fixed source or its captured counters differ.
    ///
    /// ´test:unit:malformed-selected-toml-counts-read-and-parse-failure´
    #[test]
    fn malformed_selected_toml_counts_read_and_parse_failure() {
        use crate::observation::{Entry, Profile, WorkCounter as Counter, record_operation};
        const PROFILE: Profile = Profile {
            selector: "check",
            stages: &[],
        };
        let root = fixture("edges = [\n", "docs/edges.toml", "[{ key = 'edges' }]");
        let plan = plan(&root);
        let captured = record_operation(&PROFILE, Entry::LibraryRoot, |_| collect(&plan));
        assert!(captured.value.0.is_empty());
        assert!(captured.value.1.iter().any(|finding| matches!(
            finding, Finding::SourceParseFailure { message: value, .. }
                if value.starts_with("malformed TOML source:")
        )));
        let row = captured
            .observation
            .stages
            .iter()
            .find(|row| row.name == "reader.toml")
            .expect("TOML parse stage");
        assert_eq!(row.counts[&Counter::ParseAttempts], 1);
        assert_eq!(row.counts[&Counter::ParseFailures], 1);
        assert_eq!(row.counts[&Counter::ParseTomlFailures], 1);
    }

    /// Syntax and decoding failures both leave the selected source incomparable.
    ///
    /// # Panics
    /// Panics if an incomplete source becomes an allowance.
    /// ´test:unit:broken-data-sources-cannot-be-appended´
    #[test]
    fn broken_data_sources_cannot_be_appended() {
        let root = fixture("edges = [\n", "docs/edges.toml", "[{ key = 'edges' }]");
        let lists = root.path().join(".linter/lists.toml");
        let before = fs::read(&lists).expect("lists");
        for input in [b"edges = [\n".as_slice(), &[255]] {
            fs::write(root.path().join("docs/edges.toml"), input).expect("bad data");
            let plan = plan(&root);
            let result = crate::maintain_generated_with_plan(
                plan.control_write(),
                crate::MaintenanceMode::Append,
                &[],
                &["labels.data-citations".into()],
            );
            assert_eq!(fs::read(&lists).expect("lists"), before, "{result:?}");
            let crate::Control::Completed { bytes, .. } = result else {
                panic!("{result:?}")
            };
            assert!(String::from_utf8_lossy(&bytes).contains("evaluation_failed"));
        }
    }

    /// Two declaration rows acquire the same source twice.
    /// This pins current logical observation accounting, not a requirement to
    /// read twice. A future shared source cache can update these counts.
    ///
    /// # Panics
    /// Panics only if the fixed declaration or logical read counts differ.
    ///
    /// ´test:unit:two-rows-acquire-one-toml-source-twice´
    #[test]
    fn two_rows_acquire_one_toml_source_twice() {
        use crate::observation::{Entry, Profile, WorkCounter as Counter, record_operation};
        const PROFILE: Profile = Profile {
            selector: "check",
            stages: &[],
        };
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let declaration = root.path().join(".linter/policy-data-citations.toml");
        let text = fs::read_to_string(&declaration).expect("declaration");
        let text = text.replace("[set.toml-citation]\n", "[set.toml-citation]\nanother = { segments = [{ key = 'edges' }, { each = true }, { key = 'endpoint' }] }\n");
        let text = text.replace("include = [{", "include = [{ name = \"another\", toml-citation = \"another\", pattern = '%s\"docs/edges.toml\"' }, {");
        fs::write(&declaration, text).expect("second row");
        let plan = plan(&root);
        let captured = record_operation(&PROFILE, Entry::LibraryRoot, |_| collect(&plan));
        let read = captured
            .observation
            .stages
            .iter()
            .find(|row| row.name == "labels.read")
            .expect("read stage");
        assert_eq!(read.counts[&Counter::ReadAttempts], 2);
        assert_eq!(read.counts[&Counter::FilesRead], 2);
        let parse = captured
            .observation
            .stages
            .iter()
            .find(|row| row.name == "reader.toml")
            .expect("TOML stage");
        assert_eq!(parse.invocations, 2);
        assert_eq!(parse.counts[&Counter::ParseTomlAttempts], 2);
    }

    fn fixture(text: &str, path: &str, segments: &str) -> tempfile::TempDir {
        let root = tempfile::tempdir().expect("a fixture root");
        fs::create_dir_all(root.path().join("docs")).expect("a docs directory");
        fs::write(root.path().join("docs/edges.toml"), text).expect("data source");
        let partition = OwnerRow {
            name: "root".to_owned(),
            owner: "PROJECTA".to_owned(),
            pattern: AbnfPattern::parse("*VCHAR").expect("root pattern"),
        };
        let policies = [
            "labels.mints-well-formed",
            "labels.mints-unique",
            "labels.citations-local-resolve",
            "labels.citations-import-form",
            "labels.citations-imported-resolve",
            "owners.reach-conform",
            "labels.data-citations",
        ]
        .map(|policy| Pair::singleton("PROJECTA", policy));
        declare_surface(root.path(), &[partition], &policies);
        fs::write(root.path().join(".linter/policy-data-citations.toml"), format!(
            "namespace = \"class.linter.policy.labels.data-citations\"\nversion = [1, 0, 0]\n\n[set.toml-citation]\nendpoints = {{ segments = {segments} }}\n\n[owners.PROJECTA.toml-citation]\ninclude = [{{ name = \"endpoints\", toml-citation = \"endpoints\", pattern = '%s\"{path}\"' }}]\n"
        )).expect("citation declaration");
        initialise_and_track(root.path());
        root
    }

    fn plan(root: &tempfile::TempDir) -> ExecutionPlan {
        ExecutionPlan::compile(root.path(), configuration(root.path())).expect("a complete plan")
    }

    fn cross_owner_fixture() -> tempfile::TempDir {
        let root = fixture(
            "edges = [{ endpoint = 'GENERIC::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        fs::write(
            root.path().join("docs/labels.md"),
            "# Requirement\n\n`req:site:one`\n",
        )
        .expect("a cited document");
        let partitions = [
            OwnerRow {
                name: "root-data".to_owned(),
                owner: "PROJECTA".to_owned(),
                pattern: AbnfPattern::parse("%s\"docs/edges.toml\"").expect("root data pattern"),
            },
            OwnerRow {
                name: "member-doc".to_owned(),
                owner: "GENERIC".to_owned(),
                pattern: AbnfPattern::parse("%s\"docs/labels.md\"").expect("cited doc pattern"),
            },
        ];
        let mut policies: Vec<Pair> = [
            "labels.mints-well-formed",
            "labels.mints-unique",
            "labels.citations-local-resolve",
            "labels.citations-import-form",
            "labels.citations-imported-resolve",
            "owners.reach-conform",
            "labels.data-citations",
        ]
        .map(|policy| Pair::singleton("PROJECTA", policy))
        .to_vec();
        policies.extend([
            Pair::singleton("GENERIC", "labels.mints-well-formed"),
            Pair::singleton("GENERIC", "labels.mints-unique"),
            Pair::singleton("GENERIC", "owners.reach-conform"),
        ]);
        declare_surface(root.path(), &partitions, &policies);
        let owners_path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&owners_path).expect("owner declaration");
        fs::write(
            owners_path,
            owners.replace(
                "may_cite = []",
                "may_cite = [{ owner = \"PROJECTA\", target = \"GENERIC\" }]",
            ),
        )
        .expect("owner reach");
        track_all(root.path());
        root
    }

    /// Selecting a same-owner TOML value yields one citation at its source line and ignores unselected metadata.
    /// ´test:unit:own-owner-values-are-selected-without-touching-metadata´
    #[test]
    fn own_owner_values_are_selected_without_touching_metadata() {
        let root = fixture(
            "metadata = 'ordinary words'\nedges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(sites.len(), 1);
        assert_eq!(sites[0].occurrence.form(), &Form::SameOwnerCitation);
        assert_eq!(sites[0].occurrence.location().line(), 2);
        assert_eq!(findings.len(), 0, "{findings:?}");
    }

    /// A selected same-owner TOML citation resolves to the local prose mint without findings.
    /// ´test:unit:check-resolves-an-own-owner-data-citation´
    #[test]
    fn check_resolves_an_own_owner_data_citation() {
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        fs::write(
            root.path().join("docs/labels.md"),
            "# Requirement\n\n`req:site:one`\n",
        )
        .expect("a minted document");
        track_all(root.path());
        let report = crate::application::check_with_plan(&plan(&root));
        assert_eq!(report.citations_resolved, 1, "{:#?}", report.findings);
        assert!(report.findings.is_empty(), "{:#?}", report.findings);
    }

    /// A data citation resolves to its target without creating a source-graph edge when its source is not minted.
    /// ´test:unit:data-citation-resolves-without-a-minted-source-graph-edge´
    #[test]
    fn data_citation_resolves_without_a_minted_source_graph_edge() {
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        fs::write(
            root.path().join("docs/labels.md"),
            "# Requirement\n\n`req:site:one`\n",
        )
        .expect("a minted document");
        track_all(root.path());
        let plan = plan(&root);
        let (sources, _) = plan.labels().read(plan.root());
        let (sites, findings) = collect(&plan);
        assert_eq!(findings.len(), 0, "{findings:?}");
        let analysis = crate::engine::analyze_with_data_policy(
            plan.labels().adoption(),
            &sources,
            &crate::code::CodeSurface::default(),
            None,
            None,
            None,
            &sites,
        );
        assert_eq!(analysis.resolutions().len(), 1);
        assert_eq!(analysis.graph().edge_count(), 0);
    }

    /// A TOML citation appears in export and reverse lookup with its location while the prose graph citation count stays zero.
    /// ´test:unit:export-and-reverse-lookup-include-toml-without-changing-graph-counts´
    #[test]
    fn export_and_reverse_lookup_include_toml_without_changing_graph_counts() {
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        fs::write(
            root.path().join("docs/labels.md"),
            "# Requirement\n\n`req:site:one`\n",
        )
        .expect("a minted document");
        track_all(root.path());
        let plan = plan(&root);
        let exported = crate::export::citation_sites_with_plan(&plan).expect("complete graph");
        assert_eq!(exported.version, [1, 0, 0]);
        assert!(exported.sites.iter().any(|site| {
            site.citing_path == std::path::Path::new("docs/edges.toml")
                && site.label == "req:site:one"
        }));
        let label = crate::label::Label::parse("req:site:one").expect("target label");
        let report =
            crate::application::report_with_plan(&plan, Some(&label), 10).expect("complete graph");
        assert_eq!(report.summary.citations, 0);
        assert!(
            report
                .summary
                .orphans
                .iter()
                .any(|site| site.label == label)
        );
        let reverse = report.summary.reverse.expect("reverse lookup");
        assert!(reverse.citers.iter().any(|site| {
            site.from.is_none()
                && site.location.path() == std::path::Path::new("docs/edges.toml")
                && serde_json::to_value(&site.location).expect("data location")["key_path"]
                    == "edges.0.endpoint"
        }));
    }

    /// A public cut can resolve an included TOML citation to a removed private definition through the unpublished registry.
    /// ´test:unit:included-toml-citation-resolves-an-unpublished-definition-for-public-cut´
    #[test]
    fn included_toml_citation_resolves_an_unpublished_definition_for_public_cut() {
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:withheld' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        fs::create_dir_all(root.path().join("docs/public")).expect("public directory");
        fs::create_dir_all(root.path().join("private")).expect("excluded directory");
        fs::write(
            root.path().join("private/labels.md"),
            "# Withheld requirement\n\n`req:site:withheld`\n",
        )
        .expect("excluded definition");
        let shape_path = root.path().join(".linter/shape.toml");
        let shape = fs::read_to_string(&shape_path).expect("shape declaration");
        fs::write(
            shape_path,
            shape.replace(
                "ignore = []",
                "ignore = [{ name = 'private', pattern = '%s\"private/\" *VCHAR' }]",
            ),
        )
        .expect("excluded path");
        fs::write(
            root.path().join("docs/public/unpublished-labels.toml"),
            "namespace = 'class.linter.unpublished-labels'\nversion = [1, 0, 0]\n[[labels]]\nlabel = 'req:site:withheld'\nowner = 'PROJECTA'\npath_class = 'private/'\n",
        )
        .expect("unpublished register");
        let owners_path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&owners_path).expect("owner declaration");
        fs::write(
            owners_path,
            format!("{owners}\nunpublished = 'docs/public/unpublished-labels.toml'\n"),
        )
        .expect("unpublished path");
        track_all(root.path());
        let before_cut = plan(&root);
        let exported =
            crate::export::citation_sites_with_plan(&before_cut).expect("complete graph");
        assert!(exported.sites.iter().any(|site| {
            site.citing_path == std::path::Path::new("docs/edges.toml")
                && site.label == "req:site:withheld"
                && site.surface == crate::engine::Surface::Unpublished
                && site.path_class.as_deref() == Some("private/")
        }));
        fs::remove_file(root.path().join("private/labels.md")).expect("cut excluded definition");
        let cut = plan(&root);
        let report = crate::application::check_with_plan(&cut);
        assert_eq!(
            report.citations_resolved_unpublished, 1,
            "{:#?}",
            report.findings
        );
        assert!(!report.findings.iter().any(|reported| matches!(
            reported.finding,
            Finding::DeadUnpublishedLabel { .. } | Finding::UnresolvedCitation { .. }
        )));
    }

    /// A TOML address naming another local owner's label resolves, and is still reported because the root owner may not cite another local owner.
    /// ´test:unit:imported-address-resolves-target-and-reports-root-policy-reach´
    #[test]
    fn imported_address_resolves_target_and_reports_root_policy_reach() {
        let root = cross_owner_fixture();
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(findings.len(), 0, "{findings:?}");
        assert_eq!(sites.len(), 1);
        assert!(matches!(
            sites[0].occurrence.form(),
            Form::ImportedCitation { .. }
        ));
        let report = crate::application::check_with_plan(&plan(&root));
        assert_eq!(report.citations_resolved, 1, "{:#?}", report.findings);
        assert!(
            report
                .findings
                .iter()
                .any(|reported| matches!(&reported.finding,
            Finding::PolicyImport { location, .. } if location.is_data())),
            "{:#?}",
            report.findings
        );
    }

    /// Dependency harvesting includes the declared TOML import edge with its source location.
    /// ´test:unit:dependency-harvest-includes-a-declared-toml-import´
    #[test]
    fn dependency_harvest_includes_a_declared_toml_import() {
        let root = cross_owner_fixture();
        let edges =
            crate::application::harvest_citations_with_plan(&plan(&root)).expect("complete graph");
        assert!(edges.iter().any(|edge| {
            edge.owner == "PROJECTA"
                && edge.target == "GENERIC"
                && edge.location.path() == std::path::Path::new("docs/edges.toml")
                && edge.location.is_data()
        }));
    }

    /// An address with an unknown owner is reported as an unregistered prefix, and one whose label nobody mints as an unresolved citation.
    /// ´test:unit:unknown-owner-and-missing-label-keep-resolution-findings´
    #[test]
    fn unknown_owner_and_missing_label_keep_resolution_findings() {
        for owner in ["UNKNOWN", "UNKNOWN-DESIGN"] {
            let root = fixture(
                &format!("edges = [{{ endpoint = '{owner}::req:site:one' }}]\n"),
                "docs/edges.toml",
                "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
            );
            let report = crate::application::check_with_plan(&plan(&root));
            assert!(
                report
                    .findings
                    .iter()
                    .any(|reported| matches!(&reported.finding, Finding::UnregisteredPrefix { location, .. }
                        if location.is_data() && location.path() == std::path::Path::new("docs/edges.toml")))
            );
        }
        let root = cross_owner_fixture();
        fs::write(
            root.path().join("docs/labels.md"),
            "# Requirement\n\n`req:site:other`\n",
        )
        .expect("renamed label");
        let report = crate::application::check_with_plan(&plan(&root));
        assert!(
            report
                .findings
                .iter()
                .any(|reported| matches!(reported.finding, Finding::UnresolvedCitation { .. }))
        );
    }

    /// When a TOML address names the wrong owner, the suggested repair names the owner that mints the label, in the TOML form.
    /// ´test:unit:moved-owner-repair-uses-toml-address-spelling´
    #[test]
    fn moved_owner_repair_uses_toml_address_spelling() {
        let root = cross_owner_fixture();
        let owners_path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&owners_path).expect("owner declaration");
        fs::write(
            owners_path,
            owners.replace("root_owner = \"PROJECTA\"", "root_owner = \"GENERIC\""),
        )
        .expect("non-root citing owner");
        fs::write(
            root.path().join("docs/edges.toml"),
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
        )
        .expect("stale owner address");
        let report = crate::application::check_with_plan(&plan(&root));
        assert!(
            report
                .findings
                .iter()
                .any(|reported| matches!(&reported.finding,
            Finding::UnresolvedCitationWantingImport { suggestion, .. }
                if suggestion == "GENERIC::req:site:one")),
            "{:#?}",
            report.findings
        );
    }

    /// A non-root TOML citation to another owner reports missing reach until
    /// the owner edge is declared.
    /// ´test:unit:imported-address-without-declared-reach-is-refused´
    #[test]
    fn imported_address_without_declared_reach_is_refused() {
        let root = cross_owner_fixture();
        let owners_path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&owners_path).expect("owner declaration");
        let without_reach = owners
            .replace("root_owner = \"PROJECTA\"", "root_owner = \"GENERIC\"")
            .replace(
                "may_cite = [{ owner = \"PROJECTA\", target = \"GENERIC\" }]",
                "may_cite = []",
            );
        fs::write(&owners_path, &without_reach).expect("remove declared reach");
        let report = crate::application::check_with_plan(&plan(&root));
        assert!(
            report
                .findings
                .iter()
                .any(|reported| matches!(reported.finding, Finding::UnreachedImport { .. })),
            "{:#?}",
            report.findings
        );
        fs::write(
            &owners_path,
            without_reach.replace(
                "may_cite = []",
                "may_cite = [{ owner = \"PROJECTA\", target = \"GENERIC\" }]",
            ),
        )
        .expect("restore declared reach");
        let admitted = crate::application::check_with_plan(&plan(&root));
        assert_eq!(admitted.citations_resolved, 1);
        assert!(
            !admitted
                .findings
                .iter()
                .any(|reported| matches!(reported.finding, Finding::UnreachedImport { .. })),
            "{:#?}",
            admitted.findings
        );
    }

    /// A root TOML citation to a member still receives a prose reach refusal,
    /// even when the owner declaration names an edge.
    /// ´test:unit:root-toml-citation-to-a-member-is-refused-as-prose-reach´
    #[test]
    fn root_toml_citation_to_a_member_is_refused_as_prose_reach() {
        let root = cross_owner_fixture();
        fs::create_dir_all(root.path().join("member/docs")).expect("member docs");
        fs::create_dir_all(root.path().join("member/src")).expect("member source");
        fs::create_dir_all(root.path().join("src")).expect("root source");
        fs::rename(
            root.path().join("docs/labels.md"),
            root.path().join("member/docs/labels.md"),
        )
        .expect("move the cited document into the member");
        fs::write(root.path().join("Cargo.toml"), "[workspace]\nmembers = ['member']\n[package]\nname = 'root-crate'\nversion = '0.1.0'\n").expect("root manifest");
        fs::write(root.path().join("src/lib.rs"), "pub fn root() {}\n").expect("root source");
        fs::write(
            root.path().join("member/Cargo.toml"),
            "[package]\nname = 'member-crate'\nversion = '0.1.0'\n",
        )
        .expect("member manifest");
        fs::write(
            root.path().join("member/src/lib.rs"),
            "pub fn member() {}\n",
        )
        .expect("member source");
        let owners_path = root.path().join(".linter/owners.toml");
        fs::write(owners_path,
            "namespace = \"org.example.linter.owners\"\nversion = [1, 0, 0]\n\nroot_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"GENERIC\"]\npartitions = [{ name = 'root-data', owner = 'PROJECTA', pattern = '%s\"docs/edges.toml\"' }, { name = 'member', owner = 'GENERIC', pattern = '%s\"member\" [ \"/\" *VCHAR ]' }]\nmay_cite = [{ owner = 'PROJECTA', target = 'GENERIC' }]\n"
        ).expect("member owner partition");
        track_all(root.path());
        let report = crate::application::check_with_plan(&plan(&root));
        assert!(
            report.findings.iter().any(|reported| matches!(
                reported.finding,
                Finding::PolicyImport {
                    crateless: false,
                    ..
                }
            )),
            "{:#?}",
            report.findings
        );
    }

    fn imported_moved_fixture() -> tempfile::TempDir {
        let root = fixture(
            "edges = [{ endpoint = 'GENERIC::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        fs::create_dir_all(root.path().join("member/docs")).expect("member docs");
        fs::create_dir_all(root.path().join("member/src")).expect("member source");
        fs::create_dir_all(root.path().join("src")).expect("root source");
        fs::write(
            root.path().join("member/docs/labels.md"),
            "# Requirement\n\n`req:site:one`\n",
        )
        .expect("moved label");
        fs::write(root.path().join("Cargo.toml"), "[workspace]\nmembers = ['member']\n[package]\nname = 'root-crate'\nversion = '0.1.0'\n").expect("root manifest");
        fs::write(root.path().join("src/lib.rs"), "pub fn root() {}\n").expect("root source");
        fs::write(
            root.path().join("member/Cargo.toml"),
            "[package]\nname = 'member-crate'\nversion = '0.1.0'\n",
        )
        .expect("member manifest");
        fs::write(
            root.path().join("member/src/lib.rs"),
            "pub fn member() {}\n",
        )
        .expect("member source");
        let partitions = [
            OwnerRow {
                name: "data".to_owned(),
                owner: "PROJECTA".to_owned(),
                pattern: AbnfPattern::parse("%s\"docs/edges.toml\"").expect("data"),
            },
            OwnerRow {
                name: "old".to_owned(),
                owner: "GENERIC".to_owned(),
                pattern: AbnfPattern::parse("%s\"old\" [ \"/\" *VCHAR ]").expect("old"),
            },
            OwnerRow {
                name: "member".to_owned(),
                owner: "MEMBER".to_owned(),
                pattern: AbnfPattern::parse("%s\"member\" [ \"/\" *VCHAR ]").expect("member"),
            },
        ];
        let mut policies: Vec<Pair> = [
            "labels.mints-well-formed",
            "labels.mints-unique",
            "labels.citations-local-resolve",
            "labels.citations-import-form",
            "labels.citations-imported-resolve",
            "owners.reach-conform",
            "labels.data-citations",
        ]
        .map(|policy| Pair::singleton("PROJECTA", policy))
        .to_vec();
        policies.extend(
            [
                "labels.mints-well-formed",
                "labels.mints-unique",
                "owners.reach-conform",
            ]
            .map(|policy| Pair::singleton("MEMBER", policy)),
        );
        declare_surface(root.path(), &partitions, &policies);
        let owners_path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&owners_path).expect("owners");
        fs::write(owners_path, owners.replace("may_cite = []", "may_cite = [{ owner = 'PROJECTA', target = 'GENERIC' }, { owner = 'PROJECTA', target = 'MEMBER' }]"))
            .expect("reach rows");
        track_all(root.path());
        root
    }

    /// A moved imported label does not receive a repair suggestion when prose reach forbids the target owner.
    /// ´test:unit:imported-moved-label-repair-is-blocked-by-prose-reach´
    #[test]
    fn imported_moved_label_repair_is_blocked_by_prose_reach() {
        let root = imported_moved_fixture();
        let report = crate::application::check_with_plan(&plan(&root));
        assert!(report.findings.iter().any(|reported| matches!(&reported.finding,
            Finding::UnresolvedCitationBlockedImport { minting_owner, .. } if minting_owner == "MEMBER")), "{:#?}", report.findings);
    }

    /// When both local and forbidden imported owners could repair a moved label, the suggestion selects the admissible local owner.
    /// ´test:unit:moved-label-repair-prefers-an-admissible-owner´
    #[test]
    fn moved_label_repair_prefers_an_admissible_owner() {
        let root = imported_moved_fixture();
        fs::write(
            root.path().join("docs/root-label.md"),
            "# Root label\n\n`req:site:one`\n",
        )
        .expect("admissible mint");
        let owners_path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&owners_path).expect("owner declaration");
        let updated = owners.replace("%s\\\"docs/edges.toml\\\"", "%s\\\"docs/\\\" *VCHAR");
        assert_ne!(owners, updated, "fixture owner pattern must be updated");
        assert!(
            AbnfPattern::parse("%s\"docs/\" *VCHAR")
                .expect("root docs pattern")
                .admits("docs/root-label.md")
        );
        fs::write(owners_path, updated).expect("include root label in owner partition");
        track_all(root.path());
        let report = crate::application::check_with_plan(&plan(&root));
        assert!(
            report
                .findings
                .iter()
                .any(|reported| matches!(&reported.finding,
            Finding::UnresolvedCitationWantingImport { minting_owner, suggestion, .. }
                if minting_owner == "PROJECTA" && suggestion == "req:site:one")
                    && reported
                        .message
                        .contains("names an owner that does not mint it")),
            "{:#?}",
            report.findings
        );
    }

    /// A mixed TOML array with malformed selected values and missing keys reports the bad values and missing keys separately.
    /// ´test:unit:malformed-selected-values-and-missing-keys-are-findings´
    #[test]
    fn malformed_selected_values_and_missing_keys_are_findings() {
        let root = fixture(
            "metadata = 'untouched'\nedges = [{ endpoint = 'ordinary words' }, { other = 1 }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let (sites, findings) = collect(&plan(&root));
        assert!(sites.is_empty());
        assert_eq!(
            findings
                .iter()
                .filter(|finding| matches!(finding, Finding::DataCitationBadValue { .. }))
                .count(),
            1
        );
        assert_eq!(
            findings
                .iter()
                .filter(|finding| matches!(finding, Finding::DataCitationMissingKey { .. }))
                .count(),
            1
        );
        assert!(findings.iter().any(|finding| matches!(finding,
            Finding::DataCitationMissingKey { location, .. } if location.line() == 2)));
    }

    /// Nested array selection accepts a string citation and reports a selected numeric value as bad data.
    /// ´test:unit:non-string-values-and-nested-array-paths-are-checked´
    #[test]
    fn non_string_values_and_nested_array_paths_are_checked() {
        let root = fixture(
            "edges = [[{ endpoint = 7 }], [{ endpoint = 'PROJECTA::req:site:one' }]]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { each = true }, { key = 'endpoint' }]",
        );
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(sites.len(), 1);
        assert_eq!(
            findings
                .iter()
                .filter(|finding| matches!(finding, Finding::DataCitationBadValue { .. }))
                .count(),
            1
        );
        let root = fixture(
            "[[edges]]\nendpoint = 'PROJECTA::req:site:one'\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { index = 0 }, { key = 'endpoint' }]",
        );
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(sites.len(), 1);
        assert_eq!(findings.len(), 0, "{findings:?}");
    }

    /// A wildcard over the wrong TOML shape and a missing array index produce distinct findings while valid sites remain selected.
    /// ´test:unit:mixed-shape-wildcard-and-missing-index-raise-findings´
    #[test]
    fn mixed_shape_wildcard_and_missing_index_raise_findings() {
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }, 'stale']\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(sites.len(), 1);
        assert!(findings.iter().any(|finding| matches!(finding,
            Finding::DataCitationBadValue { value, .. } if value.contains("wrong shape"))));
        let root = fixture(
            "edges = [[{ endpoint = 'PROJECTA::req:site:one' }], []]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { index = 0 }, { key = 'endpoint' }]",
        );
        let (_, findings) = collect(&plan(&root));
        assert!(findings.iter().any(|finding| matches!(finding,
            Finding::DataCitationBadValue { value, .. } if value.contains("no selected index"))));
    }

    /// Unselected TOML metadata of different value types produces no citation findings while the selected value remains a site.
    /// ´test:unit:unselected-metadata-of-every-toml-type-remains-data´
    #[test]
    fn unselected_metadata_of_every_toml_type_remains_data() {
        let root = fixture(
            "checked = 2026-12-08T10:20:30Z\nflag = true\ncount = 7\nratio = 1.5\nmeta = { nested = ['ordinary', 2026-12-08] }\nedges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(sites.len(), 1);
        assert!(findings.is_empty(), "{findings:?}");
    }

    /// An empty selected citation and a malformed TOML source produce bad-value findings without treating metadata as citations.
    /// ´test:unit:malformed-source-and-empty-citation-values-fail-without-scanning-metadata´
    #[test]
    fn malformed_source_and_empty_citation_values_fail_without_scanning_metadata() {
        let root = fixture(
            "metadata = 'ordinary'\nedges = [{ endpoint = '' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let (_, findings) = collect(&plan(&root));
        assert_eq!(
            findings
                .iter()
                .filter(|finding| matches!(finding, Finding::DataCitationBadValue { .. }))
                .count(),
            1
        );
        fs::write(
            root.path().join("docs/edges.toml"),
            "metadata = 'ordinary'\nedges = [\n",
        )
        .expect("malformed TOML");
        let (_, findings) = collect(&plan(&root));
        assert!(findings.iter().any(|finding| matches!(finding,
            Finding::SourceParseFailure { message: value, .. } if value.starts_with("malformed TOML source:"))));
    }

    /// A selected TOML file that vanishes after planning names the path and the command for staging its deletion.
    /// ´test:unit:selected-file-read-failure-keeps-the-io-reason´
    #[test]
    fn selected_file_read_failure_keeps_the_io_reason() {
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let plan = plan(&root);
        fs::remove_file(root.path().join("docs/edges.toml")).expect("remove after planning");
        let (_, findings) = collect(&plan);
        assert!(findings.iter().any(|finding| matches!(finding,
            Finding::TraversalFailure { path, message }
                if path == "docs/edges.toml" && message.contains("git rm -- docs/edges.toml"))));
    }

    /// When a selected TOML file belongs to another owner, ownership mismatch
    /// is the only finding even if its value is malformed or the file disappears.
    /// ´test:unit:owner-mismatch-is-a-finding-before-value-decoding´
    #[test]
    fn owner_mismatch_is_a_finding_before_value_decoding() {
        let root = cross_owner_fixture();
        fs::write(
            root.path().join("docs/edges.toml"),
            "edges = [{ endpoint = 'ordinary words' }]\n",
        )
        .expect("malformed selected value");
        let owners_path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&owners_path).expect("owner declaration");
        fs::write(
            owners_path,
            owners.replace(
                "name = \"root-data\", owner = \"PROJECTA\"",
                "name = \"root-data\", owner = \"GENERIC\"",
            ),
        )
        .expect("reattributed data file");
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(sites.len(), 0);
        assert!(
            matches!(findings.as_slice(), [Finding::DataCitationOwnerMismatch { actual, .. }] if actual.as_deref() == Some("GENERIC")),
            "{findings:?}"
        );

        let plan = plan(&root);
        fs::remove_file(root.path().join("docs/edges.toml")).expect("remove after planning");
        let (sites, findings) = collect(&plan);
        assert!(sites.is_empty());
        assert!(
            matches!(findings.as_slice(), [Finding::DataCitationOwnerMismatch { actual, .. }] if actual.as_deref() == Some("GENERIC")),
            "{findings:?}"
        );
    }

    /// An absent-file finding is attributed to the owner that declared the TOML citation row.
    /// ´test:unit:declaration-findings-belong-to-the-declaring-owner´
    #[test]
    fn declaration_findings_belong_to_the_declaring_owner() {
        let root = cross_owner_fixture();
        let plan = plan(&root);
        let finding = Finding::DataCitationAbsentFile {
            path: "docs/missing.toml".to_owned(),
            owner: "GENERIC".to_owned(),
            entry: "endpoints.endpoints".to_owned(),
            location: crate::finding::Location::new(
                std::path::Path::new(".linter/policy-data-citations.toml"),
                "",
                0,
            ),
        };
        assert_eq!(
            crate::application::governing_owner(plan.topology().partition(), &finding),
            Some("GENERIC")
        );
    }

    /// An empty selected array is reported as an empty selection, and a missing file as absent.
    /// ´test:unit:empty-array-and-absent-file-have-distinct-findings´
    #[test]
    fn empty_array_and_absent_file_have_distinct_findings() {
        let root = fixture(
            "edges = []\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }]",
        );
        let (_, findings) = collect(&plan(&root));
        assert!(
            findings
                .iter()
                .any(|finding| matches!(finding, Finding::DataCitationEmptySelection { .. }))
        );
        let root = fixture(
            "edges = []\n",
            "docs/missing.toml",
            "[{ key = 'edges' }, { each = true }]",
        );
        let (_, findings) = collect(&plan(&root));
        assert!(
            findings
                .iter()
                .any(|finding| matches!(finding, Finding::DataCitationAbsentFile { .. }))
        );
    }

    /// An absent TOML file points to the loaded declaration member that selected it.
    /// ´test:unit:absent-file-points-to-the-loaded-declaration-member´
    #[test]
    fn absent_file_points_to_the_loaded_declaration_member() {
        let root = fixture(
            "edges = []\n",
            "docs/missing.toml",
            "[{ key = 'edges' }, { each = true }]",
        );
        fs::rename(
            root.path().join(".linter/policy-data-citations.toml"),
            root.path().join(".linter/policy-other.toml"),
        )
        .expect("rename declaration member");
        track_all(root.path());
        let (_, findings) = collect(&plan(&root));
        assert!(findings.iter().any(|finding| matches!(finding,
            Finding::DataCitationAbsentFile { location, .. }
                if location.path() == std::path::Path::new(".linter/policy-other.toml") && location.line() > 1)));
    }

    /// Repeated declaration patterns retain distinct nonzero offsets even with basic strings in the same row.
    /// ´test:unit:declaration-row-spans-distinguish-repeated-patterns-and-basic-strings´
    #[test]
    fn declaration_row_spans_distinguish_repeated_patterns_and_basic_strings() {
        let root = fixture("edges = []\n", "docs/missing.toml", "[{ key = 'edges' }]");
        let declaration = root.path().join(".linter/policy-data-citations.toml");
        fs::write(declaration,
            "namespace = \"class.linter.policy.labels.data-citations\"\nversion = [1, 0, 0]\n[set.toml-citation]\nfirst = { segments = [{ key = 'edges' }] }\nsecond = { segments = [{ key = 'edges' }] }\n[owners.PROJECTA.toml-citation]\ninclude = [{ name = 'first', toml-citation = 'first', pattern = \"%s\\\"docs/missing.toml\\\"\" }, { name = 'second', toml-citation = 'second', pattern = \"%s\\\"docs/missing.toml\\\"\" }]\n"
        ).expect("two literal rows");
        let (_, findings) = collect(&plan(&root));
        let offsets: Vec<_> = findings
            .iter()
            .filter_map(|finding| match finding {
                Finding::DataCitationAbsentFile { location, .. } => Some(location.offset()),
                _ => None,
            })
            .collect();
        assert_eq!(offsets.len(), 2, "{findings:?}");
        assert_ne!(offsets[0], offsets[1]);
        assert!(offsets.iter().all(|offset| *offset > 0));
    }

    /// An ignored TOML source reports its exclusion instead of an absent-file finding.
    /// ´test:unit:ignored-file-is-not-treated-as-an-absent-file´
    #[test]
    fn ignored_file_is_not_treated_as_an_absent_file() {
        let root = fixture(
            "edges = []\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }]",
        );
        let shape_path = root.path().join(".linter/shape.toml");
        let shape = fs::read_to_string(&shape_path).expect("shape declaration");
        fs::write(
            shape_path,
            shape.replace(
                "ignore = []",
                "ignore = [{ name = 'edges', pattern = '%s\"docs/edges.toml\"' }]",
            ),
        )
        .expect("ignored source");
        let (_, findings) = collect(&plan(&root));
        assert!(findings.iter().any(|finding| matches!(finding,
            Finding::DataCitationIgnoredFile { exclusions, .. } if exclusions.len() == 1 && exclusions[0] == "edges")));
        assert!(
            !findings
                .iter()
                .any(|finding| matches!(finding, Finding::DataCitationAbsentFile { .. }))
        );
    }

    /// Quoted dotted keys, inline tables, and preceding Unicode keep the selected value's concrete line, column, and key path.
    /// ´test:unit:quoted-dotted-keys-inline-tables-and-unicode-keep-concrete-locations´
    #[test]
    fn quoted_dotted_keys_inline_tables_and_unicode_keep_concrete_locations() {
        let root = fixture(
            "[\"a.b\"]\nedges = [{ note = 'é', endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'a.b' }, { key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(findings.len(), 0, "{findings:?}");
        assert_eq!(sites.len(), 1);
        let location = sites[0].occurrence.location();
        assert_eq!(location.line(), 2);
        assert_eq!(location.column(), 35);
        assert_eq!(
            serde_json::to_value(location).expect("data location")["key_path"],
            "\"a.b\".edges.0.endpoint"
        );
    }

    /// Two equal TOML values at different array positions remain two citation sites.
    /// ´test:unit:equal-values-at-distinct-array-positions-remain-distinct-sites´
    #[test]
    fn equal_values_at_distinct_array_positions_remain_distinct_sites() {
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }, { endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(sites.len(), 2);
        assert_eq!(findings.len(), 0, "{findings:?}");
    }

    /// Overlapping TOML declarations retain both selecting entries on one value site without duplicating that site.
    /// ´test:unit:overlapping-declarations-deduplicate-values-and-keep-both-selectors´
    #[test]
    fn overlapping_declarations_deduplicate_values_and_keep_both_selectors() {
        let root = fixture(
            "edges = [{ endpoint = 'PROJECTA::req:site:one' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        fs::write(root.path().join(".linter/policy-data-citations.toml"),
            "namespace = \"class.linter.policy.labels.data-citations\"\nversion = [1, 0, 0]\n\n[set.toml-citation]\nfirst = { segments = [{ key = 'edges' }, { each = true }, { key = 'endpoint' }] }\nsecond = { segments = [{ key = 'edges' }, { each = true }, { key = 'endpoint' }] }\n\n[owners.PROJECTA.toml-citation]\ninclude = [{ name = 'first', toml-citation = 'first', pattern = '%s\"docs/edges.toml\"' }, { name = 'second', toml-citation = 'second', pattern = '%s\"docs/edges.toml\"' }]\n"
        ).expect("overlapping declaration");
        let (sites, findings) = collect(&plan(&root));
        assert_eq!(findings.len(), 0, "{findings:?}");
        assert_eq!(sites.len(), 1);
        let location = serde_json::to_value(sites[0].occurrence.location()).expect("located site");
        assert_eq!(
            location["selecting_entries"].as_array().map(Vec::len),
            Some(2)
        );
    }

    /// A data-citation row is refused unless its selector begins with a key, its pattern names one literal TOML path inside the repository, and it has no exclusion.
    /// ´test:unit:invalid-literal-path-and-general-pattern-refuse-configuration´
    #[test]
    fn invalid_literal_path_and_general_pattern_refuse_configuration() {
        let root = fixture("edges = []\n", "docs/edges.toml", "[]");
        assert!(
            configuration(root.path())
                .refusals()
                .iter()
                .any(|refusal| refusal.to_string().contains("beginning with a key"))
        );
        let root = fixture("edges = []\n", "docs/edges.toml", "[{ each = true }]");
        assert!(
            configuration(root.path())
                .refusals()
                .iter()
                .any(|refusal| refusal.to_string().contains("beginning with a key"))
        );
        let root = fixture("edges = []\n", "../outside.toml", "[{ key = 'edges' }]");
        assert!(
            configuration(root.path())
                .refusals()
                .iter()
                .any(|refusal| refusal.to_string().contains("literal normalized"))
        );
        let root = fixture("edges = []\n", "docs/edges.toml", "[{ key = 'edges' }]");
        let declaration = root.path().join(".linter/policy-data-citations.toml");
        let text = fs::read_to_string(&declaration).expect("data declaration");
        fs::write(
            declaration,
            text.replace(
                "%s\"docs/edges.toml\"",
                "%s\"docs/a.toml\" / %s\"docs/b.toml\"",
            ),
        )
        .expect("alternating selector");
        assert!(
            configuration(root.path())
                .refusals()
                .iter()
                .any(|refusal| refusal.to_string().contains("literal normalized"))
        );
        let root = fixture("edges = []\n", "docs/edges.toml", "[{ key = 'edges' }]");
        let declaration = root.path().join(".linter/policy-data-citations.toml");
        let text = fs::read_to_string(&declaration).expect("data declaration");
        fs::write(
            declaration,
            text.replace("%s\"docs/edges.toml\"", "%i\"docs/edges.toml\""),
        )
        .expect("case-insensitive selector");
        assert!(
            configuration(root.path())
                .refusals()
                .iter()
                .any(|refusal| refusal.to_string().contains("literal normalized"))
        );
        let root = fixture("edges = []\n", "docs/edges.toml", "[{ key = 'edges' }]");
        let declaration = root.path().join(".linter/policy-data-citations.toml");
        let mut text = fs::read_to_string(&declaration).expect("data declaration");
        text.push_str("exclude = [{ name = 'hidden', pattern = '%s\"docs/edges.toml\"' }]\n");
        fs::write(declaration, text).expect("unsupported exclusion");
        assert!(
            configuration(root.path())
                .refusals()
                .iter()
                .any(|refusal| refusal.to_string().contains("exclusions are not part"))
        );
        let root = fixture("edges = []\n", "docs/edges.toml", "[{ key = 'edges' }]");
        let declaration = root.path().join(".linter/policy-data-citations.toml");
        let text = fs::read_to_string(&declaration).expect("data declaration");
        fs::write(declaration, text.replace("%s\"docs/edges.toml\"", "*VCHAR"))
            .expect("general selector");
        assert!(
            configuration(root.path())
                .refusals()
                .iter()
                .any(|refusal| refusal.to_string().contains("literal normalized"))
        );
    }

    /// A parameter-only TOML declaration loads, while an owner section without its activated policy refuses.
    /// ´test:unit:set-only-declaration-loads-but-unactivated-owner-section-refuses´
    #[test]
    fn set_only_declaration_loads_but_unactivated_owner_section_refuses() {
        let root = fixture("edges = []\n", "docs/edges.toml", "[{ key = 'edges' }]");
        let partition = OwnerRow {
            name: "root".to_owned(),
            owner: "PROJECTA".to_owned(),
            pattern: AbnfPattern::parse("*VCHAR").expect("root pattern"),
        };
        let policies = [
            "labels.mints-well-formed",
            "labels.mints-unique",
            "labels.citations-local-resolve",
            "labels.citations-import-form",
            "labels.citations-imported-resolve",
            "owners.reach-conform",
        ]
        .map(|policy| Pair::singleton("PROJECTA", policy));
        declare_surface(root.path(), &[partition], &policies);
        let declaration = root.path().join(".linter/policy-data-citations.toml");
        let set_only = "namespace = \"class.linter.policy.labels.data-citations\"\nversion = [1, 0, 0]\n[set.toml-citation]\nendpoints = { segments = [{ key = 'edges' }] }\n";
        fs::write(&declaration, set_only).expect("set-only document");
        assert_eq!(configuration(root.path()).refusals().len(), 0);
        fs::write(declaration, format!("{set_only}\n[owners.PROJECTA.toml-citation]\ninclude = [{{ name = 'edges', toml-citation = 'endpoints', pattern = '%s\"docs/edges.toml\"' }}]\n"))
            .expect("unactivated owner section");
        assert!(configuration(root.path()).refusals().iter().any(|refusal| {
            refusal
                .to_string()
                .contains("section has no labels.data-citations activation")
        }));
    }

    /// Appending a typed allowance for one bad selected TOML value makes the next check report it as tolerated.
    /// ´test:unit:typed-allowance-tolerates-one-bad-data-value´
    #[test]
    fn typed_allowance_tolerates_one_bad_data_value() {
        let root = fixture(
            "edges = [{ endpoint = 'ordinary words' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let first = crate::application::check_with_plan(&plan(&root));
        let finding = first
            .findings
            .iter()
            .find(|reported| matches!(reported.finding, Finding::DataCitationBadValue { .. }))
            .expect("bad selected value");
        assert!(finding.finding.allowance_subject().is_some());
        let generated = crate::control::maintain_generated_with_plan(
            plan(&root).control_write(),
            crate::control::MaintenanceMode::Append,
            &["PROJECTA".into()],
            &["labels.data-citations".into()],
        );
        assert!(
            matches!(generated, crate::Control::Completed { .. }),
            "{generated:?}"
        );
        let second = crate::application::check_with_plan(&plan(&root));
        assert!(second.findings.iter().any(|reported| matches!(
            reported.finding,
            Finding::DataCitationBadValue { .. }
        ) && reported.tolerated));
    }

    /// Appending an unsupported family data-citation allowance reports the skipped target and preserves the list bytes.
    /// ´test:unit:family-deployed-data-citation-allowance-stays-unavailable´
    #[test]
    fn family_deployed_data_citation_allowance_stays_unavailable() {
        let root = fixture(
            "edges = [{ endpoint = 'ordinary words' }]\n",
            "docs/edges.toml",
            "[{ key = 'edges' }, { each = true }, { key = 'endpoint' }]",
        );
        let path = root.path().join(".linter/lists.toml");
        let lists = fs::read_to_string(&path).expect("lists");
        fs::write(
            &path,
            format!(
                "{lists}\n[PROJECTA.\"policy.labels.data-citations\".endpoints]\nallowances = []\n"
            ),
        )
        .expect("family allowance table");
        track_all(root.path());
        let before = fs::read(&path).expect("before");
        let plan = plan(&root);
        let pair = Pair {
            owner: "PROJECTA".into(),
            policy: "policy.labels.data-citations".into(),
            family: Some("endpoints".into()),
        };
        assert_eq!(
            plan.snapshot().program(&pair),
            Some("labels.data-citations")
        );
        let result = crate::control::maintain_generated_with_plan(
            plan.control_write(),
            crate::control::MaintenanceMode::Append,
            &["PROJECTA".into()],
            &["policy.labels.data-citations".into()],
        );
        let crate::Control::Completed { bytes, .. } = result else {
            panic!("append refused: {result:?}");
        };
        let response: serde_json::Value = serde_json::from_slice(&bytes).expect("response");
        assert!(
            response["skipped_pairs"]
                .as_array()
                .is_some_and(|pairs| !pairs.is_empty())
        );
        assert!(
            response
                .to_string()
                .contains("family-keyed allowance pairs are unavailable")
        );
        assert_eq!(fs::read(&path).expect("after"), before);
    }

    /// A matching allowance leaves the unresolved TOML endpoint visible as a tolerated finding.
    /// ´test:unit:stale-endpoint-allowance-keeps-the-resolution-finding-visible´
    #[test]
    fn stale_endpoint_allowance_keeps_the_resolution_finding_visible() {
        let root = cross_owner_fixture();
        fs::write(
            root.path().join("docs/labels.md"),
            "# Requirement\n\n`req:site:other`\n",
        )
        .expect("stale endpoint");
        let first = crate::application::check_with_plan(&plan(&root));
        let finding = first
            .findings
            .iter()
            .find(|reported| matches!(reported.finding, Finding::UnresolvedCitation { .. }))
            .expect("unresolved data citation");
        let subject = finding.finding.allowance_subject().expect("subject");
        let lists_path = root.path().join(".linter/lists.toml");
        let crate::snapshot::Configuration::Present(snapshot) = configuration(root.path()) else {
            panic!("snapshot")
        };
        let mut lists = snapshot.lists().clone();
        let pair = crate::snapshot::Pair::singleton("PROJECTA", "labels.data-citations");
        let Some(crate::snapshot::Rows::Allowances(rows)) = lists.get_mut(&pair) else {
            panic!("allowance rows")
        };
        rows.push(crate::snapshot::Allowance {
            subject,
            maximum: 1,
        });
        let rendered = crate::render_lists(&snapshot.list_keys(), &lists);
        fs::write(
            lists_path,
            format!("namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n{rendered}"),
        )
        .expect("typed allowance");
        let second = crate::application::check_with_plan(&plan(&root));
        assert!(second.findings.iter().any(|reported| matches!(
            reported.finding,
            Finding::UnresolvedCitation { .. }
        ) && reported.tolerated));
    }

    /// The span of a nested TOML value covers exactly its source text, and a key containing a dot or a quote is shown as one quoted key.
    /// ´test:unit:nested-toml-spans-locate-values-and-keep-quoted-keys-whole´
    #[test]
    fn nested_toml_spans_locate_values_and_keep_quoted_keys_whole() {
        let text = "title = 'é'\n[\"a.b\"]\nedges = [{ endpoint = 'ROOT::req:site:one' }]\n";
        let root: BTreeMap<String, toml::Spanned<Node>> =
            toml::from_str(text).expect("nested TOML with spans");
        let Node::Table(table) = root["a.b"].get_ref() else {
            panic!("a dotted quoted key stays one table key");
        };
        let Node::Array(edges) = table["edges"].get_ref() else {
            panic!("an array")
        };
        let Node::Table(edge) = edges[0].get_ref() else {
            panic!("an inline table")
        };
        assert_eq!(&text[edge["endpoint"].span()], "'ROOT::req:site:one'");
        assert_eq!(
            path_display_keys(&["a.b".to_owned(), "edges".to_owned()]),
            "\"a.b\".edges"
        );
        assert_eq!(path_display_keys(&["a\"b".to_owned()]), "'a\"b'");
    }
}
