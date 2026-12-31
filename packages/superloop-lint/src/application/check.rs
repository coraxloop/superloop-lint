// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    Attribution, CheckReport, Configuration, DEFAULT_UNCITED, ExecutionPlan, Passes, Path,
    Verdicts, analyze_claims, analyze_constants, analyze_legacy, analyze_profile, analyze_todos,
    attribute_findings, attribute_profile_owners, burn_counts, cited_edges, configuration,
    cover_legacy, execution_plan, extend_findings, label_code_surface_prepared, planned_folders,
    policy_attribution, selected_claim_assets, summarise_coverage, take_planned_legacy_census,
    take_planned_todo_census, ungoverned_findings, verify_assemblies, verify_indexes,
    verify_layers, verify_migrations, verify_planned_matrices,
};
use crate::observation::{StageDescriptor as Stage, StageMode as Mode, WorkCounter as Counter};

pub const OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "check",
    stages: &[
        Stage::new("reader.rust.batch", Mode::Read).with_counters(&[
            Counter::ParseAttempts,
            Counter::ParseFailures,
            Counter::ParseRustAttempts,
            Counter::ParseRustFailures,
        ]),
        Stage::new("check.evaluate", Mode::Evaluate),
        Stage::new("check.inventory.select", Mode::Evaluate),
        Stage::new("check.inventory.tests", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.inventory.todos", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.inventory.legacy", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.inventory.claims", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.inventory.constants", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.code.harvest", Mode::Read),
        Stage::new("check.coverage.evaluate", Mode::Evaluate),
        Stage::new("check.indexes.check", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.matrices.plan", Mode::Evaluate),
        Stage::new("check.matrices.check", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.assemblies.check", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.migrations.check", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.layers.check", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.findings.collect", Mode::Evaluate),
        Stage::new("check.public-set.check", Mode::Verify).with_counters(&[Counter::ChecksRun]),
        Stage::new("check.findings.attribute", Mode::Evaluate),
        Stage::new("check.result.construct", Mode::Evaluate),
    ],
};

pub fn check(root: &Path) -> CheckReport {
    let plan = execution_plan(root, configuration(root));
    check_with_plan(&plan)
}

pub fn check_with(root: &Path, declared: &Configuration) -> CheckReport {
    let plan = execution_plan(root, declared.clone());
    check_with_plan(&plan)
}

pub fn check_with_plan(plan: &ExecutionPlan) -> CheckReport {
    let workers = std::thread::available_parallelism().map_or(1, |count| count.get().min(4));
    evaluate(plan, workers)
}

pub fn evaluate(plan: &ExecutionPlan, workers: usize) -> CheckReport {
    {
        let observation_span = crate::observation_span!("check.evaluate");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        check_with_plan_unobserved(plan, workers)
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "the report assembles all passes in finding order"
)]
pub(super) fn check_with_plan_unobserved(plan: &ExecutionPlan, workers: usize) -> CheckReport {
    let root = plan.root();
    let declared = plan.snapshot();
    let packages = plan.workspace().packages().to_vec();
    let mut workspace_findings = plan.workspace().findings().to_vec();
    workspace_findings.extend_from_slice(&plan.profiles().failures);
    let names = declared.declared_owner_names();
    let adoption = plan.labels().adoption();
    let (test_sources, todo_sources) = {
        let observation_span = crate::observation_span!("check.inventory.select");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            let test_sources =
                plan.profiles()
                    .sources_for("profile.tests-conform", plan.activations(), adoption);
            let todo_sources =
                plan.profiles()
                    .sources_for("profile.todos-conform", plan.activations(), adoption);
            (test_sources, todo_sources)
        }
    };
    let mut test_demand = plan.profiles().sources().to_vec();
    test_demand.extend(test_sources.iter().cloned());
    let mut facts =
        crate::source_facts::SourceFacts::new(&test_demand, plan.profiles().constant_sources());
    facts.workers = workers;
    let (profile, assets, profile_findings, test_reads) = {
        let observation_span = crate::observation_span!("check.inventory.tests");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution("profile.tests-conform"),
        );
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            let (test_census, test_reads) =
                crate::census::take_planned_census_prepared(root, &test_sources, &mut facts);
            let (profile, assets, findings) = analyze_profile(&packages, &test_census);
            (profile, assets, findings, test_reads)
        }
    };

    let (todo, todo_census_findings, todo_findings) = {
        let observation_span = crate::observation_span!("check.inventory.todos");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution("profile.todos-conform"),
        );
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            let (todo_census, todo_census_findings) = take_planned_todo_census(root, &todo_sources);
            let (todo, todo_findings) = analyze_todos(&packages, &todo_census);
            (todo, todo_census_findings, todo_findings)
        }
    };
    let (legacy, legacy_sites, legacy_census_findings, legacy_findings) = {
        let observation_span = crate::observation_span!("check.inventory.legacy");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution("profile.legacy-conform"),
        );
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            let (legacy_census, legacy_census_findings) =
                take_planned_legacy_census(root, plan.profiles().sources());
            let (legacy, legacy_findings) = analyze_legacy(&legacy_census);
            let (legacy_sites, _legacy_cover_findings) = cover_legacy(&legacy_census);
            (
                legacy,
                legacy_sites,
                legacy_census_findings,
                legacy_findings,
            )
        }
    };
    let (claim, claims, claim_findings) = {
        let observation_span = crate::observation_span!("check.inventory.claims");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution("profile.claims-conform"),
        );
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            let claim_assets = selected_claim_assets(plan, &assets);
            let closed: Vec<_> = claim_assets
                .iter()
                .map(|asset| asset.test().package().to_owned())
                .collect();
            analyze_claims(&claim_assets, &closed)
        }
    };
    let pins = plan
        .activations()
        .subscription(crate::subscribe::CONSTANT_PINS_POLICY);
    let (constant, constants, constant_census_findings, constant_findings) = {
        let observation_span = crate::observation_span!("check.inventory.constants");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution(crate::subscribe::CONSTANT_PINS_POLICY),
        );
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            let (constant_census, constant_census_findings) =
                crate::constant::take_planned_constant_census_prepared(
                    root,
                    plan.profiles().constant_sources(),
                    &mut facts,
                );
            let (constant, constants, constant_findings) =
                analyze_constants(&constant_census, &pins);
            (
                constant,
                constants,
                constant_census_findings,
                constant_findings,
            )
        }
    };
    let (code, code_findings) = label_code_surface_prepared(plan, &mut facts);
    drop(facts);
    let mut code = code.with_legacy(&legacy_sites).with_constants(&constants);

    let (sources, carrier_findings) = plan.labels().read(root);

    let refused_findings =
        crate::refused::analyze(&sources, plan.topology().partition(), declared.refused());
    let (data, data_findings) = crate::data_citation::collect(plan);
    let primary_failure = plan
        .workspace()
        .graph_failures()
        .iter()
        .chain(&plan.profiles().failures)
        .chain(&carrier_findings)
        .chain(&code_findings)
        .chain(&data_findings)
        .find_map(super::failed_graph_input);
    if primary_failure.is_some() {
        code.tests.clear();
    }
    let analysis = super::analyze_for_plan_data(plan, &sources, &code, &data);

    let graph_failure = primary_failure.or_else(|| {
        analysis
            .findings()
            .iter()
            .find_map(super::failed_graph_input)
    });
    let coverage = {
        let observation_span = crate::observation_span!("check.coverage.evaluate");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            summarise_coverage(&analysis, adoption, &claims, claim.covered, DEFAULT_UNCITED)
                .counts()
        }
    };
    let indexes = plan
        .activations()
        .subscription(crate::subscribe::TEST_INDEXES_POLICY);
    let matrices = plan
        .activations()
        .subscription(crate::subscribe::TEST_MATRICES_POLICY);
    let (index, index_findings) = {
        let observation_span = crate::observation_span!("check.indexes.check");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution(crate::subscribe::TEST_INDEXES_POLICY),
        );
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            verify_indexes(root, &assets, &indexes)
        }
    };
    let mut incomplete = super::incomplete_folders(&test_reads);
    incomplete.extend(super::incomplete_folders(&code_findings));
    incomplete.extend(super::incomplete_folders(&plan.profiles().failures));
    let (mut matrix_folders, matrix_walk_findings) = {
        let observation_span = crate::observation_span!("check.matrices.plan");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        planned_folders(plan.profiles().sources(), names.as_ref(), &matrices)
    };
    matrix_folders.retain(|folder| !incomplete.contains(folder.directory()));
    let (matrix, matrix_findings) = {
        let observation_span = crate::observation_span!("check.matrices.check");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution(crate::subscribe::TEST_MATRICES_POLICY),
        );
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            verify_planned_matrices(root, &matrix_folders, &assets)
        }
    };
    let (assembly, assembly_findings) = {
        let observation_span = crate::observation_span!("check.assemblies.check");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            verify_assemblies(
                root,
                plan.publications(),
                plan.topology().corpus(),
                &analysis,
            )
        }
    };
    let mut path_reads = Vec::new();
    let (censused, burn_findings) = {
        let observation_span = crate::observation_span!("check.migrations.check");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            verify_migrations(root, plan, &mut path_reads)
        }
    };
    let (layers, layer_findings) = {
        let observation_span = crate::observation_span!("check.layers.check");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            verify_layers(plan.workspace(), adoption, &analysis, declared.may_cite())
        }
    };
    let (mut configuration, configuration_findings) = {
        let observation_span = crate::observation_span!("guard.configuration");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        super::verify_with_reads(
            plan.write_guard(),
            &cited_edges(adoption, &analysis),
            &mut path_reads,
        )
    };

    let blocked_tests =
        super::fix::blocked_python_tests(&test_sources, &workspace_findings, &test_reads);
    // The writer also checks citation reads when a policy depends on them.
    let guard = plan.write_guard();
    let configuration_blocked = if guard.dependencies().needs_citations(None) {
        !super::verify_write_guard(guard).1.is_empty()
    } else {
        !configuration_findings.is_empty()
    };
    let edited_target = super::assemble::existing_target(&assembly_findings).map(str::to_owned);
    let (mut before, mut producers) = {
        let observation_span = crate::observation_span!("check.findings.collect");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            let mut before = Vec::new();
            let mut producers = Vec::new();
            extend_findings(&mut before, &mut producers, workspace_findings, None);
            extend_findings(&mut before, &mut producers, carrier_findings, None);
            extend_findings(
                &mut before,
                &mut producers,
                refused_findings,
                Some("labels.refused-patterns"),
            );
            extend_findings(
                &mut before,
                &mut producers,
                data_findings,
                Some(crate::subscribe::DATA_CITATIONS_POLICY),
            );
            extend_findings(
                &mut before,
                &mut producers,
                profile_findings,
                Some("profile.tests-conform"),
            );
            extend_findings(&mut before, &mut producers, test_reads, None);
            extend_findings(&mut before, &mut producers, todo_census_findings, None);
            extend_findings(
                &mut before,
                &mut producers,
                todo_findings,
                Some("profile.todos-conform"),
            );
            extend_findings(&mut before, &mut producers, legacy_census_findings, None);
            extend_findings(
                &mut before,
                &mut producers,
                legacy_findings,
                Some("profile.legacy-conform"),
            );
            extend_findings(&mut before, &mut producers, code_findings, None);
            extend_findings(&mut before, &mut producers, claim_findings, None);
            extend_findings(&mut before, &mut producers, constant_census_findings, None);
            extend_findings(&mut before, &mut producers, constant_findings, None);
            extend_findings(&mut before, &mut producers, index_findings, None);
            extend_findings(&mut before, &mut producers, matrix_walk_findings, None);
            extend_findings(&mut before, &mut producers, matrix_findings, None);
            extend_findings(&mut before, &mut producers, assembly_findings, None);
            extend_findings(&mut before, &mut producers, burn_findings, None);
            extend_findings(&mut before, &mut producers, layer_findings, None);
            extend_findings(&mut before, &mut producers, configuration_findings, None);
            // The vacuity reports are raised here rather than where the configuration
            // is verified, because a writing mode's guard refuses on any finding.
            extend_findings(
                &mut before,
                &mut producers,
                ungoverned_findings(configuration.as_ref()),
                None,
            );
            extend_findings(
                &mut before,
                &mut producers,
                unread_tests(plan, &test_sources),
                Some("profile.tests-conform"),
            );
            (before, producers)
        }
    };

    let (public_set, public_set_findings) = {
        let observation_span = crate::observation_span!("check.public-set.check");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            crate::public_set::check(root, plan.topology().corpus())
        }
    };
    // A policy-only failure must not mask evidence from a shared reader.
    let shared: std::collections::BTreeSet<_> = before
        .iter()
        .chain(analysis.findings())
        .filter(|finding| crate::control::evaluation_failure(finding))
        .map(ToString::to_string)
        .collect();
    let mut seen_reads = std::collections::BTreeMap::new();
    for &(policy, ref failure) in &path_reads {
        let detail = failure.to_string();
        if !shared.contains(&detail) && seen_reads.insert(detail, policy).is_none() {
            before.push(failure.clone());
            producers.push(Some(policy));
        }
    }
    let tolerated = {
        let observation_span = crate::observation_span!("check.findings.attribute");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            extend_findings(&mut before, &mut producers, public_set_findings, None);
            deduplicate_reads(&mut before, &mut producers);
            attribute_profile_owners(&mut before, &packages, adoption);

            // The pairs are counted here rather than where the configuration is
            // verified, because the verification runs before the passes it shares a
            // report with: what a pair produced is only known once every finding is in.
            debug_assert_eq!(before.len(), producers.len());
            attribute_findings(
                plan,
                &analysis,
                &mut before,
                &mut producers,
                &seen_reads,
                configuration.as_mut(),
            )
        }
    };

    {
        let observation_span = crate::observation_span!("check.result.construct");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            let passes = Passes {
                profile,
                todo,
                legacy,
                claim,
                constant,
                coverage,
                index,
                matrix,
            };

            let verdicts = Verdicts {
                public_pack: declared.public_pack(),
                assembly,
                burn: burn_counts(plan, &censused),
                layers,
                configuration,
            };

            let fingerprints = before
                .iter()
                .chain(analysis.findings())
                .filter(|row| {
                    crate::control::evaluation_failure(row)
                        && !seen_reads.contains_key(&row.to_string())
                })
                .cloned()
                .collect::<Vec<_>>();
            let review_projection = before
                .iter()
                .chain(analysis.findings())
                .any(super::project::needs_review);
            let corpus = plan.topology().corpus();
            let listing_failed = !corpus.listing_failures().is_empty();
            let findings = before
                .into_iter()
                .chain(analysis.findings().iter().cloned())
                .enumerate()
                .filter(|(_, finding)| display_verdict(listing_failed, finding))
                .map(|(index, finding)| {
                    let producer = producers.get(index).copied().flatten();
                    let read_policy = seen_reads.get(&finding.to_string()).copied();
                    let context = crate::repair::Context {
                        invocation: Some(crate::repair::Invocation {
                            root,
                            snapshot: declared,
                        }),
                        producer,
                        adoption: Some(adoption),
                        graph_failure: graph_failure.as_deref(),
                        test_hint: analysis.test_hint(&finding),
                        empty: plan.topology().corpus().participating().is_empty(),
                        configuration_blocked,
                        edited_target: edited_target.as_deref(),
                        projection: crate::repair::Projection::admission(review_projection),
                        writable: match &finding {
                            crate::Finding::MissingInventoryLabel { location, .. }
                            | crate::Finding::WrongInventoryLabel { location, .. } => {
                                match producer {
                                    Some("profile.tests-conform") => {
                                        !blocked_tests.contains(location.path())
                                    }
                                    Some("profile.todos-conform") => true,
                                    _ => false,
                                }
                            }
                            _ => super::project::projection_writable(
                                &finding,
                                root,
                                &indexes,
                                &matrices,
                                &pins,
                                &incomplete,
                            ),
                        },
                        pair: crate::control::lowering_pair(
                            plan.control_write(),
                            &finding,
                            &path_reads,
                            &fingerprints,
                        ),
                    };
                    let mut reported = crate::report::ReportedFinding::new(
                        finding,
                        tolerated.contains(&index),
                        &context,
                    );
                    reported.read_policy = read_policy;
                    reported
                })
                .collect();
            let mut report =
                CheckReport::from_reported(root, &analysis, passes, verdicts, findings);
            report.public_set = public_set;
            report.with_deferred(declared.deferred_policies())
        }
    }
}

fn rust_tests(
    plan: &ExecutionPlan,
    owner: &str,
    source: Result<&Path, &crate::Finding>,
) -> Result<bool, String> {
    let path = match source {
        Ok(path) => path,
        Err(error)
            if plan.topology().corpus().findings().contains(error)
                || plan.profiles().failures.contains(error) =>
        {
            return Ok(false);
        }
        Err(error) => return Err(error.to_string()),
    };
    match crate::observation::destination::read_text(plan.root(), &plan.root().join(path)) {
        Ok(text) => {
            Ok(crate::census::scan_source(owner, path, &text).is_ok_and(|tests| !tests.is_empty()))
        }
        Err(error) if error.kind() == std::io::ErrorKind::InvalidData => Ok(false),
        Err(error) => Err(error.to_string()),
    }
}

// Probe only the complement of the plan. These tests supply no labels or assets.
fn unread_tests(
    plan: &ExecutionPlan,
    selected: &[crate::plan::ProfileSource],
) -> Vec<crate::Finding> {
    use crate::Finding;
    use std::collections::{BTreeMap, BTreeSet};

    let Some(owners) = plan.activations().owners("profile.tests-conform") else {
        return Vec::new();
    };
    let corpus = plan.topology().corpus();
    if !plan.workspace().findings().is_empty()
        || (corpus.universe() == crate::universe::UniverseKind::AsWritten
            && !corpus.findings().is_empty())
    {
        return Vec::new();
    }
    let mut seen = BTreeSet::new();
    let mut planned = BTreeSet::new();
    for source in selected {
        planned.insert(source.path());
        seen.insert((source.owner(), crate::python::is_python(source.path())));
    }
    let packages = test_packages(plan);
    let mut groups = BTreeMap::<_, Vec<String>>::new();
    let mut unknown = BTreeSet::new();
    let manifest = plan.workspace().manifest(Path::new("")).is_some();
    let mut failures = BTreeMap::new();
    for (key, input) in corpus.selected(|_, path| {
        path.extension()
            .is_some_and(|ext| ext == "rs" || ext == "py")
            && !planned.contains(path)
    }) {
        let Some(owner) = plan
            .topology()
            .partition()
            .owner(key)
            .filter(|owner| owners.contains(*owner))
        else {
            continue;
        };
        let python = key.as_bytes().ends_with(b".py");
        let group = (owner, python);
        if python {
            if let Err(cause) = &input {
                if plan.profiles().failures.contains(cause) {
                    unknown.insert(owner);
                    continue;
                }
                if corpus.findings().contains(cause) {
                    continue;
                }
            }
            if seen.contains(&group) || !python_test_name(key.as_bytes()) {
                continue;
            }
        } else {
            match rust_tests(plan, owner, input.as_deref().map_err(Box::as_ref)) {
                Ok(false) => continue,
                Err(error) => {
                    let (_, _, count) = failures
                        .entry(owner)
                        .or_insert_with(|| (key.display(), error, 0_usize));
                    *count += 1;
                    continue;
                }
                Ok(true) => {}
            }
        }
        let package = input
            .ok()
            .and_then(|path| packages.get(path))
            .map(|directory| plan.labels().adoption().owner_of(directory).as_str());
        groups
            .entry((group, package))
            .or_default()
            .push(key.display());
    }
    let mut findings = Vec::new();
    for (owner, (path, error, count)) in failures {
        findings.push(read_failure(owner, path, &error, count));
    }
    for (((owner, python), package), paths) in groups {
        if python && unknown.contains(owner) {
            continue;
        }
        let some = seen.contains(&(owner, python));
        let count = if some { 1 } else { paths.len() };
        let reason = omission_reason(owner, python, count, manifest, package);
        let examples = if some { paths.len() } else { 1 };
        for path in paths.into_iter().take(examples) {
            findings.push(Finding::UnreadTests {
                owner: owner.into(),
                path,
                reason: reason.clone(),
                failed: false,
                count,
            });
        }
    }
    findings
}

fn test_packages(plan: &ExecutionPlan) -> std::collections::BTreeMap<&Path, &Path> {
    plan.profiles()
        .sources()
        .iter()
        .map(|source| (source.path(), source.package_directory()))
        .collect()
}

fn python_test_name(path: &[u8]) -> bool {
    let name = path.rsplit(|byte| *byte == b'/').next().unwrap_or_default();
    name.starts_with(b"test_") || name.ends_with(b"_test.py")
}

fn read_failure(owner: &str, path: String, error: &str, count: usize) -> crate::Finding {
    let files = if count == 1 { "file" } else { "files" };
    crate::Finding::UnreadTests {
        owner: owner.into(),
        path,
        reason: format!(
            "could not read {count} Rust source {files} to look for tests. First cause: {error}"
        ),
        failed: true,
        count,
    }
}

fn omission_reason(
    owner: &str,
    python: bool,
    count: usize,
    manifest: bool,
    package: Option<&str>,
) -> String {
    let subject = match count {
        1 => "this file".to_owned(),
        2 => "this file and one other".to_owned(),
        n => format!("this file and {} others", n - 1),
    };
    let holds = if count == 1 { "holds" } else { "hold" };
    if let Some(package) = package {
        return format!(
            "{subject} {} not checked because the package belongs to {package}, which does not use profile.tests-conform. Activate the policy for {package} too.",
            if count == 1 { "was" } else { "were" }
        );
    }
    if python {
        format!(
            "{subject} {} a Python test name, but no Python test file was selected for {owner}. Use test_*.py under ci/ or tests/ at the package or repository root, or rename a helper.",
            if count == 1 { "has" } else { "have" }
        )
    } else if manifest {
        format!(
            "{subject} {holds} Rust tests that were not checked. Tests are read from src/ and tests/ in the packages of the root Cargo.toml. Move them there or add their package to its members."
        )
    } else {
        format!(
            "{subject} {holds} Rust tests that were not checked. No root Cargo.toml was selected. A .linter folder beside a workspace Cargo.toml checks only that tree. Run check there."
        )
    }
}

fn deduplicate_reads(
    findings: &mut Vec<crate::Finding>,
    producers: &mut Vec<Option<&'static str>>,
) {
    let mut shown = std::collections::BTreeSet::new();
    let mut sources = producers.iter().copied();
    let mut kept = Vec::with_capacity(findings.len());
    findings.retain(|finding| {
        let source = sources.next().flatten();
        let fresh = !matches!(
            finding,
            crate::Finding::TraversalFailure { .. }
                | crate::Finding::SourceParseFailure { .. }
                | crate::Finding::MissingTrackedPath { .. }
        ) || shown.insert(finding.to_string());
        if fresh {
            kept.push(source);
        }
        fresh
    });
    *producers = kept;
}

// Reader attribution is complete before two policies share one repair.
const fn display_verdict(listing_failed: bool, finding: &crate::Finding) -> bool {
    use crate::Finding;
    match finding {
        Finding::VacuousSurface { .. }
        | Finding::NothingGoverned { .. }
        | Finding::UngovernedActivation { .. }
        | Finding::SpdxIdleRow { .. }
        | Finding::InterchangeIdleRow { .. }
        | Finding::FilePathIdleGlossRow { .. } => !listing_failed,
        _ => true,
    }
}
