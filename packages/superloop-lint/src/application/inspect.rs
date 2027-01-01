// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    CoverageReport, ExecutionPlan, GraphReport, Label, Path, ReportedFinding, ShapeReport,
    analyze_claims, analyze_selected, configuration, cover, dangling, require_complete, summarise,
    summarise_coverage, summarise_shape,
};
use crate::engine::Analysis;
use crate::observation::{Counter, StageDescriptor as Stage, StageMode as Mode};
use crate::{Finding, ReadError};

pub const CENSUS_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "census",
    stages: &[Stage::new("census.audit", Mode::Verify).with_counters(&[Counter::ItemsInspected])],
};
pub const PUBLIC_SET_OBSERVATION_PROFILE: crate::observation::Profile =
    crate::observation::Profile {
        selector: "public-set",
        stages: &[
            Stage::new("public-set.select", Mode::Evaluate),
            Stage::new("public-set.write", Mode::Publish),
        ],
    };
pub const EXPORT_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "export",
    stages: &[
        Stage::new("export.collect", Mode::Evaluate),
        Stage::new("export.write", Mode::Publish),
    ],
};
pub const CITATION_SITES_OBSERVATION_PROFILE: crate::observation::Profile =
    crate::observation::Profile {
        selector: "citation-sites",
        stages: &[Stage::new("citation-sites.collect", Mode::Evaluate)],
    };
pub const REPORT_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "report",
    stages: &[Stage::new("report.collect", Mode::Evaluate)],
};
pub const COVERAGE_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "coverage",
    stages: &[Stage::new("coverage.collect", Mode::Evaluate)],
};
pub const SHAPE_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "shape",
    stages: &[Stage::new("shape.collect", Mode::Evaluate)],
};

/// A complete graph and its inputs for coverage, site resolution and export.
pub struct Inspection {
    pub sources: Vec<crate::carrier::Source>,
    pub assets: Vec<crate::profile::CoveredAsset>,
    pub analysis: Analysis,
}

pub fn inspect_graph(plan: &ExecutionPlan) -> Result<Inspection, Vec<Finding>> {
    inspect_surface(plan, false)
}

pub fn inspect_surface(plan: &ExecutionPlan, publishing: bool) -> Result<Inspection, Vec<Finding>> {
    let mut facts = crate::source_facts::SourceFacts::new(
        plan.profiles().sources(),
        plan.profiles().constant_sources(),
    );
    let (census, census_reads) = crate::census::take_planned_census_prepared(
        plan.root(),
        plan.profiles().sources(),
        &mut facts,
    );
    let (assets, _) = cover(plan.workspace().packages(), &census);
    let (sources, carrier_reads) = plan.labels().read(plan.root());
    let (mut code, code_reads) = super::code_surface_prepared(plan, &assets, &mut facts);
    code.tests = assets;
    // Exports need definitions only. A citation-only file cannot hide a definition.
    let (analysis, data) = if publishing {
        (
            super::analyze_for_plan_data(plan, &sources, &code, &[]),
            Vec::new(),
        )
    } else {
        analyze_selected(plan, &sources, &code)
    };
    require_complete(
        plan.workspace()
            .graph_failures()
            .iter()
            .cloned()
            .chain(super::listing_failures(plan, true))
            .chain(census_reads)
            .chain(carrier_reads)
            .chain(code_reads)
            // The registry contains definitions. An absent data citation or
            // an open commentary fence can hide edges but cannot mint a label.
            .chain(
                data.into_iter()
                    .chain(analysis.findings().iter().cloned())
                    .filter(|finding| {
                        !publishing
                            || matches!(
                                finding,
                                Finding::TraversalFailure { .. }
                                    | Finding::SourceParseFailure { .. }
                                    | Finding::UnpairedBacktick { .. }
                            )
                    }),
            ),
    )?;
    Ok(Inspection {
        sources,
        assets: code.tests,
        analysis,
    })
}

pub fn report(root: &Path, label: Option<&Label>, hubs: usize) -> Result<GraphReport, ReadError> {
    let plan = ExecutionPlan::compile(root, configuration(root)).map_err(ReadError::Plan)?;
    report_with_plan(&plan, label, hubs).map_err(ReadError::Reads)
}

pub fn report_with_plan(
    plan: &ExecutionPlan,
    label: Option<&Label>,
    hubs: usize,
) -> Result<GraphReport, Vec<Finding>> {
    let _stage = crate::observation_span!("report.collect").entered();
    let root = plan.root();
    let Inspection { analysis, .. } = inspect_graph(plan)?;
    Ok(GraphReport {
        root: root.to_string_lossy().into_owned(),
        sources_scanned: analysis.sources_scanned(),
        summary: summarise(&analysis, label, hubs),
        dangling: dangling(&analysis)
            .into_iter()
            .filter(|finding| super::applicable_pair(plan, finding, None).is_ok())
            .map(|finding| {
                let context = crate::repair::Context {
                    invocation: Some(crate::repair::Invocation {
                        root,
                        snapshot: plan.snapshot(),
                    }),
                    test_hint: analysis.test_hint(&finding),
                    ..Default::default()
                };
                ReportedFinding::new(finding, false, &context)
            })
            .collect(),
    })
}

pub fn shape(root: &Path) -> Result<ShapeReport, ReadError> {
    let plan = ExecutionPlan::compile(root, configuration(root)).map_err(ReadError::Plan)?;
    shape_with_plan(&plan).map_err(ReadError::Reads)
}

pub fn shape_with_plan(plan: &ExecutionPlan) -> Result<ShapeReport, Vec<Finding>> {
    let _stage = crate::observation_span!("shape.collect").entered();
    let root = plan.root();
    let adoption = plan.labels().adoption();
    let (sources, findings) = plan.labels().read(root);
    require_complete(
        super::listing_failures(plan, false)
            .into_iter()
            .chain(findings),
    )?;
    Ok(ShapeReport {
        root: root.to_string_lossy().into_owned(),
        sources_scanned: sources.len(),
        summary: summarise_shape(adoption, &sources),
    })
}

pub fn coverage(root: &Path, uncited: usize) -> Result<CoverageReport, ReadError> {
    let plan = ExecutionPlan::compile(root, configuration(root)).map_err(ReadError::Plan)?;
    coverage_with_plan(&plan, uncited).map_err(ReadError::Reads)
}

pub fn coverage_with_plan(
    plan: &ExecutionPlan,
    uncited: usize,
) -> Result<CoverageReport, Vec<Finding>> {
    let _stage = crate::observation_span!("coverage.collect").entered();
    let root = plan.root();
    let adoption = plan.labels().adoption();
    let Inspection {
        analysis, assets, ..
    } = inspect_graph(plan)?;
    // The report counts what is written and holds nobody to writing it, so the
    // closed set is the one input this command has no use for.
    let (claim, claims, _claim_findings) = analyze_claims(&assets, &[]);

    Ok(CoverageReport {
        root: root.to_string_lossy().into_owned(),
        sources_scanned: analysis.sources_scanned(),
        summary: summarise_coverage(&analysis, adoption, &claims, claim.covered, uncited),
    })
}
