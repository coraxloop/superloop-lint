// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

use super::{
    CoverageReport, ExecutionPlan, GraphReport, Label, Path, ReportedFinding, ShapeReport,
    analyze_claims, analyze_selected, configuration, cover, dangling, execution_plan, summarise,
    summarise_coverage, summarise_shape,
};
use crate::observation::{Counter, StageDescriptor as Stage, StageMode as Mode};

pub const CENSUS_OBSERVATION_PROFILE: crate::observation::Profile = crate::observation::Profile {
    selector: "census",
    stages: &[Stage::new("census.audit", Mode::Verify).with_counters(&[Counter::ItemsInspected])],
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

pub fn report(root: &Path, label: Option<&Label>, hubs: usize) -> GraphReport {
    let plan = execution_plan(root, configuration(root));
    report_with_plan(&plan, label, hubs)
}

pub fn report_with_plan(plan: &ExecutionPlan, label: Option<&Label>, hubs: usize) -> GraphReport {
    let _stage = crate::observation_span!("report.collect").entered();
    let mut facts = crate::source_facts::SourceFacts::new(
        plan.profiles().sources(),
        plan.profiles().constant_sources(),
    );
    let root = plan.root();
    let packages = plan.workspace().packages().to_vec();
    let (test_census, _census_findings) =
        crate::census::take_planned_census_prepared(root, plan.profiles().sources(), &mut facts);
    let (assets, _cover_findings) = cover(&packages, &test_census);

    let (sources, _carrier_findings) = plan.labels().read(root);
    let (analysis, _) = analyze_selected(
        plan,
        &sources,
        &super::code_surface_prepared(plan, &assets, &mut facts),
    );

    GraphReport {
        root: root.to_string_lossy().into_owned(),
        sources_scanned: analysis.sources_scanned(),
        summary: summarise(&analysis, label, hubs),
        dangling: dangling(&analysis)
            .into_iter()
            .map(ReportedFinding::from)
            .collect(),
    }
}

pub fn shape(root: &Path) -> ShapeReport {
    let plan = execution_plan(root, configuration(root));
    shape_with_plan(&plan)
}

pub fn shape_with_plan(plan: &ExecutionPlan) -> ShapeReport {
    let _stage = crate::observation_span!("shape.collect").entered();
    let root = plan.root();
    let adoption = plan.labels().adoption();
    let (sources, _carrier_findings) = plan.labels().read(root);

    ShapeReport {
        root: root.to_string_lossy().into_owned(),
        sources_scanned: sources.len(),
        summary: summarise_shape(adoption, &sources),
    }
}

pub fn coverage(root: &Path, uncited: usize) -> CoverageReport {
    let plan = execution_plan(root, configuration(root));
    coverage_with_plan(&plan, uncited)
}

pub fn coverage_with_plan(plan: &ExecutionPlan, uncited: usize) -> CoverageReport {
    let _stage = crate::observation_span!("coverage.collect").entered();
    let mut facts = crate::source_facts::SourceFacts::new(
        plan.profiles().sources(),
        plan.profiles().constant_sources(),
    );
    let root = plan.root();
    let packages = plan.workspace().packages().to_vec();
    let adoption = plan.labels().adoption();
    let (test_census, _census_findings) =
        crate::census::take_planned_census_prepared(root, plan.profiles().sources(), &mut facts);
    let (assets, _cover_findings) = cover(&packages, &test_census);

    let (sources, _carrier_findings) = plan.labels().read(root);
    let (analysis, _) = analyze_selected(
        plan,
        &sources,
        &super::code_surface_prepared(plan, &assets, &mut facts),
    );

    // The report counts what is written and holds nobody to writing it, so the
    // closed set is the one input this command has no use for.
    let (claim, claims, _claim_findings) = analyze_claims(&assets, &[]);

    CoverageReport {
        root: root.to_string_lossy().into_owned(),
        sources_scanned: analysis.sources_scanned(),
        summary: summarise_coverage(&analysis, adoption, &claims, claim.covered, uncited),
    }
}
