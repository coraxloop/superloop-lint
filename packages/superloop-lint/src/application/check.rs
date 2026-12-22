// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use std::fmt::Write as _;

use super::{
    Attribution, CheckReport, Configuration, DEFAULT_UNCITED, ExecutionPlan, Passes, Path,
    Verdicts, analyze_claims, analyze_constants, analyze_legacy, analyze_profile, analyze_selected,
    analyze_todos, attribute_findings, attribute_profile_owners, burn_counts, cited_edges,
    configuration, cover_legacy, execution_plan, extend_findings, label_code_surface_prepared,
    planned_folders, policy_attribution, selected_claim_assets, summarise_coverage,
    take_planned_legacy_census, take_planned_todo_census, ungoverned_findings, verify_assemblies,
    verify_configuration_with_plan, verify_indexes, verify_layers, verify_migrations,
    verify_planned_matrices,
};
use crate::observation::{StageDescriptor as Stage, StageMode as Mode, WorkCounter as Counter};

pub const OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "check",
    stages: &[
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
    {
        let observation_span = crate::observation_span!("check.evaluate");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        check_with_plan_unobserved(plan)
    }
}
#[expect(
    clippy::too_many_lines,
    reason = "the report assembles all passes in finding order"
)]
pub(super) fn check_with_plan_unobserved(plan: &ExecutionPlan) -> CheckReport {
    let root = plan.root();
    let declared = plan.snapshot();
    let packages = plan.workspace().packages().to_vec();
    let workspace_findings = plan.workspace().findings().to_vec();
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
    let (profile, assets, profile_findings) = {
        let observation_span = crate::observation_span!("check.inventory.tests");
        crate::observation::apply_attribution(
            &observation_span,
            policy_attribution("profile.tests-conform"),
        );
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            let (test_census, _census_findings) =
                crate::census::take_planned_census_prepared(root, &test_sources, &mut facts);
            analyze_profile(&packages, &test_census)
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
    let code = code.with_legacy(&legacy_sites).with_constants(&constants);

    let (sources, carrier_findings) = plan.labels().read(root);
    let refused_findings =
        crate::refused::analyze(&sources, plan.topology().partition(), declared.refused());
    let (analysis, data_findings) = analyze_selected(plan, &sources, &code);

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
    let (matrix_folders, matrix_walk_findings) = {
        let observation_span = crate::observation_span!("check.matrices.plan");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        planned_folders(plan.profiles().sources(), names.as_ref(), &matrices)
    };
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
            verify_assemblies(root, plan.publications())
        }
    };
    let (censused, burn_findings) = {
        let observation_span = crate::observation_span!("check.migrations.check");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            verify_migrations(root, plan)
        }
    };
    let (layers, layer_findings) = {
        let observation_span = crate::observation_span!("check.layers.check");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            crate::observation::add(Counter::ChecksRun, 1);
            verify_layers(root, &packages, adoption, &analysis, declared.may_cite())
        }
    };
    let (mut configuration, configuration_findings) = {
        let observation_span = crate::observation_span!("guard.configuration");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        verify_configuration_with_plan(plan, &cited_edges(adoption, &analysis))
    };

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
            // is verified, because a writing mode's guard refuses on any finding at
            // all and an advisory that stopped a writer would be a warning deciding
            // an exit code.
            extend_findings(
                &mut before,
                &mut producers,
                ungoverned_findings(configuration.as_ref()),
                None,
            );
            extend_findings(
                &mut before,
                &mut producers,
                declared.advisories().to_vec(),
                None,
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
            crate::public_set::check(root)
        }
    };
    let tolerated = {
        let observation_span = crate::observation_span!("check.findings.attribute");
        crate::observation::apply_attribution(&observation_span, Attribution::clear());
        let _observation_guard = observation_span.entered();
        {
            extend_findings(&mut before, &mut producers, public_set_findings, None);
            attribute_profile_owners(&mut before, &packages, adoption);

            // The pairs are counted here rather than where the configuration is
            // verified, because the verification runs before the passes it shares a
            // report with: what a pair produced is only known once every finding is in.
            debug_assert_eq!(before.len(), producers.len());
            attribute_findings(
                plan,
                &analysis,
                &mut before,
                &producers,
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

            let mut report =
                CheckReport::new(root, &analysis, passes, verdicts, before, &tolerated);
            for (reported, producer) in report.findings.iter_mut().zip(producers) {
                reported.producer = producer;
            }
            let mut emitting = super::EmittingPolicy::new(root);
            for reported in &mut report.findings {
                if reported.tolerated || reported.finding.allowance_subject().is_none() {
                    continue;
                }
                let policy = emitting.of_with_producer(&reported.finding, reported.producer);
                let owner = super::governing_owner(plan.topology().partition(), &reported.finding);
                if let Some(pair) = plan.snapshot().policies().iter().find(|pair| {
                    pair.family.is_none()
                        && Some(pair.policy.as_str()) == policy
                        && Some(pair.owner.as_str()) == owner
                        && matches!(
                            plan.snapshot().lists().get(*pair),
                            Some(crate::snapshot::Rows::Allowances(_))
                        )
                }) {
                    let _ignored = write!(
                        reported.message,
                        "; review growth with superloop-lint burn --append --root {} --owner {} --policy {}",
                        root.display(),
                        pair.owner,
                        pair.policy
                    );
                }
            }
            report.public_set = public_set;
            report.with_deferred(declared.deferred_policies())
        }
    }
}
