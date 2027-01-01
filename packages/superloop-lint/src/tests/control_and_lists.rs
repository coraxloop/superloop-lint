// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Control protocol, list comparison, and atomic maintenance tests.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`empty_family_allowance_checks_and_writes_unchanged`] | control | An empty family-keyed allowance table grants no capacity, passes check, and leaves list bytes unchanged in write maintenance. |
//! | [`generated_path_count_moves_in_one_direction_at_a_time`] | control | Generated append raises path counts and write lowers them without changing an idempotent append. |
//! | [`unsupported_observer_keeps_rows_with_explanation`] | control | Unsupported reference migration observation leaves rows in place and explains its incomplete coverage. A reference migration without a generated observer retains its declared rows. |
//! | [`unsupported_allowance_row_explains_manual_removal`] |  | An unsupported typed row stays in place with a manual-removal direction and no failure. |
//! | [`generated_profile_allowance_uses_the_emitted_subject`] | control | The generator records the parsed profile label and audit reads the resulting typed row. |
//! | [`statement_allowance_round_trips_through_maintenance_and_check`] |  | Append records a silent test under the statement key, check tolerates it but reports spare capacity, writing a sentence removes its allowance, and the retired key refuses. |
//! | [`typed_subject_raises_and_partially_lowers`] | control | A typed citation row rises from one occurrence to two and lowers back to one. A typed subject is raised and lowered by its observed occurrence count. |
//! | [`analysis_tolerance_stays_aligned_beside_unused_capacity`] | control | A tolerated analysis citation keeps its flag beside an unused allowance row. |
//! | [`accepts_an_unread_test_path`] | control | The example path covers two Python files and a third exceeds its allowance. |
//! | [`a_sparse_helper_preserves_the_unread_test`] | control | A sparse checkout that omits a Python helper still reports an unread Python test and keeps its allowance. |
//! | [`keeps_an_unread_rust_path`] | control | A Rust test file that disappears keeps its allowance during maintenance. |
//! | [`capacity_finding_keeps_neighbor_tolerance_aligned`] | control | A repaired typed row produces untolerated capacity while the surviving profile finding stays tolerated. |
//! | [`generated_selectors_and_audit_leave_unselected_bytes_alone`] | control | Exact selectors constrain writes, and audit reports without moving the list. |
//! | [`reach_uses_the_declaration_owner_and_unknown_producers_stay_unknown`] | control | A reach finding's subject is not its repairing owner, and a shared profile variant needs explicit producer context to become admissible. |
//! | [`a_rendered_list_loads_back_unchanged`] | control | A list the writer renders is a list the loader reads back unchanged, so a maintained declaration stays a declaration rather than becoming something only the writer can read. The rows come back in decoded byte-path order whatever order they were written in. |
//! | [`a_kept_reason_round_trips_through_a_rendered_list`] | control | A kept reason is read as the row's own text and rendered after its ceiling with TOML escaping, so a rewritten list carries the same reason back into the decoded row. |
//! | [`a_blank_kept_reason_refuses_the_snapshot`] | control | The ordinary loader refuses both empty and whitespace-only kept reasons instead of accepting a marked row whose reason says nothing. |
//! | [`a_rendered_instanced_list_keeps_its_families_apart`] | control | A rendering keeps the deployments of one program apart, because a family is part of a pair's identity rather than a note beside it. Two invented deployments of one parameterized program are written under two distinct three-component keys and read back as the two pairs they were; a writer that emitted only owner and policy would put both under one key and hand back a file the loader refuses as a duplicate table. The families are invented rather than borrowed from this repository's own declaration, because what is under test is a family the writer has never seen rather than the three this corpus happens to deploy. |
//! | [`the_lowering_writer_never_raises_a_ceiling`] | control | The lowering writer lowers a ceiling to what the census now finds and removes a row whose occurrences are gone, and it never raises one: growth passes the other door or none. |
//! | [`a_kept_row_still_ratchets_in_both_directions`] | control | Marking a row kept changes no ratchet judgment: an observation above its ceiling raises growth, and one below its ceiling raises a stale entry. |
//! | [`lowering_preserves_a_kept_reason`] | control | Lowering a kept row moves its ceiling to the census and writes its reason beside the new ceiling. |

#[path = "../../tests/support/labels.rs"]
mod labels;

use std::collections::BTreeMap;
use std::path::Path;

use tempfile::TempDir;

use crate::snapshot::{Configuration, Snapshot, configuration};
use crate::test_support::{initialise_and_track, track_all};
use crate::{
    Control, ExecutionPlan, Finding, MaintenanceMode, Pair, Rows, check, lower,
    maintain_generated_with_plan, render_lists,
};

/// The pair every fixture declares: project B's section-reference debt.
fn pair() -> Pair {
    Pair::singleton("PROJECTB", "legacy.section-references")
}

/// The canonical prefix retained while the list tables are rendered.
const LISTS_ENVELOPE: &str = "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n";

/// Write a tree carrying the given prose under project B's documentation
/// surface, beside a declaration whose one activated pair counts it.
///
/// The prose is recognizer test data rather than a reference this corpus
/// makes, which is why every burn census excludes the linter's own package:
/// a recognizer is tested against the forms it recognizes.
fn tree(prose: &str, rows: &str) -> TempDir {
    let root = TempDir::new().expect("a temporary root");

    write(root.path(), "packages/project-b/docs/note.md", prose);

    write(
        root.path(),
        ".linter/owners.toml",
        "namespace = \"org.example.linter.owners\"\n\
             version = [1, 0, 0]\n\
             \n\
             root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"PROJECTB\"]\n\
             partitions = [{ name = \"project-b-package\", owner = \"PROJECTB\", pattern = '%s\"packages/project-b\" [ \"/\" *VCHAR ]' }, \
             { name = \"declared-surface\", owner = \"PROJECTA\", pattern = '%s\".linter\" [ \"/\" *VCHAR ]' }]\n\
             may_cite = []\n",
    );
    write(
        root.path(),
        ".linter/environments.toml",
        "namespace = \"org.example.linter.environments\"\n\
             version = [1, 0, 0]\n\
             \n\
             environments = []\n",
    );
    write(
        root.path(),
        ".linter/policies.toml",
        "namespace = \"org.example.linter.policies\"\n\
             version = [1, 0, 0]\n\
             \n\
             policies = [{ owner = \"PROJECTB\", policy = \"legacy.section-references\" }, { owner = \"PROJECTB\", policy = \"labels.mints-well-formed\" }]\n",
    );
    write(
        root.path(),
        ".linter/lists.toml",
        &format!(
            "namespace = \"class.linter.lists\"\n\
                 version = [1, 0, 0]\n\
                 \n\
                 [PROJECTB.\"labels.mints-well-formed\"]\nallowances = []\n\n\
                 [PROJECTB.\"legacy.section-references\"]\npath_counts = [{rows}]\n"
        ),
    );
    write(
        root.path(),
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\n\
             version = [1, 0, 0]\n\
             \n\
             universe = \"git-tracked\"\n\
             \n\
             ignore = []\n",
    );
    // A census looks where the corpus says it does, and it says so in the
    // document of the policy that activates it, so a fixture whose ratchet is
    // about a census declares that policy's own surface.
    write(
        root.path(),
        ".linter/policy-legacy-section-references.toml",
        "namespace = \"class.linter.policy.legacy.section-references\"\n\
             version = [1, 0, 0]\n\
             \n\
             [owners.PROJECTB]\n\
             prose = '%s\"packages/project-b/docs\" [ \"/\" *VCHAR ]'\n\
             code = '%s\"packages/project-b/src\" [ \"/\" *VCHAR ]'\n",
    );

    initialise_and_track(root.path());

    root
}

/// Write one label-calculus tree carrying exactly one unpaired-backtick finding.
fn label_tree() -> TempDir {
    let root = TempDir::new().expect("a temporary root");

    write(
        root.path(),
        "note.md",
        "A paragraph carries one unpaired ` delimiter.\n",
    );
    write(
        root.path(),
        ".linter/owners.toml",
        "namespace = \"org.example.linter.owners\"\n\
             version = [1, 0, 0]\n\
             \n\
             root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\n\
             partitions = [{ name = \"everything\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\n\
             may_cite = []\n",
    );
    write(
        root.path(),
        ".linter/environments.toml",
        "namespace = \"org.example.linter.environments\"\n\
             version = [1, 0, 0]\n\
             \n\
             environments = []\n",
    );
    write(
        root.path(),
        ".linter/policies.toml",
        &format!(
            "namespace = \"org.example.linter.policies\"\nversion = [1, 0, 0]\n\n{}",
            labels::syntax_only(&["PROJECTA"], "")
        ),
    );
    write(
        root.path(),
        ".linter/lists.toml",
        "namespace = \"class.linter.lists\"\n\
             version = [1, 0, 0]\n\
             \n\
             [PROJECTA.\"labels.mints-well-formed\"]\n\
             allowances = []\n",
    );
    write(
        root.path(),
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\n\
             version = [1, 0, 0]\n\
             \n\
             universe = \"git-tracked\"\n\
             \n\
             ignore = []\n",
    );

    initialise_and_track(root.path());
    root
}

/// An empty family-keyed allowance table grants no capacity, passes check, and leaves list bytes unchanged in write maintenance.
///
///
/// ´claim:control:empty-family-allowance-checks-and-writes-unchanged´
/// ´test:crate:empty-family-allowance-checks-and-writes-unchanged´
#[test]
fn empty_family_allowance_checks_and_writes_unchanged() {
    let root = label_tree();
    write(root.path(), "note.md", "An ordinary paragraph.\n");
    write(
        root.path(),
        ".linter/policy-owner-names.toml",
        "namespace = \"class.linter.policy.owner.names\"\nversion = [1, 0, 0]\n[set.name-prefix-ignore]\nexample = \"example-\"\n",
    );
    let policies =
        std::fs::read_to_string(root.path().join(".linter/policies.toml")).expect("policies");
    write(
        root.path(),
        ".linter/policies.toml",
        &policies.replace(
            "policy = \"labels.mints-well-formed\" }",
            "policy = \"labels.mints-well-formed\" }, { owner = \"PROJECTA\", policy = \"owners.crate-names-conform\" }",
        ),
    );
    let path = root.path().join(".linter/lists.toml");
    let lists = std::fs::read_to_string(&path).expect("lists");
    write(
        root.path(),
        ".linter/lists.toml",
        &format!("{lists}\n[PROJECTA.\"policy.owner.names\".\"example\"]\nallowances = []\n"),
    );
    let before = std::fs::read(&path).expect("before");
    let report = check(root.path());
    assert_eq!(report.failures, 0, "{report:?}");
    let written = generated(root.path(), MaintenanceMode::Write);
    assert_eq!(written["failures"], 0, "{written}");
    assert_eq!(std::fs::read(&path).expect("after"), before);
}

/// A one-package test profile with one attested and one missing test label.
pub(super) fn profile_tree() -> TempDir {
    let root = TempDir::new().expect("temporary root");
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\".\"]\n\n[package]\nname = \"example-demo\"\n",
    );
    write(
        root.path(),
        "src/lib.rs",
        "/// ´test:unit:covered´\n#[test]\nfn covered() {}\n\n#[test]\nfn bare() {}\n",
    );
    crate::test_support::declare_surface(
        root.path(),
        &[crate::snapshot::OwnerRow {
            name: "root".to_owned(),
            owner: "PROJECTA".to_owned(),
            pattern: crate::declaration::AbnfPattern::parse("*VCHAR").expect("root pattern"),
        }],
        &[
            Pair::singleton("PROJECTA", "labels.mints-well-formed"),
            Pair::singleton("PROJECTA", "profile.tests-conform"),
        ],
    );
    initialise_and_track(root.path());
    root
}

/// Write a tree whose declaration deploys one parameterized program twice
/// beside a pair declared once, so a rendering of it has to hold two
/// families apart under a single policy and leave the family-less pair
/// spelled as it always was.
///
/// The tree is the ordinary fixture's, rewritten at the two declarations
/// that name pairs: everything else a load reads is what it already was.
pub(super) fn instanced_tree() -> TempDir {
    let root = tree("A note carrying no reference at all.\n", "");

    write(
        root.path(),
        ".linter/policies.toml",
        "namespace = \"org.example.linter.policies\"\n\
             version = [1, 0, 0]\n\
             \n\
             policies = [\n  \
             { owner = \"PROJECTB\", policy = \"labels.mints-well-formed\" },\n  \
             { owner = \"PROJECTB\", policy = \"legacy.section-references\" },\n  \
             { owner = \"PROJECTB\", policy = \"references.prefix-numbers-absent\" },\n\
             ]\n",
    );
    write(
        root.path(),
        ".linter/lists.toml",
        "namespace = \"class.linter.lists\"\n\
             version = [1, 0, 0]\n\
             \n\
             [PROJECTB.\"labels.mints-well-formed\"]\nallowances = []\n\n\
             [PROJECTB.\"legacy.section-references\"]\npath_counts = []\n\
             \n\
             [PROJECTB.\"policy.references.quarry-numbers\".\"invented-alpha\"]\n\
             path_counts = [{ path = \"packages/project-b/docs/note.md\", maximum = 2 }]\n\
             \n\
             [PROJECTB.\"policy.references.quarry-numbers\".\"invented-beta\"]\npath_counts = []\n",
    );
    write(
        root.path(),
        ".linter/policy-quarry-numbers.toml",
        "namespace = \"class.linter.policy.references.quarry-numbers\"\n\
             version = [1, 0, 0]\n\
             \n\
             [set.prefix-numbers]\n\
             invented-alpha = { prefix = \"QA-\", exact = [\"1\"] }\n\
             invented-beta = { prefix = \"QB-\", exact = [\"2\"] }\n",
    );

    track_all(root.path());

    root
}

/// Write one file, creating every parent directory it needs.
fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);

    std::fs::create_dir_all(path.parent().expect("a parent")).expect("a parent directory");
    std::fs::write(path, text).expect("a file");
}

/// The response object a completed run wrote, parsed.
fn completed(control: Control) -> serde_json::Value {
    let Control::Completed { bytes, .. } = control else {
        panic!("expected a completed run: {control:?}")
    };

    serde_json::from_slice(&bytes).expect("one JSON object")
}

/// The snapshot a fixture declares.
fn snapshot(root: &Path) -> Snapshot {
    let loaded = configuration(root);
    let Configuration::Present(snapshot) = loaded else {
        panic!("expected the snapshot to load, found {loaded:?}")
    };

    *snapshot
}

fn lower_at(root: &Path) -> BTreeMap<Pair, Rows> {
    let snapshot = snapshot(root);
    let plan = ExecutionPlan::compile(root, Configuration::Present(Box::new(snapshot.clone())))
        .expect("fixture configuration");

    lower(
        root,
        &snapshot,
        plan.topology().corpus(),
        plan.topology().partition(),
    )
}

fn generated(root: &Path, mode: MaintenanceMode) -> serde_json::Value {
    let plan = ExecutionPlan::compile(root, Configuration::Present(Box::new(snapshot(root))))
        .expect("fixture configuration");
    completed(maintain_generated_with_plan(
        plan.control_write(),
        mode,
        &[],
        &[],
    ))
}

/// Generated append raises path counts and write lowers them without changing an idempotent append.
///
/// ´claim:control:generated-path-count-maintenance-is-directional´
/// ´test:crate:generated-path-count-moves-in-one-direction-at-a-time´
#[test]
fn generated_path_count_moves_in_one_direction_at_a_time() {
    let root = tree("As §10.3 requires, and §6.1 too.\n", "");
    let first = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(first["failures"], 0, "append admitted observed growth");
    assert_eq!(
        first["targets"][0]["added"].as_array().map(Vec::len),
        Some(1)
    );
    let bytes = std::fs::read(root.path().join(".linter/lists.toml")).expect("list bytes");
    let second = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(second["failures"], 0, "unchanged append stays successful");
    assert_eq!(
        second["targets"][0]["added"].as_array().map(Vec::len),
        Some(0)
    );
    assert_eq!(
        std::fs::read(root.path().join(".linter/lists.toml")).expect("list bytes"),
        bytes
    );
    write(
        root.path(),
        "packages/project-b/docs/note.md",
        "As §10.3, §6.1 and §4.2 require.\n",
    );
    let remaining_growth = generated(root.path(), MaintenanceMode::Write);
    assert!(remaining_growth["failures"].as_u64().unwrap_or_default() > 0);
    assert_eq!(remaining_growth["repairs"][0]["kind"], "edit");
    assert_eq!(remaining_growth["repairs"][1]["kind"], "accept");
    write(
        root.path(),
        "packages/project-b/docs/note.md",
        "As §10.3 requires.\n",
    );
    let remaining_shrink = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(remaining_shrink["repairs"][0]["kind"], "command");
    assert_eq!(remaining_shrink["repairs"][0]["argv"][1], "burn");
    let third = generated(root.path(), MaintenanceMode::Write);
    assert_eq!(third["failures"], 0, "write fixed stale path count");
    assert!(
        third["families"]
            .as_array()
            .expect("families")
            .iter()
            .any(
                |family| family["family"] == "section-sign references" && family["registered"] == 1
            ),
        "{third}"
    );
    assert_eq!(
        third["targets"][0]["lowered"].as_array().map(Vec::len),
        Some(1)
    );
    assert_eq!(
        row_of(&snapshot(root.path()).lists().clone(), &pair()),
        Some(1)
    );
    write(
        root.path(),
        "packages/project-b/docs/note.md",
        "No reference.\n",
    );
    let fourth = generated(root.path(), MaintenanceMode::Write);
    assert_eq!(fourth["failures"], 0);
    assert_eq!(
        fourth["targets"][0]["removed"].as_array().map(Vec::len),
        Some(1)
    );
    let settled = std::fs::read(root.path().join(".linter/lists.toml")).expect("list bytes");
    let fifth = generated(root.path(), MaintenanceMode::Write);
    assert_eq!(fifth["failures"], 0);
    assert_eq!(
        fifth["targets"][0]["removed"].as_array().map(Vec::len),
        Some(0)
    );
    assert_eq!(
        std::fs::read(root.path().join(".linter/lists.toml")).expect("list bytes"),
        settled
    );
}

/// Unsupported reference migration observation leaves rows in place and explains its incomplete coverage.
///
/// A reference migration without a generated observer retains its declared rows.
///
/// ´claim:control:unsupported-observer-keeps-rows-with-explanation´
/// ´test:crate:unsupported-observer-keeps-rows-with-explanation´
#[test]
fn unsupported_observer_keeps_rows_with_explanation() {
    let root = instanced_tree();
    let lists = root.path().join(".linter/lists.toml");
    let before = std::fs::read(&lists).expect("lists before");
    let result = generated(root.path(), MaintenanceMode::Write);
    assert_eq!(result["failures"], 0, "{result}");
    let targets = result["targets"].as_array().expect("targets");
    assert!(
        targets
            .iter()
            .any(|target| target["coverage"] == "unavailable"
                && target["reasons"]
                    .as_array()
                    .is_some_and(|reasons| reasons.iter().any(|reason| reason
                        .as_str()
                        .is_some_and(|text| text.contains("no supported observer"))))),
        "{result}"
    );
    assert_eq!(std::fs::read(&lists).expect("lists after"), before);
}

/// An unsupported typed row stays in place with a manual-removal direction and no failure.
/// ´test:crate:unsupported-allowance-row-explains-manual-removal´
#[test]
fn unsupported_allowance_row_explains_manual_removal() {
    let root = profile_tree();
    let policies =
        std::fs::read_to_string(root.path().join(".linter/policies.toml")).expect("policies");
    write(
        root.path(),
        ".linter/policies.toml",
        &policies.replacen(
            "\npolicies = [",
            "\npolicies = [{ owner = \"PROJECTA\", policy = \"assembly.publications-current\" }, ",
            1,
        ),
    );
    let path = root.path().join(".linter/lists.toml");
    let lists = std::fs::read_to_string(&path).expect("lists");
    write(
        root.path(),
        ".linter/lists.toml",
        &format!(
            "{lists}\n[PROJECTA.\"assembly.publications-current\"]\nallowances = [{{ finding = \"duplicate_mint\", label = \"rule:fixture:one\", maximum = 1 }}]\n"
        ),
    );
    let before = std::fs::read(&path).expect("before");
    let plan = ExecutionPlan::compile(root.path(), configuration(root.path())).expect("plan");
    let response = completed(maintain_generated_with_plan(
        plan.control_write(),
        MaintenanceMode::Write,
        &["PROJECTA".into()],
        &["assembly.publications-current".into()],
    ));
    assert_eq!(response["failures"], 0, "{response}");
    assert_eq!(response["targets"][0]["coverage"], "unavailable");
    assert!(
        response["targets"][0]["reasons"]
            .as_array()
            .expect("reasons")
            .iter()
            .any(|reason| reason.as_str().is_some_and(|text| text.contains("remov"))),
        "{response}"
    );
    assert_eq!(response["repairs"][0]["kind"], "edit");
    assert_eq!(std::fs::read(path).expect("after"), before);
}

/// The generator records the parsed profile label and audit reads the resulting typed row.
///
/// ´claim:control:generated-profile-allowance-uses-the-emitted-subject´
/// ´test:crate:generated-profile-allowance-uses-the-emitted-subject´
#[test]
fn generated_profile_allowance_uses_the_emitted_subject() {
    let root = profile_tree();
    let report = check(root.path());
    let subject = report
        .findings
        .iter()
        .find_map(|reported| {
            matches!(&reported.finding, Finding::MissingInventoryLabel { .. })
                .then(|| reported.finding.allowance_subject())
                .flatten()
        })
        .expect("missing inventory subject");
    let appended = generated(root.path(), MaintenanceMode::Append);
    let targets = appended["targets"].as_array().expect("targets");
    let target = targets
        .iter()
        .find(|target| target["policy"] == "profile.tests-conform")
        .expect("test profile");
    assert!(
        target["added"]
            .as_array()
            .expect("added")
            .iter()
            .any(|change| change["identity"]["finding"] == subject.finding)
    );
    let bytes = std::fs::read(root.path().join(".linter/lists.toml")).expect("typed lists");
    let repeated = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(repeated["failures"], 0);
    assert!(
        repeated["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .all(
                |target| target["added"].as_array().expect("added").is_empty()
                    && target["raised"].as_array().expect("raised").is_empty()
            )
    );
    assert_eq!(
        std::fs::read(root.path().join(".linter/lists.toml")).expect("typed lists"),
        bytes
    );
    let audited = generated(root.path(), MaintenanceMode::Audit);
    let targets = audited["targets"].as_array().expect("targets");
    let target = targets
        .iter()
        .find(|target| target["policy"] == "profile.tests-conform")
        .expect("test profile");
    assert!(
        target["equal"]
            .as_array()
            .expect("equal")
            .iter()
            .any(|change| change["identity"]["finding"] == subject.finding)
    );
}

/// Append records a silent test under the statement key, check tolerates it but reports spare capacity, writing a sentence removes its allowance, and the retired key refuses.
/// ´test:crate:statement-allowance-round-trips-through-maintenance-and-check´
#[test]
fn statement_allowance_round_trips_through_maintenance_and_check() {
    let root = profile_tree();
    write(
        root.path(),
        "src/lib.rs",
        "/// A wet gauge fills.\n/// ´test:unit:covered´\n#[test]\nfn covered() {}\n\n/// ´test:unit:silent´\n#[test]\nfn silent() {}\n",
    );
    write(
        root.path(),
        ".linter/policies.toml",
        "namespace = \"org.example.linter.policies\"\nversion = [1, 0, 0]\npolicies = [{ owner = \"PROJECTA\", policy = \"labels.mints-well-formed\" }, { owner = \"PROJECTA\", policy = \"profile.tests-conform\" }, { owner = \"PROJECTA\", policy = \"profile.claims-conform\" }]\n",
    );
    let lists = root.path().join(".linter/lists.toml");
    let existing = std::fs::read_to_string(&lists).expect("lists");
    write(
        root.path(),
        ".linter/lists.toml",
        &format!("{existing}\n[PROJECTA.\"profile.claims-conform\"]\nallowances = []\n"),
    );
    track_all(root.path());

    let appended = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(appended["failures"], 0, "{appended}");
    let bytes = std::fs::read_to_string(&lists).expect("appended lists");
    assert!(
        bytes.contains("finding = \"missing_claim_statement\""),
        "{bytes}"
    );
    let checked = check(root.path());
    assert!(checked.findings.iter().any(|item| matches!(&item.finding,
        Finding::MissingClaimStatement { asset, .. } if asset == "silent")
        && item.tolerated));

    std::fs::write(&lists, bytes.replace("maximum = 1", "maximum = 2"))
        .expect("spare allowance capacity");
    let spare = check(root.path());
    assert!(
        spare
            .findings
            .iter()
            .any(|item| matches!(item.finding, Finding::UnusedAllowanceCapacity { .. }))
    );

    write(
        root.path(),
        "src/lib.rs",
        "/// A wet gauge fills.\n/// ´test:unit:covered´\n#[test]\nfn covered() {}\n\n/// A dry gauge stays empty.\n/// ´test:unit:silent´\n#[test]\nfn silent() {}\n",
    );
    let written = generated(root.path(), MaintenanceMode::Write);
    assert_eq!(written["failures"], 0, "{written}");
    let cleared = std::fs::read_to_string(&lists).expect("written lists");
    assert!(!cleared.contains("missing_claim_statement"), "{cleared}");

    std::fs::write(
        &lists,
        bytes.replace("missing_claim_statement", "missing_claim_label"),
    )
    .expect("retired key");
    let refused = configuration(root.path());
    assert!(
        refused
            .refusals()
            .iter()
            .any(|item| item.to_string().contains("missing_claim_label"))
    );
}

fn citation_tree() -> TempDir {
    let root = label_tree();
    write(
        root.path(),
        ".linter/policies.toml",
        "namespace = \"org.example.linter.policies\"\nversion = [1, 0, 0]\npolicies = [{ owner = \"PROJECTA\", policy = \"labels.mints-well-formed\" }, { owner = \"PROJECTA\", policy = \"labels.mints-unique\" }, { owner = \"PROJECTA\", policy = \"labels.citations-local-resolve\" }]\n",
    );
    write(
        root.path(),
        ".linter/lists.toml",
        "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n[PROJECTA.\"labels.mints-unique\"]\nallowances = []\n[PROJECTA.\"labels.citations-local-resolve\"]\nallowances = []\n",
    );
    let one = "See (`rule:transport:framing`).\n";
    write(root.path(), "note.md", one);
    root
}

/// A typed citation row rises from one occurrence to two and lowers back to one.
///
/// A typed subject is raised and lowered by its observed occurrence count.
///
/// ´claim:control:typed-subject-raises-and-partially-lowers´
/// ´test:crate:typed-subject-raises-and-partially-lowers´
#[test]
fn typed_subject_raises_and_partially_lowers() {
    let root = citation_tree();
    let one = "See (`rule:transport:framing`).\n";
    let first = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(first["failures"], 0, "{first}");
    assert!(
        std::fs::read_to_string(root.path().join(".linter/lists.toml"))
            .expect("lists")
            .contains("maximum = 1")
    );
    write(
        root.path(),
        "note.md",
        "See (`rule:transport:framing`) and (`rule:transport:framing`).\n",
    );
    let raised = generated(root.path(), MaintenanceMode::Append);
    assert!(
        raised["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .any(|target| target["raised"].as_array().is_some_and(|rows| rows
                .iter()
                .any(|row| row["previous"] == 1 && row["observed"] == 2))),
        "{raised}"
    );
    write(root.path(), "note.md", one);
    let lowered = generated(root.path(), MaintenanceMode::Write);
    assert!(
        lowered["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .any(
                |target| target["lowered"].as_array().is_some_and(|rows| rows
                    .iter()
                    .any(|row| row["previous"] == 2 && row["observed"] == 1))
            ),
        "{lowered}"
    );
    assert_eq!(lowered["failures"], 0, "{lowered}");
}

/// A tolerated analysis citation keeps its flag beside an unused allowance row.
///
///
/// ´claim:control:analysis-tolerance-stays-aligned-beside-unused-capacity´
/// ´test:crate:analysis-tolerance-stays-aligned-beside-unused-capacity´
#[test]
fn analysis_tolerance_stays_aligned_beside_unused_capacity() {
    let root = citation_tree();
    let before = check(root.path());
    let notice = before
        .findings
        .iter()
        .find(|row| row.finding.code() == "omitted_label_checks")
        .expect("partial activation");
    let edit = notice
        .message
        .lines()
        .skip_while(|line| !line.starts_with("omitted_label_checks ="))
        .take_while(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(edit.ends_with(']'));
    let path = root.path().join(".linter/policies.toml");
    let original = std::fs::read_to_string(&path).expect("policies");
    std::fs::write(&path, format!("{original}\n{edit}\n")).expect("declare omissions");
    let confirmed = check(root.path());
    assert_eq!(confirmed.failures + 1, before.failures);
    assert!(
        confirmed
            .findings
            .iter()
            .all(|row| row.finding.code() != "omitted_label_checks")
    );
    std::fs::write(
        &path,
        format!(
            "{original}\n{}\n",
            edit.replace("labels.citations-import-form", "labels.mints-unique")
        ),
    )
    .expect("stale omissions");
    let stale = check(root.path());
    assert_eq!(stale.failures, before.failures);
    for invalid in [
        edit.replace("PROJECTA", "UNKNOWN"),
        edit.replace("PROJECTA", "PROJECTA\", \"PROJECTA"),
        edit.replace("labels.citations-import-form", "unknown"),
        edit.replace(
            "labels.citations-import-form",
            "labels.citations-imported-resolve",
        ),
    ] {
        std::fs::write(&path, format!("{original}\n{invalid}\n")).expect("invalid omissions");
        assert!(
            !matches!(configuration(root.path()), Configuration::Present(_)),
            "{invalid}"
        );
    }
    std::fs::write(&path, original).expect("restore policies");
    let advice = before
        .findings
        .iter()
        .find(|row| matches!(row.finding, Finding::UnresolvedCitation { .. }))
        .expect("untolerated citation");
    assert!(!advice.message.contains("--append"));
    assert!(matches!(advice.repair, crate::Repair::Edit { .. }));
    let audit = generated(root.path(), MaintenanceMode::Audit);
    assert_eq!(audit["repairs"][0]["kind"], "edit");
    assert_eq!(audit["repairs"][1]["kind"], "accept");
    assert!(
        audit["repairs"][0]["text"]
            .as_str()
            .expect("edit")
            .contains("check")
    );
    let appended = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(appended["failures"], 0, "{appended}");
    let path = root.path().join(".linter/lists.toml");
    let lists = std::fs::read_to_string(&path).expect("lists");
    let replaced = lists.replace("[PROJECTA.\"labels.mints-unique\"]\nallowances = []", "[PROJECTA.\"labels.mints-unique\"]\nallowances = [{ finding = \"duplicate_mint\", label = \"rule:transport:other\", maximum = 1 }]");
    assert_ne!(replaced, lists);
    write(root.path(), ".linter/lists.toml", &replaced);
    let report = check(root.path());
    let citation = report
        .findings
        .iter()
        .find(|row| matches!(row.finding, Finding::UnresolvedCitation { .. }))
        .expect("analysis citation");
    let capacity = report
        .findings
        .iter()
        .find(|row| matches!(row.finding, Finding::UnusedAllowanceCapacity { .. }))
        .expect("unused row");
    assert_eq!(citation.repair, crate::Repair::None);
    assert!(citation.tolerated, "{:?}", report.findings);
    assert!(!capacity.tolerated, "{:?}", report.findings);
    assert!(
        capacity
            .message
            .contains(&format!("--root '{}'", root.path().display()))
    );
}

/// The example path covers two Python files and a third exceeds its allowance.
///
/// ´claim:control:accepts-an-unread-test-path´
/// ´test:crate:accepts-an-unread-test-path´
#[test]
fn accepts_an_unread_test_path() {
    let root = profile_tree();
    write(root.path(), "other/a_test.py", "");
    write(root.path(), "other/test_b.py", "");
    crate::test_support::track_all(root.path());
    let appended = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(appended["failures"], 0, "{appended}");
    let lists = root.path().join(".linter/lists.toml");
    let accepted = std::fs::read_to_string(&lists).expect("accepted paths");
    assert!(accepted.contains("a_test.py\", maximum = 2"), "{accepted}");
    write(root.path(), "other/test_c.py", "");
    crate::test_support::track_all(root.path());
    assert!(
        check(root.path())
            .findings
            .iter()
            .any(|row| row.finding.code() == "unread_tests" && !row.tolerated)
    );
}

/// A sparse checkout that omits a Python helper still reports an unread Python test and keeps its allowance.
///
/// ´claim:control:a-sparse-helper-preserves-the-unread-test´
/// ´test:crate:a-sparse-helper-preserves-the-unread-test´
#[test]
fn a_sparse_helper_preserves_the_unread_test() {
    let root = profile_tree();
    let path = root.path();
    write(path, "tools/test_x.py", "");
    write(path, "gen/make.py", "");
    crate::test_support::track_all(path);
    assert!(
        std::process::Command::new("git")
            .current_dir(path)
            .args(["update-index", "--skip-worktree", "gen/make.py"])
            .status()
            .expect("sparse helper")
            .success()
    );
    std::fs::remove_file(path.join("gen/make.py")).expect("omit helper");
    assert!(
        check(path)
            .findings
            .iter()
            .any(|row| row.finding.code() == "unread_tests" && !row.tolerated)
    );
    generated(path, MaintenanceMode::Append);
    generated(path, MaintenanceMode::Write);
    let rows = std::fs::read_to_string(path.join(".linter/lists.toml")).expect("allowances");
    assert!(rows.contains("tools/test_x.py"), "{rows}");
}

/// A Rust test file that disappears keeps its allowance during maintenance.
///
/// ´claim:control:keeps-an-unread-rust-path´
/// ´test:crate:keeps-an-unread-rust-path´
#[test]
fn keeps_an_unread_rust_path() {
    let root = profile_tree();
    let path = root.path();
    let shape = std::fs::read_to_string(path.join(".linter/shape.toml")).expect("shape");
    write(
        path,
        ".linter/shape.toml",
        &shape.replace("git-tracked", "tracked-exclusive"),
    );
    write(path, "examples/a.rs", "#[test]\nfn outside() {}\n");
    crate::test_support::track_all(path);
    let appended = generated(path, MaintenanceMode::Append);
    assert_eq!(appended["failures"], 0, "{appended}");
    let lists = path.join(".linter/lists.toml");
    let accepted = std::fs::read_to_string(&lists).expect("accepted paths");
    assert!(accepted.contains("examples/a.rs"), "{accepted}");
    std::fs::remove_file(path.join("examples/a.rs")).expect("remove example");
    assert!(
        check(path)
            .findings
            .iter()
            .all(|row| !matches!(row.finding, Finding::UnusedAllowanceCapacity { .. }))
    );
    // Tracked-exclusive refuses writes at inventory time. Exercise the reader guard too.
    write(path, ".linter/shape.toml", &shape);
    let _report = generated(path, MaintenanceMode::Write);
    assert_eq!(std::fs::read_to_string(lists).expect("lists"), accepted);
}

/// A repaired typed row produces untolerated capacity while the surviving profile finding stays tolerated.
///
///
/// ´claim:control:capacity-finding-keeps-neighbor-tolerance-aligned´
/// ´test:crate:capacity-finding-keeps-neighbor-tolerance-aligned´
#[test]
fn capacity_finding_keeps_neighbor_tolerance_aligned() {
    let root = profile_tree();
    let source = "/// ´test:unit:covered´\n#[test]\nfn covered() {}\n\n#[test]\nfn bare() {}\n\n#[test]\nfn second_bare() {}\n";
    write(root.path(), "src/lib.rs", source);
    let appended = generated(root.path(), MaintenanceMode::Append);
    assert_eq!(appended["failures"], 0, "{appended}");
    write(
        root.path(),
        "src/lib.rs",
        &source.replace("\n\n#[test]\nfn second_bare() {}", ""),
    );
    let report = check(root.path());
    let still_tolerated: Vec<_> = report
        .findings
        .iter()
        .filter(|row| matches!(row.finding, Finding::MissingInventoryLabel { .. }))
        .collect();
    let capacity: Vec<_> = report
        .findings
        .iter()
        .filter(|row| matches!(row.finding, Finding::UnusedAllowanceCapacity { .. }))
        .collect();
    assert_eq!(still_tolerated.len(), 1, "{:?}", report.findings);
    assert!(still_tolerated[0].tolerated);
    assert_eq!(capacity.len(), 1, "{:?}", report.findings);
    assert!(!capacity[0].tolerated);
}

/// Exact selectors constrain writes, and audit reports without moving the list.
///
/// ´claim:control:generated-selectors-and-audit-leave-unselected-bytes-alone´
/// ´test:crate:generated-selectors-and-audit-leave-unselected-bytes-alone´
#[test]
fn generated_selectors_and_audit_leave_unselected_bytes_alone() {
    let root = profile_tree();
    let lists = root.path().join(".linter/lists.toml");
    let before = std::fs::read(&lists).expect("list bytes");
    let plan = ExecutionPlan::compile(root.path(), configuration(root.path())).expect("plan");
    let owners = [String::from("PROJECTA")];
    let policies = [String::from("profile.tests-conform")];
    let audit = completed(maintain_generated_with_plan(
        plan.control_write(),
        MaintenanceMode::Audit,
        &owners,
        &policies,
    ));
    assert_eq!(audit["selected_pairs"].as_array().map(Vec::len), Some(1));
    assert_eq!(audit["skipped_pairs"].as_array().map(Vec::len), Some(0));
    assert_eq!(std::fs::read(&lists).expect("list bytes"), before);
    let append = completed(maintain_generated_with_plan(
        plan.control_write(),
        MaintenanceMode::Append,
        &owners,
        &policies,
    ));
    assert_eq!(append["targets"].as_array().map(Vec::len), Some(1));
    assert!(
        append["targets"][0]["added"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty())
    );
    let after = std::fs::read_to_string(&lists).expect("list text");
    assert!(after.contains("finding = \"missing_inventory_label\""));
    let unknown = [String::from("unknown.policy")];
    assert!(matches!(
        maintain_generated_with_plan(
            plan.control_write(),
            MaintenanceMode::Audit,
            &owners,
            &unknown,
        ),
        Control::Refused { .. }
    ));
}

/// A reach finding's subject is not its repairing owner, and a shared profile
/// variant needs explicit producer context to become admissible.
///
/// ´claim:control:declaration-ownership-and-profile-provenance-govern-observation´
/// ´test:crate:reach-uses-the-declaration-owner-and-unknown-producers-stay-unknown´
#[test]
fn reach_uses_the_declaration_owner_and_unknown_producers_stay_unknown() {
    let root = label_tree();
    let plan = crate::ExecutionPlan::compile(root.path(), configuration(root.path()))
        .expect("compiled plan");
    let partition = plan.topology().partition();
    let reach = Finding::ReachDeclarationDivergence {
        corpus: "OTHER".to_owned(),
        registered: vec!["OTHER".to_owned()],
        derived: vec!["PROJECTA".to_owned()],
        location: crate::finding::Location::new("note.md", "A note.\n", 0),
    };
    assert_eq!(
        crate::application::governing_owner(partition, &reach),
        Some("PROJECTA")
    );
    assert_eq!(
        crate::application::EmittingPolicy::of(&reach),
        Some("owners.reach-conform")
    );
    let unowned = Finding::ReachDeclarationOmission {
        corpus: "OTHER".to_owned(),
        location: crate::finding::Location::new("absent.md", "A note.\n", 0),
    };
    assert_eq!(
        crate::application::governing_owner(partition, &unowned),
        None
    );

    let shared = Finding::UnfixableStandardPlace {
        owner: "PROJECTA".to_owned(),
        asset: "case".to_owned(),
        reason: "a source shape".to_owned(),
        location: crate::finding::Location::new("note.md", "A note.\n", 0),
    };
    assert_eq!(
        crate::application::EmittingPolicy::of_with_producer(&shared, None),
        None
    );
    assert_eq!(
        crate::application::EmittingPolicy::of_with_producer(
            &shared,
            Some("profile.tests-conform")
        ),
        Some("profile.tests-conform")
    );
    assert_eq!(
        crate::application::EmittingPolicy::of_with_producer(
            &shared,
            Some("profile.todos-conform")
        ),
        Some("profile.todos-conform")
    );
    assert_eq!(
        crate::application::EmittingPolicy::of_with_producer(
            &shared,
            Some("profile.legacy-conform")
        ),
        Some("profile.legacy-conform")
    );
    let constant = Finding::MissingConstantWarrant {
        identity: crate::label::Label::parse("const:demo:width").expect("constant label"),
        location: crate::finding::Location::new("note.md", "A note.\n", 0),
    };
    assert_eq!(
        crate::application::EmittingPolicy::of(&constant),
        Some("profile.constants-conform")
    );
}

/// A list the writer renders is a list the loader reads back unchanged, so
/// a maintained declaration stays a declaration rather than becoming
/// something only the writer can read. The rows come back in decoded
/// byte-path order whatever order they were written in.
///
/// ´claim:control:a-rendered-list-loads-back-unchanged´
/// ´test:crate:a-rendered-list-loads-back-unchanged´
#[test]
fn a_rendered_list_loads_back_unchanged() {
    let root = tree(
        "As §10.3 requires.\n",
        "{ path = \"packages/project-b/docs/note.md\", maximum = 1 }",
    );

    let path = root.path().join(".linter/lists.toml");
    let loaded = snapshot(root.path());

    // What the writer writes is what it renders under what it held: the
    // ratchet maintains the row array and stays out of the envelope, which is
    // why the file it produces is still a file the loader will read.
    let rendered = format!(
        "{}{}",
        LISTS_ENVELOPE,
        render_lists(&loaded.list_keys(), loaded.lists())
    );

    assert_eq!(
        rendered,
        "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n\
             [PROJECTB.\"legacy.section-references\"]\npath_counts = [\n  \
             { path = \"packages/project-b/docs/note.md\", maximum = 1 },\n]\n\n\
             [PROJECTB.\"labels.mints-well-formed\"]\nallowances = []\n"
    );

    std::fs::write(&path, &rendered).expect("the rendered list");

    assert_eq!(snapshot(root.path()).lists(), loaded.lists());
}

/// A kept reason is read as the row's own text and rendered after its ceiling
/// with TOML escaping, so a rewritten list carries the same reason back into
/// the decoded row.
///
/// # Panics
///
/// Panics only if the temporary fixture cannot be read, written, or parsed.
///
/// ´claim:control:a-kept-reason-round-trips-through-a-rendered-list´
/// ´test:crate:a-kept-reason-round-trips-through-a-rendered-list´
#[test]
fn a_kept_reason_round_trips_through_a_rendered_list() {
    let row = r#"{ path = "packages/project-b/docs/note.md", maximum = 1, kept = "machine reads \"word\"" }"#;
    let root = tree("As §10.3 requires.\n", row);
    let loaded = snapshot(root.path());
    let Rows::PathCounts(rows) = &loaded.lists()[&pair()] else {
        panic!("the fixture declares a path-count row")
    };
    assert_eq!(rows[0].kept.as_deref(), Some("machine reads \"word\""));

    let rendered = format!(
        "{}{}",
        LISTS_ENVELOPE,
        render_lists(&loaded.list_keys(), loaded.lists())
    );
    assert!(
        rendered.contains(row),
        "the reason is escaped in the row: {rendered}"
    );
    std::fs::write(root.path().join(".linter/lists.toml"), &rendered).expect("the rendered list");
    assert_eq!(snapshot(root.path()).lists(), loaded.lists());
}

/// The ordinary loader refuses both empty and whitespace-only kept reasons
/// instead of accepting a marked row whose reason says nothing.
///
/// ´claim:control:a-blank-kept-reason-refuses-the-snapshot´
/// ´test:crate:a-blank-kept-reason-refuses-the-snapshot´
#[test]
fn a_blank_kept_reason_refuses_the_snapshot() {
    for reason in ["", "   "] {
        let root = tree(
            "As §10.3 requires.\n",
            &format!(
                "{{ path = \"packages/project-b/docs/note.md\", maximum = 1, kept = \"{reason}\" }}"
            ),
        );
        let refused = configuration(root.path());
        assert_eq!(refused.refusals().len(), 1);
        assert!(
            refused.refusals()[0]
                .to_string()
                .contains("a kept reason is non-empty")
        );
        assert!(
            refused.refusals()[0]
                .to_string()
                .contains("packages/project-b/docs/note.md")
        );
    }
}

/// A rendering keeps the deployments of one program apart, because a family
/// is part of a pair's identity rather than a note beside it. Two invented
/// deployments of one parameterized program are written under two distinct
/// three-component keys and read back as the two pairs they were; a writer
/// that emitted only owner and policy would put both under one key and hand
/// back a file the loader refuses as a duplicate table.
///
/// The families are invented rather than borrowed from this repository's own
/// declaration, because what is under test is a family the writer has never
/// seen rather than the three this corpus happens to deploy.
///
/// ´claim:control:a-rendered-instanced-list-keeps-its-families-apart´
/// ´test:crate:a-rendered-instanced-list-keeps-its-families-apart´
#[test]
fn a_rendered_instanced_list_keeps_its_families_apart() {
    let root = instanced_tree();

    let path = root.path().join(".linter/lists.toml");
    let loaded = snapshot(root.path());

    assert_eq!(loaded.lists().len(), 4, "the fixture declares four pairs");

    let rendered = format!(
        "{}{}",
        LISTS_ENVELOPE,
        render_lists(&loaded.list_keys(), loaded.lists())
    );

    assert_eq!(
        rendered,
        "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n\
             [PROJECTB.\"labels.mints-well-formed\"]\nallowances = []\n\n\
             [PROJECTB.\"legacy.section-references\"]\npath_counts = []\n\n\
             [PROJECTB.\"policy.references.quarry-numbers\".\"invented-alpha\"]\npath_counts = [\n  \
             { path = \"packages/project-b/docs/note.md\", maximum = 2 },\n]\n\n\
             [PROJECTB.\"policy.references.quarry-numbers\".\"invented-beta\"]\npath_counts = []\n"
    );

    std::fs::write(&path, &rendered).expect("the rendered list");

    assert_eq!(snapshot(root.path()).lists(), loaded.lists());
}

/// The lowering writer lowers a ceiling to what the census now finds and
/// removes a row whose occurrences are gone, and it never raises one:
/// growth passes the other door or none.
///
/// ´claim:control:the-lowering-writer-never-raises-a-ceiling´
/// ´test:crate:the-lowering-writer-never-raises-a-ceiling´
#[test]
fn the_lowering_writer_never_raises_a_ceiling() {
    let held = "packages/project-b/docs/note.md";

    let root = tree(
        "As §10.3 requires.\n",
        &format!("{{ path = \"{held}\", maximum = 3 }}"),
    );
    let lowered = lower_at(root.path());

    assert_eq!(row_of(&lowered, &pair()), Some(1));

    let root = tree(
        "As §10.3 requires, and §6.1 too.\n",
        &format!("{{ path = \"{held}\", maximum = 1 }}"),
    );
    let lowered = lower_at(root.path());

    assert_eq!(
        row_of(&lowered, &pair()),
        Some(1),
        "growth is left where it stands"
    );

    let root = tree(
        "No reference at all.\n",
        &format!("{{ path = \"{held}\", maximum = 3 }}"),
    );
    let lowered = lower_at(root.path());

    assert_eq!(
        row_of(&lowered, &pair()),
        None,
        "a row whose occurrences are gone leaves"
    );
    assert!(
        lowered[&pair()].is_empty(),
        "and the list is retained and empty"
    );
}

/// Marking a row kept changes no ratchet judgment: an observation above its
/// ceiling raises growth, and one below its ceiling raises a stale entry.
///
/// ´claim:control:a-kept-row-still-ratchets-in-both-directions´
/// ´test:crate:a-kept-row-still-ratchets-in-both-directions´
#[test]
fn a_kept_row_still_ratchets_in_both_directions() {
    let held = "packages/project-b/docs/note.md";
    let growth = tree(
        "As §10.3 requires, and §6.1 too.\n",
        &format!("{{ path = \"{held}\", maximum = 1, kept = \"quotation\" }}"),
    );
    assert!(
        check(growth.path())
            .findings
            .iter()
            .any(|reported| matches!(
                &reported.finding,
                Finding::BurnListGrowth {
                    registered: 1,
                    found: 2,
                    ..
                }
            ))
    );

    let stale = tree(
        "As §10.3 requires.\n",
        &format!("{{ path = \"{held}\", maximum = 2, kept = \"quotation\" }}"),
    );
    assert!(check(stale.path()).findings.iter().any(|reported| matches!(
        &reported.finding,
        Finding::StaleBurnEntry {
            registered: 2,
            found: Some(1),
            ..
        }
    )));
}

/// Lowering a kept row moves its ceiling to the census and writes its reason
/// beside the new ceiling.
///
/// # Panics
///
/// Panics only if the temporary fixture cannot be compiled, written, or parsed.
///
/// ´claim:control:lowering-preserves-a-kept-reason´
/// ´test:crate:lowering-preserves-a-kept-reason´
#[test]
fn lowering_preserves_a_kept_reason() {
    let held = "packages/project-b/docs/note.md";
    let root = tree(
        "As §10.3 requires.\n",
        &format!("{{ path = \"{held}\", maximum = 3, kept = \"quotation\" }}"),
    );
    let list = root.path().join(".linter/lists.toml");
    let original = std::fs::read_to_string(&list).expect("lists");
    std::fs::write(&list, original.replace('\n', "\r\n")).expect("CRLF lists");
    let loaded = snapshot(root.path());
    let plan = ExecutionPlan::compile(root.path(), Configuration::Present(Box::new(loaded)))
        .expect("fixture configuration");
    let result = crate::control::maintain_generated_with_plan(
        plan.control_write(),
        crate::control::MaintenanceMode::Write,
        &[],
        &[],
    );
    assert!(matches!(result, crate::control::Control::Completed { .. }));

    let bytes = std::fs::read_to_string(&list).expect("list after maintenance");
    assert!(!bytes.replace("\r\n", "").contains('\n'));
    let lowered = snapshot(root.path());
    let Rows::PathCounts(rows) = &lowered.lists()[&pair()] else {
        panic!("the fixture declares a path-count row")
    };
    assert_eq!(rows[0].maximum, 1);
    assert_eq!(rows[0].kept.as_deref(), Some("quotation"));
    assert!(
        std::fs::read_to_string(root.path().join(".linter/lists.toml"))
            .expect("the lowered list")
            .contains(&format!(
                "{{ path = \"{held}\", maximum = 1, kept = \"quotation\" }}"
            ))
    );
}

/// The one ceiling a pair's list declares, when it declares one.
fn row_of(lists: &BTreeMap<Pair, Rows>, pair: &Pair) -> Option<u64> {
    let Some(Rows::PathCounts(rows)) = lists.get(pair) else {
        return None;
    };

    rows.first().map(|row| row.maximum)
}
