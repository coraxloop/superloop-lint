// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Command-line entrypoint for the label-calculus linter.
//!
//! # Output contract
//!
//! This command follows the global JSON-only output contract of (´[TOOLS-spec:output:machine-json-streams]´).
//! Stdout carries exactly one JSON result object followed by one newline, stderr
//! carries JSON control-plane and diagnostic records. Direct output also works
//! when attached to a terminal.
//!
//! # Documented exit-code exception
//!
//! (´[TOOLS-spec:output:machine-json-streams]´) leaves the exit-code taxonomy beyond the shared `success`,
//! `failure`, and `usage` classes to the owning command's contract. A check that
//! runs to completion and reports findings has not failed as a command: it has
//! produced its result. Emitting that result on stdout while still signalling
//! the outcome in the exit status needs one command-specific class, so this
//! command adds exit code 3 for "the check completed and found failures". The
//! shared classes keep their meanings, and stdout stays empty for both of them.
//!
//! | Code | Meaning |
//! |------|---------|
//! | 0    | The command completed and the corpus is in good standing. |
//! | 1    | The command itself failed; stdout is empty. |
//! | 2    | Usage failure; stdout is empty. |
//! | 3    | The command completed and found failures; stdout carries the report. |
//!
//! The fix command takes the same taxonomy: by default it reports what the
//! sweep would do and writes nothing, while `--write` applies the reported
//! changes. It exits 0 when the sweep handled every label it was asked for, and
//! 3 when it completed but left findings — an asset whose standard place it
//! refused to write, say. Refusing to write against a working tree with changes
//! is a precondition failure of the command itself, so that exits 1 with an
//! empty stdout.
//!
//! The fmt command reaches 3 in `--check` mode when it completed and found files
//! whose formatted bytes differ. It also reaches 3 in either mode when a file
//! was recorded as a rejection: a source that cannot be read, one whose bytes
//! the parser cannot take as UTF-8, or one the integrity guard refuses. Write
//! mode exits 0 when it applied its guarded changes with nothing rejected.
//! Discovery and write failures are reported per path. An invalid explicit
//! file type stops discovery before edits and exits 1 with empty stdout.
//!
//! The assemble command takes the same taxonomy as the check, because it is one:
//! its default mode is the exact-byte freshness comparison of (´rule:lintcontracts:projections´) and
//! nothing else, so a publication that is not what its parts say it is exits 3
//! with the report on stdout. With `--write` the publications are regenerated
//! first, and the staleness it repaired is no longer reported — what remains at
//! exit 3 is what writing could not fix, such as a manifest listing a part that
//! is not there.
//!
//! The project command takes the same taxonomy as the check, because in its
//! default mode it is one: it regenerates both projections of ADR-T-017 and
//! compares them to the committed bytes, writing nothing, so a projection that is
//! not what its labels say it is exits 3 with the report on stdout. With `--write`
//! the projections are rewritten first, and what remains at exit 3 is what writing
//! could not fix.
//!
//! There is no fix mode for the claim profile, and the absence is a consequence of
//! ADR-T-017's own kind assignment rather than an omission. A claim stands on an
//! authorship warrant: the author of a test chooses what the test establishes and
//! what to call that statement, and no rule computes it. A sweep that wrote claims
//! would be inventing the one thing the policy asks a person for. The check runs
//! the claim pass automatically for tests in files whose owner enabled it.
//!
//! The report, coverage, and shape commands are informational and therefore never
//! produce code 3. The report describes the reference graph and decides nothing about
//! it: uncited mints are ordinary, and the citations that do fail are the
//! check's verdict, restated here for a reviewer's convenience rather than
//! judged a second time. The shape command measures sizes and decides nothing
//! about them either: a long environment may be exactly right, a short one may
//! be the sharpest paragraph in the corpus, and a gate over size would be wrong
//! about both. The coverage command measures what the claims come to and decides
//! nothing about that: a statement nobody cites is the ordinary case, and an
//! intent nobody has kept is a promise written down rather than a rule broken —
//! which is the whole reason ADR-T-017 makes uncoveredness a report line instead
//! of a tracker column. Either command exits 0 however long its listings are; 1 and 2
//! keep their shared meanings, so a caller can still tell "the report is in your
//! hands" from "the command did not run".

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`selected_exit_codes_match_the_command_contract`] | observation | CLI exit mapping is limited to the four established statuses. |
//! | [`terminal_help_and_version_keep_their_contracts`] | observation | Help and version parse to successful control records. |
//! | [`failed_observation_delivery_keeps_the_selected_exit`] | observation | Secondary stderr delivery does not change the selected semantic exit. |
//! | [`panic_records_keep_identity`] | identity | Panic records retain the process identity without exposing a panic payload. |
//! | [`unavailable_running_image_is_named_without_refusing`] | identity | A missing running-image handle is a named absence, never an execution prerequisite. |

#[path = "superloop-lint/commands/mod.rs"]
mod commands;
use commands::{
    run_assemble, run_burn_command, run_census, run_check, run_citation_sites, run_coverage,
    run_export, run_fix, run_fmt, run_project, run_report, run_shape,
};

#[path = "superloop-lint/checker_output.rs"]
mod checker_output;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Instant;

const _: () = assert!(matches!(
    tracing::level_filters::STATIC_MAX_LEVEL,
    tracing::level_filters::LevelFilter::TRACE
));

use clap::{Parser, Subcommand};
use serde::Serialize;
use superloop_lint::observation::{self, Attribution};
use superloop_lint::observation::{FailureClass, Output, Publication, WorkCounter};
use superloop_lint::output_policy as policy;
use superloop_lint::{
    AssemblyWritePlan, BurnWritePlan, Configuration, Control, ControlWritePlan, DEFAULT_HUBS,
    DEFAULT_UNCITED, ExecutionPlan, ExportReport, ExportReportV2, FixWritePlan, Label,
    MaintenanceMode, PlanError, ProjectionWritePlan, SnapshotMode, VersionedRegistryDocument,
    WriteGuardPlan, assemble_with_write_plan, burn_with_write_plan, check_reader_readiness,
    check_with_plan, configuration_with_mode, coverage_with_plan, export_versioned_with_plan,
    fix_todo_with_write_plan, fix_with_write_plan, format_paths, is_tree_dirty,
    maintain_generated_with_plan, project_with_write_plan, report_with_plan, shape_with_plan,
    verify_write_guard, write_versioned_export,
};
use superloop_machine_output as output;

/// The command name used in control-plane records.
///
/// The name is the crate's, and the crate is registered under it by the owner
/// convention, which tables this workspace's crates against the prefixes derived
/// from their names (´[ORCHESTRATION-conv:profiles:owner-prefixes]´). That is what keeps
/// the string from being a second name for one program: a control-plane record
/// naming this command names the package a reader can find, and renaming the
/// crate is what would move it.
///
/// ´const:indexlinter:control-plane-command-name´ (´[ORCHESTRATION-alg:const:text]´)
/// ´const:indexlinter:control-plane-command-name-text-x225299a4´
const COMMAND: &str = "superloop-lint";

/// Exit code for a completed check that found failures.
///
/// The output contract reserves nothing at this number: zero, one and two carry
/// their shared meanings, and a command-specific non-usage code is left to be
/// documented by the owning command contract. This command's contract now
/// documents one, and fixes the figure rather than deferring to a document that
/// defers back (´rule:lintcontracts:verdicts´): three is this binary's
/// only command-specific code, and it means the run finished, wrote its report,
/// and that report carries a finding of failing severity.
///
/// The class exists because the shared three cannot say that. One would be a lie
/// about the run and would oblige an empty stdout, throwing away the report the
/// caller asked for; zero would be a lie about the corpus and would make every
/// gate running this command useless. The outcome travels in the status and the
/// report travels on stdout, and this is the number that pairs them.
///
/// The configuration probe's own exit 3 belongs to a different program and is no
/// relation (´rule:lintcontracts:verdicts´).
///
/// ´const:indexlinter:unclean-check-exit´ (´[ORCHESTRATION-alg:const:count]´)
/// ´const:indexlinter:unclean-check-exit-count-3´
const FINDINGS: u8 = 3;

#[derive(Serialize)]
struct TimedReport<'a, T>
where
    T: Serialize + ?Sized,
{
    #[serde(flatten)]
    report: &'a T,
    elapsed_micros: u128,
}

#[derive(Parser)]
#[command(name = COMMAND, version, about = "Check the corpus against the label rules")]
struct Args {
    #[command(subcommand)]
    command: Command,

    /// Read the tree as an extracted public pack whose local partition has zero reach.
    #[arg(long, global = true)]
    public_pack: bool,

    /// Read-only outside-tree burn-value document used when the declared one is absent.
    #[arg(long, value_name = "PATH", global = true, requires = "public_pack")]
    burn_input: Option<PathBuf>,

    #[command(flatten)]
    base: output::DebugArgs,
}

#[derive(Subcommand)]
enum Command {
    /// List tracked paths included or excluded by public-set.toml.
    ///
    /// Git supplies the tracked paths. The file lists sorted paths relative to the
    /// repository root, one per line. Read the file only after exit 0.
    PublicSet {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        /// Choose which paths to write.
        #[arg(long, value_parser = ["included", "excluded"])]
        class: String,
        /// Replace this file after the whole selection passes. Exit 3 leaves it as it was.
        /// A relative path starts at the current folder, not at --root. Git must not track it.
        #[arg(long, value_name = "FILE")]
        out: PathBuf,
    },
    /// Emit the check recognizer's resolved citation sites as versioned JSON.
    CitationSites {
        #[arg(long, default_value = ".")]
        root: PathBuf,
        #[command(flatten)]
        output: checker_output::CheckOutputArgs,
    },
    /// Publish local owners' labels and the corpus's kind relation as TOML.
    Export {
        /// Repository root whose labels are exported.
        #[arg(long, default_value = ".")]
        root: PathBuf,

        /// Select one locally minted owner; omission publishes every local owner.
        #[arg(long)]
        owner: Option<String>,

        /// Destination of the registry TOML document.
        #[arg(long)]
        out: PathBuf,

        #[command(flatten)]
        output: checker_output::CheckOutputArgs,
    },
    /// Check every carrier source and report every finding.
    #[command(
        long_about = concat!("Run in the directory containing .linter or pass --root DIR. Redirect JSON stdout to a file outside the checkout. Setup requires owners.toml, environments.toml, policies.toml, lists.toml and shape.toml in .linter plus active policy documents. Selected Python tests use SUPERLOOP_LINT_PYTHON or try python3 then python on PATH with isolated mode, string AST constants, source end positions and compatible syntax. Rust tests come from .rs files under src/ and tests/ in packages found through the root Cargo.toml. Python tests come from test_*.py under ci/ and tests/ relative to the deepest containing package or the repository root. A suffix alone (*_test.py) does not qualify. Set the universe in .linter/shape.toml. git-tracked skips untracked files. tracked-exclusive reports untracked files unless an ignore row covers them. See First check at https://github.com/coraxloop/superloop-lint/blob/v", env!("CARGO_PKG_VERSION"), "/packages/superloop-lint/README.md#first-check--secindexlinterfirst-check")
    )]
    Check {
        /// Repository root whose carrier is checked.
        #[arg(long, default_value = ".")]
        root: PathBuf,

        #[command(flatten)]
        output: checker_output::CheckOutputArgs,
    },
    /// Audit Meson's declared and excluded paths against the tracked checkout.
    Census {
        #[arg(long, default_value = ".")]
        root: PathBuf,

        #[arg(long, value_name = "FILE")]
        declared: PathBuf,

        #[arg(long, value_name = "FILE")]
        excluded: PathBuf,

        #[arg(long, value_name = "REGEX")]
        pattern: String,

        #[arg(long, value_name = "FILE")]
        required: Option<PathBuf>,

        #[command(flatten)]
        output: checker_output::CheckOutputArgs,
    },
    /// Report the reference graph: orphans, hubs, coverage, and reverse lookups.
    Report {
        /// Repository root whose carrier is read.
        #[arg(long, default_value = ".")]
        root: PathBuf,

        /// Report every citation reaching this label.
        #[arg(long, value_name = "LABEL")]
        cites: Option<String>,

        /// How many of the most-cited mints to list.
        #[arg(long, default_value_t = DEFAULT_HUBS)]
        hubs: usize,
    },
    /// Report what the claims come to: statements written, and intents nobody has kept.
    Coverage {
        /// Repository root whose claims are counted.
        #[arg(long, default_value = ".")]
        root: PathBuf,

        /// How many of the minted statements nothing cites to list.
        #[arg(long, default_value_t = DEFAULT_UNCITED)]
        uncited: usize,
    },
    /// Report the size of every document and environment the corpus carries.
    Shape {
        /// Repository root whose carrier is measured.
        #[arg(long, default_value = ".")]
        root: PathBuf,
    },
    /// Verify, or regenerate, every publication assembled from parts.
    Assemble {
        /// Repository root whose assemblies are verified.
        #[arg(long, default_value = ".")]
        root: PathBuf,

        /// Rewrite every stale publication instead of only reporting it.
        #[arg(long, conflicts_with_all = ["report", "stamp"])]
        write: bool,

        #[command(flatten)]
        output: checker_output::CheckOutputArgs,
    },
    /// Census burn lists or generate readable allowance maintenance.
    ///
    /// The three maintenance modes are mutually exclusive, and each is a reading
    /// of the one relation between what the tree holds and what the lists
    /// declare. Maintenance generates rows from current observations. Bare
    /// verification is the fourth reading and the default. For example, run
    /// `burn --audit --owner PROJECTA --policy labels.citations-local-resolve`
    /// to preview, then `burn --append` to add current debt and `burn --write`
    /// after repair to remove unused capacity. Fingerprint allowance rows
    /// refuse: remove the rows, then run `burn --audit` for the pair.
    /// No mode reads stdin.
    Burn {
        /// Repository root whose burn lists are censused.
        #[arg(long, default_value = ".")]
        root: PathBuf,

        /// Lower every declared ceiling to what the census holds, recording no growth; growth the tree already holds is recorded by the append mode.
        #[arg(long, conflicts_with_all = ["audit", "append"])]
        write: bool,

        /// Compare the declared lists against the tree, writing no declaration.
        #[arg(long, conflicts_with = "append")]
        audit: bool,

        /// Generate additions and increases at current observed counts.
        #[arg(long)]
        append: bool,

        /// Select an owner exactly; repeat to select a union.
        #[arg(long)]
        owner: Vec<String>,
        /// Select a policy exactly; repeat to select a union.
        #[arg(long)]
        policy: Vec<String>,
    },
    /// Verify, or regenerate, three generated surfaces: test indexes, folder matrices and constant pins.
    Project {
        /// Repository root whose projections are verified.
        #[arg(long, default_value = ".")]
        root: PathBuf,

        /// Rewrite every projection to what the labels say instead of only reporting it.
        #[arg(long, conflicts_with_all = ["report", "stamp"])]
        write: bool,

        #[command(flatten)]
        output: checker_output::CheckOutputArgs,
    },
    /// Sweep an inventory profile's labels at every standard place.
    #[command(
        long_about = "Sweep an inventory profile's labels at every standard place. The Python test sweep uses SUPERLOOP_LINT_PYTHON or tries python3 then python on PATH and repairs only safe Python docstring shapes. Preview by default. Stage your changes before --write. See sec:indexlinter:python-test-reading in packages/superloop-lint/README.md."
    )]
    Fix {
        /// Repository root whose assets are swept.
        #[arg(long, default_value = ".")]
        root: PathBuf,

        /// The profile whose labels are swept.
        #[arg(long, value_enum)]
        profile: Profile,

        /// Apply the sweep's changes instead of only reporting them.
        #[arg(long)]
        write: bool,

        /// Sweep even when tracked changes are unstaged or a destination is untracked.
        #[arg(long)]
        allow_dirty: bool,
    },
    /// Format Markdown files into one running line per paragraph and list item.
    Fmt {
        /// Report files that would change without writing them.
        #[arg(long)]
        check: bool,

        /// Markdown files or directories to format recursively.
        #[arg(required = true, value_name = "PATH")]
        paths: Vec<PathBuf>,

        #[command(flatten)]
        output: checker_output::CheckOutputArgs,
    },
}

impl Command {
    const fn operation_token(&self) -> &'static str {
        match self {
            Self::PublicSet { .. } => "public-set",
            Self::Check { .. } => "check",
            Self::Fmt { .. } => "fmt",
            Self::Project { .. } => "project",
            Self::Fix { .. } => "fix",
            Self::Assemble { .. } => "assemble",
            Self::Burn { .. } => "burn",
            Self::Census { .. } => "census",
            Self::Export { .. } => "export",
            Self::CitationSites { .. } => "citation-sites",
            Self::Report { .. } => "report",
            Self::Coverage { .. } => "coverage",
            Self::Shape { .. } => "shape",
        }
    }
    /// Stable mode selector for observation profile routing.
    const fn profile_selector(&self) -> &'static str {
        match self {
            Self::Check { .. } => "check",
            Self::Fmt { check: true, .. } => "fmt-check",
            Self::PublicSet { .. } => "public-set",
            Self::Fmt { check: false, .. } => "fmt-write",
            Self::Project { write: true, .. } => "project-write",
            Self::Project { write: false, .. } => "project-preview",
            Self::Fix {
                profile: Profile::Test,
                write: true,
                ..
            } => "fix-test-write",
            Self::Fix {
                profile: Profile::Test,
                write: false,
                ..
            } => "fix-test-preview",
            Self::Fix {
                profile: Profile::Todo,
                write: true,
                ..
            } => "fix-todo-write",
            Self::Fix {
                profile: Profile::Todo,
                write: false,
                ..
            } => "fix-todo-preview",
            Self::Assemble { write: true, .. } => "assemble-write",
            Self::Assemble { write: false, .. } => "assemble-verify",
            Self::Burn { audit: true, .. } | Self::Burn { append: true, .. } => "burn-maintenance",
            Self::Burn { write: true, .. } => "burn-write",
            Self::Burn { write: false, .. } => "burn-verify",
            Self::Census { .. } => "census",
            Self::Export { .. } => "export",
            Self::CitationSites { .. } => "citation-sites",
            Self::Report { .. } => "report",
            Self::Coverage { .. } => "coverage",
            Self::Shape { .. } => "shape",
        }
    }

    /// The repository root this invocation names.
    ///
    /// Every corpus subcommand takes one, and the configuration is read from it
    /// before that subcommand runs. The path-oriented formatter has no root and
    /// is dispatched before this accessor is used.
    const fn root(&self) -> Option<&PathBuf> {
        match self {
            Self::CitationSites { root, .. }
            | Self::Export { root, .. }
            | Self::Check { root, .. }
            | Self::Census { root, .. }
            | Self::Report { root, .. }
            | Self::Coverage { root, .. }
            | Self::Shape { root, .. }
            | Self::Assemble { root, .. }
            | Self::Burn { root, .. }
            | Self::Project { root, .. }
            | Self::Fix { root, .. } => Some(root),
            Self::Fmt { .. } | Self::PublicSet { .. } => None,
        }
    }
}

/// The inventory profiles the fix mode can sweep.
#[derive(Clone, Copy, clap::ValueEnum)]
enum Profile {
    /// Test labels.
    Test,
    /// To-do labels.
    Todo,
}

fn parse_args() -> Result<Args, Box<output::EarlyExit>> {
    let args = output::parse_args_from::<Args, _, _>(std::env::args_os()).map_err(Box::new)?;
    if let Some(option) =
        output_pair(&args.command).and_then(checker_output::CheckOutputArgs::empty_option)
    {
        let mut record = output::ControlPlaneRecord::usage_error(COMMAND, "invalid_value");
        record.message = format!("The path for {option} is empty. Supply a file name.");
        return Err(Box::new(output::EarlyExit::new(
            record,
            output::ExitClass::Usage,
        )));
    }
    Ok(args)
}

fn main() -> ExitCode {
    let started = Instant::now();
    let scope = policy::install_observation_tracing(started);
    let root = superloop_lint::observation_span!("operation");
    let guard = root.enter();
    let mut command = COMMAND;
    let (code, publish) = (|| {
        register_identity_observed();
        policy::install_json_panic_hook(COMMAND);
        policy::version_or_exit("superloop-lint", env!("CARGO_PKG_VERSION"), None);
        let command_started = Instant::now();
        let parsed = {
            let observation_span = superloop_lint::observation_span!("admission.arguments");
            superloop_lint::observation::apply_attribution(&observation_span, Attribution::clear());
            let _observation_guard = observation_span.clone().entered();
            {
                let parsed = parse_args();
                if parsed
                    .as_ref()
                    .is_err_and(|exit| exit.exit == output::ExitClass::Usage)
                {
                    superloop_lint::observation::refuse(&observation_span, FailureClass::Usage);
                }
                parsed
            }
        };
        let args = match parsed {
            Ok(args) => args,
            Err(exit) => {
                let _ignored = policy::emit_control_plane_record(&exit.record);
                let usage = exit.exit == output::ExitClass::Usage;
                if usage {
                    scope.refuse(FailureClass::Usage);
                    scope.finish_cli(2, Publication::NotAttempted);
                }
                return (exit.exit.exit_code(), usage);
            }
        };

        setup_admission_observed(args.base.debug);
        let selected = args.command.profile_selector();
        let output = output_pair(&args.command).map_or(Output::Direct, |pair| {
            if pair.report.is_some() {
                Output::Build
            } else {
                Output::Direct
            }
        });
        scope.admitted(
            args.command.operation_token(),
            superloop_lint::observation_profile(selected),
            output,
        );
        command = args.command.operation_token();
        let code = dispatch_admitted(args, command_started);
        scope.finish_exit(selected_exit_code(code));
        (code, true)
    })();
    drop(guard);
    drop(root);
    if publish {
        finish_observation(
            command,
            code,
            scope.snapshot(),
            policy::emit_control_plane_record,
        )
    } else {
        code
    }
}

fn register_identity_observed() {
    let span = superloop_lint::observation_span!("startup.identity");
    superloop_lint::observation::apply_attribution(&span, Attribution::clear());
    let guard = span.enter();
    let _registered = policy::register_build_identity(build_identity());
    drop(guard);
    drop(span);
}

fn setup_admission_observed(debug: bool) {
    let span = superloop_lint::observation_span!("admission.setup");
    superloop_lint::observation::apply_attribution(&span, Attribution::clear());
    let guard = span.enter();
    policy::install_json_panic_hook(COMMAND);
    policy::reload_diagnostic_filter(debug);
    drop(guard);
    drop(span);
}

fn finish_observation(
    command: &str,
    code: ExitCode,
    observation: observation::OperationObservation,
    emit: impl FnOnce(&output::ControlPlaneRecord) -> std::io::Result<()>,
) -> ExitCode {
    let Ok(payload) = serde_json::to_value(observation) else {
        return code;
    };
    let _flushed = std::io::Write::flush(&mut std::io::stdout());
    let mut record = output::ControlPlaneRecord::observation(COMMAND, payload);
    let status = selected_exit_code(code);
    let result = match status {
        0 => "completed",
        3 => "completed with failures, listed in the report",
        1 => "did not finish; see any earlier error messages",
        _ => "refused",
    };
    record.message = format!("{command} {result}. Exit {status}.");
    let _ignored = emit(&record);
    code
}

const fn output_pair(command: &Command) -> Option<&checker_output::CheckOutputArgs> {
    match command {
        Command::CitationSites { output, .. }
        | Command::Export { output, .. }
        | Command::Check { output, .. }
        | Command::Census { output, .. }
        | Command::Assemble { output, .. }
        | Command::Project { output, .. }
        | Command::Fmt { output, .. } => Some(output),
        _ => None,
    }
}

fn dispatch_admitted(args: Args, command_started: Instant) -> ExitCode {
    if let Command::Fmt {
        check,
        paths,
        output,
    } = &args.command
    {
        if !check && output.report.is_some() {
            return refuse_write_pair();
        }
        return run_fmt(paths, *check, output, args.base.debug);
    }

    if let Command::PublicSet { root, class, out } = &args.command {
        return run_public_set(root, class, out, args.base.debug);
    }
    run_corpus_command(args, command_started)
}

fn run_public_set(root: &Path, class: &str, out: &Path, debug: bool) -> ExitCode {
    let result = {
        let _stage = superloop_lint::observation_span!("public-set.select").entered();
        policy::require_consistent_runtime()
            .map_err(|error| error.to_string())
            .and_then(|()| superloop_lint::write_public_set(root, class == "included", out))
    };
    let (paths, findings) = match result {
        Ok(result) => result,
        Err(error) => {
            policy::mark_refusal(FailureClass::Mutation);
            tracing::error!(target: "superloop_lint", "{error}");
            return output::ExitClass::Failure.exit_code();
        }
    };
    let findings: Vec<_> = findings
        .into_iter()
        .map(superloop_lint::ReportedFinding::from)
        .collect();
    let report = serde_json::json!({"class": class, "paths": paths, "findings": findings});
    finish_judgment(
        &report,
        findings.is_empty(),
        &checker_output::CheckOutputArgs {
            report: None,
            stamp: None,
        },
        debug,
    )
}

fn selected_exit_code(code: ExitCode) -> u8 {
    for selected in [0, 1, 2, 3] {
        if code == ExitCode::from(selected) {
            return selected;
        }
    }
    1
}

fn build_identity() -> policy::BuildIdentity {
    let handle = if cfg!(target_os = "linux") {
        Some(std::path::Path::new("/proc/self/exe"))
    } else {
        None
    };
    let (artifact_sha256, digest_absence) = running_image_digest(handle);
    policy::BuildIdentity {
        schema: 1,
        repository: "superloop-lint".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
        source_commit: match env!("SUPERLOOP_LINT_SOURCE_COMMIT") {
            "" => None,
            value => Some(value.to_owned()),
        },
        source_tree: match env!("SUPERLOOP_LINT_SOURCE_TREE") {
            "" => None,
            value => Some(value.to_owned()),
        },
        source_state: env!("SUPERLOOP_LINT_SOURCE_STATE").to_owned(),
        release_tag: match env!("SUPERLOOP_LINT_RELEASE_TAG") {
            "" => None,
            value => Some(value.to_owned()),
        },
        artifact_sha256,
        digest_absence,
    }
}

fn running_image_digest(handle: Option<&std::path::Path>) -> (Option<String>, Option<String>) {
    use sha2::{Digest, Sha256};
    use std::io::Read as _;

    let Some(handle) = handle else {
        return (None, Some("no-running-image-handle".to_owned()));
    };
    let mut bytes_read = 0_u64;
    let measured = (|| {
        observation::add_work(WorkCounter::ArtifactReadAttempts, 1);
        let mut image = std::fs::File::open(handle)?;
        let mut hash = Sha256::new();
        let mut buffer = [0_u8; 8192];
        loop {
            let count = image.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            bytes_read = bytes_read.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
            hash.update(&buffer[..count]);
        }
        // Full measurement permits comparison against an independently retained
        // release artifact. It does not authenticate this executable's claims.
        Ok::<_, std::io::Error>(
            hash.finalize()
                .iter()
                .flat_map(|byte| {
                    const HEX: &[u8; 16] = b"0123456789abcdef";
                    [
                        char::from(HEX[usize::from(byte >> 4)]),
                        char::from(HEX[usize::from(byte & 15)]),
                    ]
                })
                .collect::<String>(),
        )
    })();
    observation::add_work(WorkCounter::ArtifactBytesRead, bytes_read);
    match measured {
        Ok(digest) => (Some(digest), None),
        Err(error) => (
            None,
            Some(
                if error.kind() == std::io::ErrorKind::NotFound {
                    "no-running-image-handle"
                } else {
                    "unreadable"
                }
                .to_owned(),
            ),
        ),
    }
}

#[expect(
    clippy::too_many_lines,
    reason = "the command dispatch covers every corpus operation"
)]
fn run_corpus_command(args: Args, command_started: Instant) -> ExitCode {
    let Some(root) = args.command.root().cloned() else {
        policy::mark_refusal(FailureClass::Plan);
        return output::ExitClass::Failure.exit_code();
    };

    // Every corpus subcommand reads one declared configuration snapshot before
    // it does anything else, and a snapshot that is not one refuses the command
    // entire (´rule:lintcontracts:snapshot´).
    let mode = snapshot_mode(&args);
    let declared = match read_configuration(&root, mode) {
        Ok(declared) => declared,
        Err(code) => {
            policy::mark_refusal(FailureClass::Configuration);
            return code;
        }
    };
    let plan = match read_execution_plan(&root, declared) {
        Ok(plan) => plan,
        Err(code) => {
            policy::mark_refusal(FailureClass::Plan);
            return code;
        }
    };

    if let Err(code) = reader_preflight_observed(&plan, &args.command) {
        policy::mark_refusal(FailureClass::Reader);
        return code;
    }

    match args.command {
        Command::PublicSet { .. } => unreachable!("handled before corpus loading"),
        Command::CitationSites { output, .. } => run_citation_sites(&plan, &output),
        Command::Export {
            owner, out, output, ..
        } => run_export(&plan, owner.as_deref(), &out, &output),
        Command::Check { output, .. } => {
            run_check(&plan, &output, args.base.debug, command_started)
        }
        Command::Census {
            declared,
            excluded,
            pattern,
            required,
            output,
            ..
        } => run_census(
            &plan,
            &declared,
            &excluded,
            &pattern,
            required.as_deref(),
            &output,
            args.base.debug,
        ),
        Command::Report { cites, hubs, .. } => run_report(&plan, cites.as_deref(), hubs),
        Command::Coverage { uncited, .. } => run_coverage(&plan, uncited),
        Command::Shape { .. } => run_shape(&plan),
        Command::Assemble { write, output, .. } => {
            let writer = plan.assembly_write();

            match refuse_incoherent_write(writer.guard(), write) {
                Err(code) => code,
                Ok(()) => run_assemble(writer, write, &output, args.base.debug, command_started),
            }
        }
        Command::Burn {
            write,
            audit,
            append,
            owner,
            policy,
            ..
        } => {
            let maintenance = if audit {
                Some(MaintenanceMode::Audit)
            } else if append {
                Some(MaintenanceMode::Append)
            } else if write {
                Some(MaintenanceMode::Write)
            } else {
                None
            };

            run_burn_command(&plan, maintenance, &owner, &policy, command_started)
        }
        Command::Project { write, output, .. } => {
            let writer = plan.projection_write();

            match refuse_incoherent_write(writer.guard(), write) {
                Err(code) => code,
                Ok(()) => run_project(&writer, write, &output, args.base.debug, command_started),
            }
        }
        Command::Fix {
            profile,
            write,
            allow_dirty,
            ..
        } => {
            let writer = plan.fix_write();

            match refuse_incoherent_write(writer.guard(), write) {
                Err(code) => code,
                Ok(()) => run_fix(writer, profile, write, allow_dirty),
            }
        }
        Command::Fmt {
            check,
            paths,
            output,
        } => run_fmt(&paths, check, &output, args.base.debug),
    }
}

fn reader_preflight_observed(plan: &ExecutionPlan, command: &Command) -> Result<(), ExitCode> {
    let span = superloop_lint::observation_span!("reader.prepare");
    superloop_lint::observation::apply_attribution(&span, Attribution::clear());
    let guard = span.enter();
    let result = reader_preflight(plan, command);
    if result.is_err() {
        superloop_lint::observation::refuse(&span, FailureClass::Reader);
    }
    drop(guard);
    drop(span);
    result
}

fn reader_preflight(plan: &ExecutionPlan, command: &Command) -> Result<(), ExitCode> {
    let reads_python = matches!(
        command,
        Command::Check { .. }
            | Command::Burn { audit: true, .. }
            | Command::Burn { append: true, .. }
            | Command::Burn { write: true, .. }
            | Command::Export { .. }
            | Command::CitationSites { .. }
            | Command::Report { .. }
            | Command::Coverage { .. }
            | Command::Project { .. }
            | Command::Fix {
                profile: Profile::Test,
                ..
            }
    );
    let sources = if matches!(
        command,
        Command::Fix {
            profile: Profile::Test,
            ..
        }
    ) {
        plan.profiles()
            .sources_for("profile.tests-conform", plan.activations())
    } else {
        plan.profiles().sources().to_vec()
    };
    if reads_python && let Err(error) = check_reader_readiness(plan, &sources) {
        tracing::error!(error = %error, "Python reader refused the command");
        return Err(output::ExitClass::Failure.exit_code());
    }
    Ok(())
}

fn snapshot_mode(args: &Args) -> SnapshotMode {
    if args.public_pack {
        SnapshotMode::public_pack(args.burn_input.clone())
    } else {
        SnapshotMode::Normal
    }
}

/// Compile the single execution plan every subcommand receives.
fn read_execution_plan(
    root: &std::path::Path,
    declared: Configuration,
) -> Result<ExecutionPlan, ExitCode> {
    match ExecutionPlan::compile(root, declared) {
        Ok(plan) => Ok(plan),
        Err(PlanError::Configuration(refusals)) => {
            emit_configuration_refusals(&refusals);

            Err(output::ExitClass::Failure.exit_code())
        }
    }
}

/// Read the declared configuration, refusing the command when it is not a snapshot.
///
/// A snapshot that does not parse, names something this binary does not know,
/// duplicates a row, or fails to pair an activated policy with exactly one list
/// in its policy's codec is a refused precondition: the command exits with the
/// shared failure class and an empty stdout, because a command that cannot read
/// its own configuration has no standing to say anything about the corpus
/// (´rule:lintcontracts:verdicts´).
fn read_configuration(
    root: &std::path::Path,
    mode: SnapshotMode,
) -> Result<Configuration, ExitCode> {
    let declared = configuration_with_mode(root, mode);
    let refusals = declared.refusals();

    if refusals.is_empty() {
        return Ok(declared);
    }

    emit_configuration_refusals(refusals);

    Err(output::ExitClass::Failure.exit_code())
}

/// Preserve the named refusal in the message readers see without field expansion.
fn emit_configuration_refusals(refusals: &[superloop_lint::Refusal]) {
    for (file, message, repair) in refusals
        .iter()
        .flat_map(superloop_lint::Refusal::diagnostics)
    {
        tracing::error!(
            file = file.as_deref(),
            kind = "the declared configuration is not a snapshot",
            refusal = %message,
            repair = %serde_json::json!(repair),
            "{message}"
        );
    }
}

fn refuse_write_pair() -> ExitCode {
    policy::mark_refusal(FailureClass::Usage);
    let mut record = output::ControlPlaneRecord::usage_error(COMMAND, "argument_conflict");
    record.message = "Incomplete checker output pair. Supply both --write-report and --write-stamp or omit both.".into();
    let _ignored = policy::emit_control_plane_record(&record);
    output::ExitClass::Usage.exit_code()
}

/// Publish a completed verdict. Build reports omit measured wall time so an
/// unchanged input yields unchanged report bytes on the next invocation.
fn finish_judgment<T: Serialize>(
    report: &T,
    clean: bool,
    output: &checker_output::CheckOutputArgs,
    debug: bool,
) -> ExitCode {
    let span = superloop_lint::observation_span!("publication.result");
    let _guard = span.clone().entered();
    let result = finish_judgment_unobserved(report, clean, output, debug);
    if let Some(class) = result.refusal {
        superloop_lint::observation::refuse(&span, class);
    }
    result.code
}

fn finish_judgment_unobserved<T: Serialize>(
    report: &T,
    clean: bool,
    output: &checker_output::CheckOutputArgs,
    debug: bool,
) -> checker_output::CheckCommandResult {
    if output.report.is_none() {
        return checker_output::run_check_command(
            COMMAND,
            debug,
            tracing::Level::INFO,
            output,
            || Ok::<_, std::convert::Infallible>(checker_output::CheckOutcome { report, clean }),
        );
    }
    let mut value = match serde_json::to_value(report) {
        Ok(value) => value,
        Err(error) => {
            tracing::error!(error = %error, "failed to serialize check report");
            policy::mark_refusal(FailureClass::Publication);
            return checker_output::CheckCommandResult {
                code: output::ExitClass::Failure.exit_code(),
                refusal: Some(FailureClass::Publication),
            };
        }
    };
    if output.report.is_some()
        && let Some(object) = value.as_object_mut()
    {
        object.remove("elapsed_micros");
    }
    checker_output::run_check_command(COMMAND, debug, tracing::Level::INFO, output, || {
        Ok::<_, std::convert::Infallible>(checker_output::CheckOutcome {
            report: value,
            clean,
        })
    })
}

/// Refuse a writing mode whose declared configuration disagrees with the tree.
///
/// This is stricter than the exit codes alone require, and deliberately so: a
/// partition with an unaccounted file, or a pair whose prerequisite is missing,
/// means the command does not know whose the file is or what the verdict rests
/// on, and a writer that proceeded would record a conclusion drawn from a
/// question the corpus had not answered.
///
fn refuse_incoherent_write(plan: WriteGuardPlan<'_>, write: bool) -> Result<(), ExitCode> {
    if !write {
        return Ok(());
    }

    let (_counts, findings) = verify_write_guard(plan);

    if findings.is_empty() {
        return Ok(());
    }

    let mut seen = std::collections::BTreeSet::new();
    for finding in findings {
        let message = superloop_lint::ReportedFinding::from(finding).message;
        if seen.insert(message.clone()) {
            tracing::error!(finding = %message, "{message}");
        }
    }

    policy::mark_refusal(FailureClass::Admission);

    Err(output::ExitClass::Failure.exit_code())
}

#[cfg(test)]
#[path = "../../tests/support/identity.rs"]
mod image_fixture;

#[cfg(test)]
mod identity_tests {
    /// CLI exit mapping is limited to the four established statuses.
    /// ´claim:observation:selected-exit-codes-stay-stable´
    /// ´test:unit:selected-exit-codes-match-the-command-contract´
    #[test]
    fn selected_exit_codes_match_the_command_contract() {
        for value in [0, 1, 2, 3] {
            assert_eq!(
                super::selected_exit_code(std::process::ExitCode::from(value)),
                value
            );
        }
    }

    /// Help and version parse to successful control records.
    ///
    /// # Panics
    /// Panics only if clap changes the declared command contract.
    /// ´claim:observation:terminal-control-paths-stay-stable´
    /// ´test:unit:terminal-help-and-version-keep-their-contracts´
    #[test]
    fn terminal_help_and_version_keep_their_contracts() {
        let Err(help) = super::output::parse_args_from::<super::Args, _, _>([
            "superloop-lint",
            "check",
            "--help",
        ]) else {
            panic!("help was admitted");
        };
        let record = serde_json::to_value(help.record)
            .expect("help JSON")
            .to_string();
        for phrase in [
            "--root DIR",
            "outside the checkout",
            "owners.toml",
            "python3",
            "First check",
        ] {
            assert!(record.contains(phrase), "{record}");
        }
        for (argument, kind) in [
            ("--help", super::output::ControlPlaneRecordKind::Help),
            ("-V", super::output::ControlPlaneRecordKind::Version),
        ] {
            let result =
                super::output::parse_args_from::<super::Args, _, _>(["superloop-lint", argument]);
            let Err(exit) = result else {
                panic!("control argument was admitted");
            };
            assert_eq!(exit.record.kind, kind);
            assert_eq!(exit.exit, super::output::ExitClass::Success);
        }
    }

    /// Secondary stderr delivery does not change the selected semantic exit.
    ///
    /// # Panics
    /// Panics only if the selected exit changes.
    /// Witnesses (´[TOOLS-inv:output:observation-never-judges]´).
    /// ´claim:observation:delivery-error-keeps-selected-exit´
    /// ´test:unit:failed-observation-delivery-keeps-the-selected-exit´
    #[test]
    fn failed_observation_delivery_keeps_the_selected_exit() {
        let observation = super::observation::record_operation(
            superloop_lint::observation_profile("check"),
            super::observation::Entry::LibraryRoot,
            |_| (),
        )
        .observation;
        let code = std::process::ExitCode::from(3);
        let retained = super::finish_observation("check", code, observation, |_| {
            Err(std::io::Error::from(std::io::ErrorKind::BrokenPipe))
        });
        assert_eq!(retained, code);
    }
    /// Panic records retain the process identity without exposing a panic payload.
    ///
    /// # Panics
    /// Panics only in the isolated child or when the tested publication violates its contract.
    ///
    /// ´claim:identity:panic-records-keep-identity´
    /// ´test:unit:panic-records-keep-identity´
    #[test]
    fn panic_records_keep_identity() {
        const CHILD: &str = "SUPERLOOP_IDENTITY_TEST_CHILD";
        if std::env::var_os(CHILD).is_some() {
            let identity = super::build_identity();
            let _policy_registered = super::policy::register_build_identity(identity);
            super::policy::install_json_panic_hook(super::COMMAND);
            panic!("private fixture payload");
        }
        let kind = "panic";
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "identity_tests::panic_records_keep_identity"])
            .env(CHILD, kind)
            .output()
            .unwrap();
        let record: serde_json::Value = serde_json::from_slice(&output.stderr).unwrap();
        assert_eq!(record["kind"], kind);
        assert_eq!(record["identity"]["repository"], "superloop-lint");
        let executable = std::env::current_exe().unwrap();
        let digest = super::image_fixture::binary_digest(&executable);
        super::image_fixture::assert_image(&record["identity"], digest.as_deref());
        assert!(record["fields"].get("payload").is_none());
        assert!(record["fields"].get("location").is_none());
    }

    /// A missing running-image handle is a named absence, never an execution prerequisite.
    ///
    /// # Panics
    /// Panics only if the fixture cannot be created or absence is misclassified.
    ///
    /// ´claim:identity:unavailable-running-image-is-named-without-refusing´
    /// ´test:unit:unavailable-running-image-is-named-without-refusing´
    #[test]
    fn unavailable_running_image_is_named_without_refusing() {
        assert_eq!(
            super::running_image_digest(None),
            (None, Some("no-running-image-handle".to_owned()))
        );
        let directory = tempfile::tempdir().unwrap();
        assert_eq!(
            super::running_image_digest(Some(&directory.path().join("absent"))),
            (None, Some("no-running-image-handle".to_owned()))
        );
    }
}
