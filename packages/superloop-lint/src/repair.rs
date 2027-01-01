// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Advice attached at the reporting boundary, after attribution and tolerance.

use serde::Serialize;
use std::path::Path;

use crate::finding::Finding;
use crate::snapshot::{Pair, Snapshot};

/// What following a report entails. Argument arrays include the executable.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Repair {
    /// No action is requested.
    None,
    /// An author must decide or edit before any optional follow-up.
    Edit {
        /// Omitted when the diagnosis already contains the edit.
        #[serde(skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        /// Optional write after review.
        #[serde(skip_serializing_if = "Option::is_none")]
        argv: Option<Vec<String>>,
        /// Read-only preview of a supported sweep.
        #[serde(skip_serializing_if = "Option::is_none")]
        preview_argv: Option<Vec<String>>,
    },
    /// A writer can make the correction.
    Command {
        /// What the writer repairs.
        text: String,
        /// Words to execute from the original working directory.
        argv: Vec<String>,
    },
    /// Accept reviewed growth for an entire pair.
    Accept {
        /// What requires review.
        text: String,
        /// Scoped append invocation.
        argv: Vec<String>,
    },
}

#[derive(Clone, Copy)]
pub enum Action<'a> {
    Fix(&'static str),
    Project,
    Assemble,
    Lower(&'a Pair),
    Append(&'a Pair),
}

pub struct Invocation<'a> {
    pub root: &'a Path,
    pub snapshot: &'a Snapshot,
}

impl Invocation<'_> {
    pub fn words(&self, action: &Action<'_>, write: bool) -> Option<Vec<String>> {
        let subcommand = match action {
            Action::Fix(_) => "fix",
            Action::Project => "project",
            Action::Assemble => "assemble",
            Action::Lower(_) | Action::Append(_) => "burn",
        };
        let mut words = vec![env!("CARGO_PKG_NAME").to_owned(), subcommand.to_owned()];
        let mut path = |option: &str, value: &Path| -> Option<()> {
            let value = value.to_str()?;
            if value.starts_with('-') {
                words.push(format!("{option}={value}"));
            } else {
                words.extend([option.into(), value.into()]);
            }
            Some(())
        };
        if self.root.as_os_str() != "." && !self.root.as_os_str().is_empty() {
            path("--root", self.root)?;
        }
        if self.snapshot.public_pack() {
            if let Some(input) = self.snapshot.burn_input() {
                path("--burn-input", input)?;
            }
            words.push("--public-pack".into());
        }
        match action {
            Action::Fix(profile) => words.extend(["--profile".into(), (*profile).into()]),
            Action::Lower(pair) | Action::Append(pair) => {
                if self.snapshot.public_pack()
                    || self.snapshot.lists().keys().any(|other| {
                        other != *pair && other.owner == pair.owner && other.policy == pair.policy
                    })
                {
                    return None;
                }
                let mode = if matches!(action, Action::Append(_)) {
                    "--append"
                } else {
                    "--write"
                };
                words.extend([
                    mode.into(),
                    "--owner".into(),
                    pair.owner.clone(),
                    "--policy".into(),
                    pair.policy.clone(),
                ]);
                return Some(words);
            }
            Action::Project | Action::Assemble => {}
        }
        if write {
            words.push("--write".into());
        }
        Some(words)
    }
}

pub fn missing_input(path: &str, sparse: bool) -> String {
    let name = crate::pattern::BytePath::decode(path)
        .ok()
        .and_then(|key| crate::pattern::native_path(&key))
        .and_then(|native| native.into_os_string().into_string().ok());
    let Some(name) = name else {
        return "Restore this file in the checkout. Its count is unknown.".to_owned();
    };
    if sparse {
        let clear = shell(&[
            "git".into(),
            "update-index".into(),
            "--no-skip-worktree".into(),
            "--".into(),
            name.clone(),
        ]);
        let restore = shell(&["git".into(), "restore".into(), "--".into(), name]);
        format!(
            "this tracked file is not in your checkout. Run git sparse-checkout disable. If you marked it by hand, run {clear} and then {restore}."
        )
    } else {
        let command = shell(&["git".into(), "rm".into(), "--".into(), name]);
        format!("Restore the file or stage its deletion with {command}.")
    }
}

pub fn missing_parts(name: String) -> String {
    let command = shell(&["git".into(), "rm".into(), "-r".into(), "--".into(), name]);
    format!(
        "The folder is missing but the index lists assembly parts here. Restore it, include it in the sparse checkout or stage its deletion with {command}. Assembly could not be verified."
    )
}

fn shell(words: &[String]) -> String {
    words
        .iter()
        .enumerate()
        .map(|(index, word)| {
            let root = index > 0 && words[index - 1] == "--root";
            if let Some(value) = word.strip_prefix("--root=") {
                return format!("--root={}", Repair::quote_argument(value, cfg!(windows)));
            }
            if cfg!(windows) || root {
                Repair::quote_argument(word, cfg!(windows))
            } else if !word.is_empty()
                && word
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || b"_./:-".contains(&byte))
            {
                word.clone()
            } else {
                Repair::quote_argument(word, false)
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

impl Repair {
    /// Render a path for a printed repair, leaving the argument vector intact.
    #[must_use]
    pub fn quote_argument(word: &str, windows: bool) -> String {
        if !windows {
            return format!("'{}'", word.replace('\'', "'\\''"));
        }
        if !word.is_empty()
            && word
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"_./:-\\".contains(&byte))
        {
            return word.to_owned();
        }
        // A Windows argument parser consumes half the backslashes before the final quote.
        let tail = word.trim_end_matches('\\').len();
        format!("\"{word}{}\"", &word[tail..])
    }

    pub(crate) const fn embedded() -> Self {
        Self::Edit {
            text: None,
            argv: None,
            preview_argv: None,
        }
    }

    pub(crate) fn edit(text: impl Into<String>) -> Self {
        Self::Edit {
            text: Some(text.into()),
            argv: None,
            preview_argv: None,
        }
    }

    pub(crate) fn action(
        text: String,
        invocation: Option<&Invocation<'_>>,
        action: Action<'_>,
        review: bool,
    ) -> Self {
        let text = match action {
            Action::Project => {
                format!("{text} This also updates the other generated indexes, matrices and pins.")
            }
            Action::Fix("todo") => format!("{text} The sweep labels all unlabelled notices."),
            _ => text,
        };
        let Some(argv) = invocation.and_then(|call| call.words(&action, true)) else {
            return if matches!(action, Action::Append(_)) {
                Self::None
            } else {
                Self::edit(text)
            };
        };
        match action {
            Action::Append(_) => Self::Accept { text, argv },
            Action::Fix(profile) => Self::Edit {
                text: Some(format!(
                    "{text} For many {}, preview the sweep first.",
                    if profile == "todo" {
                        "notices"
                    } else {
                        "tests"
                    }
                )),
                argv: Some(argv),
                preview_argv: invocation.and_then(|call| call.words(&action, false)),
            },
            _ if review => Self::Edit {
                text: Some(text),
                argv: Some(argv),
                preview_argv: None,
            },
            _ => Self::Command { text, argv },
        }
    }

    pub(crate) fn render(&self, diagnosis: String) -> String {
        let (advice, command) = match self {
            Self::None => return diagnosis,
            Self::Edit {
                text,
                argv,
                preview_argv,
            } => {
                let command = argv.as_ref().map(|words| {
                    let write = shell(words);
                    preview_argv.as_ref().map_or_else(
                        || format!("After review, run {write}"),
                        |preview| {
                            format!(
                                "Preview with {} and apply supported edits with {write}",
                                shell(preview)
                            )
                        },
                    )
                });
                (text.as_deref(), command)
            }
            Self::Command { text, argv } => {
                (Some(text.as_str()), Some(format!("Run {}", shell(argv))))
            }
            Self::Accept { text, argv } => (
                Some(text.as_str()),
                Some(format!(
                    "To accept the remaining exceptions, run {}\nReview the diff for the whole pair.",
                    shell(argv)
                )),
            ),
        };
        let mut message = diagnosis;
        if let Some(text) = advice {
            if !message.ends_with(['.', '?', '!']) {
                message.push('.');
            }
            message.push(' ');
            message.push_str(text);
        }
        if let Some(command) = command {
            message.push('\n');
            message.push_str(&command);
        }
        message
    }
}

#[derive(Default)]
pub enum Projection {
    #[default]
    Automatic,
    Review,
}

impl Projection {
    pub const fn admission(review: bool) -> Self {
        if review {
            Self::Review
        } else {
            Self::Automatic
        }
    }
}

#[derive(Default)]
pub struct Context<'a> {
    pub invocation: Option<Invocation<'a>>,
    pub adoption: Option<&'a crate::adoption::Adoption>,
    pub producer: Option<&'static str>,
    pub pair: Option<&'a Pair>,
    pub test_hint: Option<&'a crate::engine::TestHint>,
    pub graph_failure: Option<&'a str>,
    pub empty: bool,
    pub writable: bool,
    pub configuration_blocked: bool,
    pub edited_target: Option<&'a str>,
    pub projection: Projection,
}

impl Context<'_> {
    pub(super) fn missing_prefix(&self, owner: &str) -> bool {
        self.adoption.is_some_and(|adoption| {
            adoption
                .prefix_of_owner(&crate::adoption::Owner::new(owner))
                .is_none()
        })
    }

    fn summary(&self) -> bool {
        matches!(
            self.producer,
            Some("profile.todos-conform" | "profile.legacy-conform")
        )
    }

    fn sweep(&self) -> Option<&Invocation<'_>> {
        self.invocation
            .as_ref()
            .filter(|_| self.writable && !self.configuration_blocked)
    }
}

impl Finding {
    #[allow(
        clippy::too_many_lines,
        clippy::match_same_arms,
        reason = "one explicit row per finding keeps the taxonomy exhaustive and reviewable"
    )]
    pub(crate) fn repair(&self, context: &Context<'_>, diagnosis: &mut String) -> Repair {
        if context.configuration_blocked
            && context.writable
            && matches!(
                self,
                Self::MissingInventoryLabel { .. }
                    | Self::WrongInventoryLabel { .. }
                    | Self::StaleTestIndex { .. }
                    | Self::StaleFolderMatrix { .. }
                    | Self::MissingConstantPin { .. }
                    | Self::WrongConstantPin { .. }
                    | Self::WrongMatrixLevel { .. }
                    | Self::DanglingGeneratedCitation { .. }
                    | Self::StaleAssembly { .. }
            )
        {
            return Repair::edit(if context.adoption.is_some() {
                "First repair the configuration findings in this report."
            } else {
                "Run check first and repair its configuration findings."
            });
        }
        match self {
            Self::RefusedDate { .. } => {
                Repair::edit("Replace the date with the event it identifies.")
            }
            Self::RefusedCommitId { .. } => Repair::edit("Cite the change by its published label."),
            Self::RefusedPath { .. } => {
                Repair::edit("Cite the label of what it holds, or name it in words.")
            }
            Self::RefusedRelativeLink { .. } => {
                Repair::edit("Cite the target’s label, or link to a full URL.")
            }
            Self::RefusedWord { location, .. } => Repair::edit(format!(
                "In {}, replace the refused word with a permitted term.",
                location.path().display()
            )),
            Self::RefusedPattern { location, .. } => Repair::edit(format!(
                "Rewrite the matched text in {} so it no longer matches this pattern.",
                location.path().display()
            )),
            Self::DataCitationBadValue { .. } => {
                Repair::edit("Use one complete citation in the selected string.")
            }
            Self::DataCitationMissingKey { key_path, .. } => {
                Repair::edit(format!("Add {key_path} to the selected table."))
            }
            Self::DataCitationEmptySelection { .. } => {
                Repair::edit("Point the selection at an existing value.")
            }
            Self::DataCitationAbsentFile { .. } => Repair::edit("Correct the selected file path."),
            Self::DataCitationIgnoredFile { .. } => {
                Repair::edit("Select a file in the participating corpus.")
            }
            Self::DataCitationOwnerMismatch { .. } => {
                Repair::edit("Move the selection to the file’s owner.")
            }
            Self::PublicSet { reason, .. } => {
                use superloop_publication_profile::SelectionProblem;
                let edit = match reason {
                    Some(SelectionProblem::NotFile) => {
                        return Repair::edit("Restore public-set.toml as a regular file.");
                    }
                    Some(SelectionProblem::Missing) => {
                        return Repair::edit(
                            "Restore this input to the checkout or correct its path in public-set.toml.",
                        );
                    }
                    Some(SelectionProblem::Unclassified) => {
                        "match this file with one include or exclude row"
                    }
                    Some(SelectionProblem::Overlap) => {
                        "narrow the include and exclude rows until exactly one matches"
                    }
                    Some(SelectionProblem::Dead) => "remove the unused row or correct its pattern",
                    Some(SelectionProblem::Excluded) => "include this source before relocating it",
                    Some(SelectionProblem::Collision) => {
                        "choose different destinations for the colliding files"
                    }
                    Some(SelectionProblem::Redundant) => {
                        "delete the redundant include or exclude row"
                    }
                    Some(SelectionProblem::Manifest) => "include the package manifest",
                    Some(SelectionProblem::Readme) => "exclude the root README.md with a reason",
                    Some(SelectionProblem::Unsafe) => {
                        return Repair::edit(
                            "Rename the file or directory and update its rules in public-set.toml. Excluding it is not enough.",
                        );
                    }
                    Some(SelectionProblem::Other) | None => return Repair::None,
                };
                Repair::edit(format!("In public-set.toml, {edit}."))
            }
            Self::UnreachedImport {
                location,
                cited_owner,
                ..
            } => Repair::edit(format!(
                "In {}, cite a reachable definition instead of importing from {cited_owner}.",
                location.path().display()
            )),
            Self::PolicyImport { .. } => Repair::embedded(),
            Self::ReachDeclarationDivergence { .. } => {
                Repair::edit("Align may_cite with direct workspace dependencies.")
            }
            Self::ReachDeclarationOmission { corpus, .. } => {
                Repair::edit(format!("Declare the missing reach rows for {corpus}."))
            }
            Self::DuplicateMint { .. } => Repair::edit(
                "If both statements say the same thing, keep one and cite it. Otherwise rename one.",
            ),
            Self::UnwarrantedReservedKind { label, .. } => Repair::edit(format!(
                "To cite it, write (`{label}`). To define a label, use another kind."
            )),
            Self::DeadUnpublishedLabel { .. } => {
                Repair::edit("Remove the unused unpublished entry.")
            }
            Self::UnresolvedCitation {
                imported,
                inactive_prose,
                label,
                location,
            } => {
                if let Some(path) = context.graph_failure {
                    *diagnosis = format!(
                        "{location}: cannot confirm the target of {label} because {path} could not be evaluated{}",
                        location.data_note()
                    );
                    Repair::edit("Repair the reported source failure and check again.")
                } else if let Some(hint) = context.test_hint {
                    match hint {
                        crate::engine::TestHint::One {
                            asset,
                            site,
                            expected,
                            citation,
                        } => {
                            use std::fmt::Write as _;
                            let _result = write!(
                                diagnosis,
                                ". {asset} at {site} carries {label} but derives {expected}"
                            );
                            Repair::edit(format!(
                                "If you mean this test, correct its label and cite {citation}."
                            ))
                        }
                        crate::engine::TestHint::Several(sites) => {
                            use std::fmt::Write as _;
                            let _result = write!(
                                diagnosis,
                                ". Several tests carry {label} at {}",
                                sites.join(", ")
                            );
                            Repair::edit(
                                "Check the intended test’s derived label before changing this citation.",
                            )
                        }
                    }
                } else if let Some((owner, _)) = imported {
                    if *inactive_prose {
                        Repair::edit(format!(
                            "Activate labels.mints-well-formed for {owner} and supply its list."
                        ))
                    } else if context
                        .invocation
                        .as_ref()
                        .is_some_and(|call| call.snapshot.normalized_imports().contains_key(owner))
                    {
                        Repair::edit(format!(
                            "Check the spelling. If it is right, refresh the registry of {owner}."
                        ))
                    } else {
                        Repair::edit("Check the spelling against the target definition.")
                    }
                } else {
                    Repair::edit("Check the spelling against the target definition.")
                }
            }
            Self::UnresolvedCitationWantingImport {
                label,
                minting_owner,
                location,
                ..
            } => {
                if !location.is_data() && context.missing_prefix(minting_owner) {
                    *diagnosis = format!(
                        "{location}: {minting_owner} mints {label} but has no registered prefix"
                    );
                    Repair::edit(format!(
                        "Register a prefix for {minting_owner}, then cite it."
                    ))
                } else {
                    Repair::embedded()
                }
            }
            Self::UnresolvedCitationBlockedImport { reason, .. } => Repair::edit(match reason {
                crate::ImportObstacle::RootMember | crate::ImportObstacle::RootLocal => {
                    "Move the shared rule to repository policy, or cite an existing shared one."
                }
                crate::ImportObstacle::Dependency => {
                    "If the dependency is intended, add its path to Cargo.toml and declare the edge in may_cite in .linter/owners.toml."
                }
                crate::ImportObstacle::Declaration => {
                    "If the dependency is intended, declare the edge in may_cite in .linter/owners.toml."
                }
            }),
            Self::UnregisteredPrefix { .. } => {
                Repair::edit("Use a prefix registered in .linter/owners.toml.")
            }
            Self::SelfQualifiedImport {
                label, location, ..
            } => {
                let plain = if location.is_data() {
                    label.to_string()
                } else if crate::plan::is_markdown(location.path()) {
                    format!("(`{label}`)")
                } else {
                    format!("(´{label}´)")
                };
                Repair::edit(format!("Replace the qualified citation with {plain}."))
            }
            Self::NonParenthesizedImport { .. } => {
                Repair::edit("Wrap the bracketed span in parentheses.")
            }
            Self::UnpairedBacktick { .. } => Repair::edit("Close the backtick run in this block."),

            Self::SourceParseFailure { .. } => Repair::edit(
                "Correct the reported error. If your compiler or interpreter accepts the file, check whether this reader supports its syntax.",
            ),
            Self::MissingInventoryLabel {
                label,
                reason,
                location,
                ..
            } => {
                if label.kind() == "todo" {
                    Repair::action(
                        format!("Add ´{label}´ after the to-do marker and before the summary."),
                        context.sweep(),
                        Action::Fix("todo"),
                        true,
                    )
                } else if matches!(
                    reason,
                    crate::finding::MissingLabelReason::LabelWithExtraText
                ) {
                    Repair::edit(format!(
                        "Keep the words and other labels. Remove any bare test span and add ´{label}´ on a new last documentation line."
                    ))
                } else if crate::python::is_python(location.path()) {
                    Repair::action(
                        format!(
                            "Put ´{label}´ alone on the last nonblank line of its docstring. If needed, make the first statement a multiline docstring."
                        ),
                        context.sweep(),
                        Action::Fix("test"),
                        true,
                    )
                } else {
                    Repair::action(
                        format!("End the test’s doc comment with this line: `/// ´{label}´`"),
                        context.sweep(),
                        Action::Fix("test"),
                        true,
                    )
                }
            }
            Self::WrongInventoryLabel {
                expected, found, ..
            } => match (expected.kind(), found.kind()) {
                ("test", "test") => Repair::action(
                    format!("Replace ´{found}´ with ´{expected}´."),
                    context.sweep(),
                    Action::Fix("test"),
                    true,
                ),
                ("test", "claim") => Repair::action(
                    format!("Add ´{expected}´ on a new last line below ´{found}´."),
                    context.sweep(),
                    Action::Fix("test"),
                    true,
                ),
                ("test", _) => Repair::edit(format!(
                    "Add ´{expected}´ on a new last line below ´{found}´."
                )),
                ("todo", "todo") => Repair::action(
                    format!("Replace ´{found}´ with ´{expected}´."),
                    context.sweep(),
                    Action::Fix("todo"),
                    true,
                ),
                ("legacy", _) => Repair::edit(format!(
                    "Replace the label on the legacy marker line with ´{expected}´."
                )),
                _ => Repair::None,
            },
            Self::CollidingDerivation {
                first_label,
                second,
                ..
            } if matches!(first_label.kind(), "todo" | "legacy") => Repair::edit(format!(
                "{} and update its label. Across files, the later path in byte order comes second.",
                crate::todo::summary_advice(second)
            )),
            Self::CollidingDerivation { .. } => {
                Repair::edit("Rename one asset so its derived label is unique.")
            }
            Self::MisplacedInventoryLabel { label, .. } => Repair::edit(format!(
                "Only the last documentation line may carry a bare test label. Delete this one, or write (´{label}´) to cite another test."
            )),
            Self::TraversalFailure { .. } | Self::UnfixableStandardPlace { .. } => Repair::None,
            Self::OrphanTodoLabel { .. } => {
                Repair::edit("Remove the stray label or restore its to-do marker.")
            }
            Self::OrphanLegacyLabel { .. } => {
                Repair::edit("Remove the stray label or restore its legacy marker.")
            }
            Self::UnderivableAssetName { .. } if context.summary() => {
                Repair::edit("Rewrite the summary so it yields a letter-led label name.")
            }
            Self::UnderivableAssetName { asset, .. } => Repair::edit(format!(
                "Rename {asset} so its derived name starts with a letter and uses lowercase letters, digits and hyphens."
            )),
            Self::UnderivablePackageName { .. } => Repair::None,
            Self::UnderivableFolderMatrix { .. } => Repair::None,
            Self::MintlessHead { .. } => Repair::edit(
                "Append a matching label to the head, as in **Rule (Title)** · `rule:area:name`.",
            ),
            Self::HeadlessMint { label, .. } => Repair::edit(format!(
                "To cite it, write (`{label}`). To show it, use double backticks. To define it, put it on its head line."
            )),
            Self::UncataloguedHead { .. } => {
                Repair::edit("Use a head listed for this kind in .linter/environments.toml.")
            }
            Self::MisclassifiedHead { base, .. } => Repair::edit(format!(
                "Choose a listed kind for {base} and update citations to the renamed label."
            )),
            Self::UnfulfilledOutlineEntry { .. } => {
                Repair::edit("Correct the head in this tracking row.")
            }
            Self::UntrackedPart { .. } => Repair::edit(
                "Add a row for each of its labelled headings or move a partial outline to a separate page.",
            ),
            Self::StaleHeadTitle { .. } => Repair::edit(
                "Update the cell, or rename the column to Title to keep your own words.",
            ),
            Self::UnclaimedHead { head, outline, .. } => {
                Repair::edit(format!("Add a tracking row for {head} in {outline}."))
            }
            Self::DoublyClaimedHead { .. } => Repair::edit("Keep one tracking row for this head."),
            Self::UnknownOutlineEntry { .. } => Repair::edit("Use an entry minted by the outline."),
            Self::UntrackableDocument { .. } => {
                Repair::edit("Point the row at a participating document.")
            }
            Self::MalformedTrackingRow { .. } => Repair::None,
            Self::ParticipatingTrackingCell { .. } => {
                Repair::edit("Use a double-backtick display for the label.")
            }
            Self::MissingAssemblyManifest { manifest, .. } => Repair::edit(format!(
                "Create {manifest} listing the parts in publication order."
            )),
            Self::MalformedManifestRow { .. } => Repair::None,
            Self::AbsentPart { .. } => Repair::edit("Correct the part name in the manifest."),
            Self::UnassembledPart { part, manifest, .. } => {
                Repair::edit(format!("Insert {part} in publication order in {manifest}."))
            }
            Self::StaleAssembly {
                target,
                parts,
                absent: false,
                ..
            } => Repair::edit(format!(
                "Move any hand edits in {target} into {parts} first. \
                 Then run assemble --write. It regenerates all stale publications."
            )),
            Self::StaleAssembly { absent: true, .. } => context.edited_target.map_or_else(
                || {
                    Repair::action(
                        "Regenerate all stale publications.".into(),
                        context.sweep(),
                        Action::Assemble,
                        false,
                    )
                },
                |other| {
                    Repair::edit(format!(
                        "Save hand edits in existing publications such as {other} in their parts \
                     first. \
                     Then run assemble --write. It regenerates all stale publications."
                    ))
                },
            ),
            Self::DraftAssemblyWrite { .. } => {
                Repair::edit("Finish the draft and review its status before publishing.")
            }
            Self::LegacySectionReference { .. } => Repair::edit("Cite the section label."),
            Self::LegacyTagReference { .. } => {
                Repair::edit("Replace the tag with a label citation.")
            }
            Self::LegacyRecordReference { .. } => Repair::edit("Cite the decision label."),
            Self::LegacyUnprefixedRecordReference { .. } => {
                Repair::edit("Cite the decision label.")
            }
            Self::BurnListGrowth { location: None, .. } => {
                Repair::edit("Remove or replace the excess occurrences.")
            }
            Self::BurnListGrowth { .. } => Repair::edit("Remove or replace the excess occurrence."),
            Self::UndeclaredBurnSurface { .. } => {
                Repair::edit("Declare the files this family checks.")
            }
            Self::StaleBurnEntry { found: None, .. } if context.pair.is_none() => Repair::edit(
                "Check the prose and code places first. If the file moved, move its row and reason.",
            ),
            Self::StaleBurnEntry { .. } => context.pair.map_or_else(
                || {
                    Repair::edit(
                        "If the file moved, move its row and reason. Otherwise lower the count.",
                    )
                },
                |pair| {
                    Repair::action(
                        "If the file moved, move its row and reason. Otherwise lower the count."
                            .into(),
                        context.invocation.as_ref(),
                        Action::Lower(pair),
                        true,
                    )
                },
            ),
            Self::UnusedAllowanceCapacity { .. } => context.pair.map_or_else(
                || Repair::edit("Remove unused capacity."),
                |pair| {
                    Repair::action(
                        "Remove unused capacity.".into(),
                        context.invocation.as_ref(),
                        Action::Lower(pair),
                        false,
                    )
                },
            ),
            Self::MissingClaimStatement { .. } => Repair::edit(
                "Start its documentation with a sentence saying what the test checks and what it expects, or cite an existing claim.",
            ),
            Self::DefectiveClaimLine { defect, .. } => Repair::edit(match defect {
                crate::claim::ClaimDefect::Misplaced => {
                    "Put the claim line immediately above the test label."
                }
                crate::claim::ClaimDefect::NotAloneOnItsLine => {
                    "Keep only the claim label on that line and move the other words above it."
                }
                crate::claim::ClaimDefect::Repeated => {
                    "Keep one claim label and remove the others."
                }
            }),
            Self::DuplicateClaimMint { .. } => {
                Repair::edit("Keep one claim mint and cite it at the second test.")
            }
            Self::UnresolvedClaimCitation { owner, .. } => {
                Repair::edit(format!("Use a claim minted by a test in {owner}."))
            }
            Self::StaleTestIndex { .. } => Repair::action(
                "Regenerate the test index.".into(),
                context.sweep(),
                Action::Project,
                matches!(context.projection, Projection::Review),
            ),
            Self::StaleFolderMatrix { .. } => Repair::action(
                "Regenerate the folder matrix.".into(),
                context.sweep(),
                Action::Project,
                matches!(context.projection, Projection::Review),
            ),
            Self::RepeatedFolderMatrix { path, .. } => {
                Repair::edit(format!("Keep a single matrix head in {path}."))
            }
            Self::WrongMatrixLevel { .. } => Repair::action(
                "Check references to the old label and update them when regenerating the matrix."
                    .into(),
                context.sweep(),
                Action::Project,
                true,
            ),
            Self::NearMiss {
                reason, location, ..
            } => {
                let change = match reason.as_str() {
                    "missing import brackets" => "Enclose the import in square brackets",
                    "surrounding whitespace" => "Trim both ends of the label",
                    "interior spacing" => "Remove the spaces inside the label",
                    "wrong casing" => "Trim the label and lowercase it",
                    "wrong casing and spacing" => "Lowercase the label and remove its spaces",
                    "stray brackets" => "Trim the label and remove its stray brackets",
                    "hyphenated kind or area" => "Remove hyphens from the kind and area only",
                    _ => return Repair::None,
                };
                Repair::edit(format!("{change} in {}.", location.path().display()))
            }
            Self::UnwarrantedCommentaryMint { .. } => Repair::embedded(),
            Self::MalformedCommentaryCitation { .. } => {
                Repair::edit("Wrap just the label span in parentheses.")
            }
            Self::DanglingGeneratedCitation { label, location }
                if context.graph_failure.is_some() =>
            {
                let path = context.graph_failure.unwrap_or_default();
                *diagnosis = format!(
                    "{location}: cannot confirm the target of {label} because {path} could not be evaluated{}",
                    location.data_note()
                );
                Repair::edit("Repair the reported source failure and check again.")
            }
            Self::DanglingGeneratedCitation { .. } => Repair::action(
                "Check the source citation before regenerating.".into(),
                context.sweep(),
                Action::Project,
                true,
            ),
            Self::BareGeneratedOccurrence { .. } => Repair::embedded(),
            Self::UnclosedCommentaryFence { .. } => {
                Repair::edit("Close the fence within this comment.")
            }
            Self::MalformedConstantIdentity { .. } => {
                Repair::edit("Move other text off the identity line.")
            }
            Self::UncataloguedPinningProgram { .. } => {
                Repair::edit("Cite a registered pinning program.")
            }
            Self::RefusedConstantValue { program, .. } => {
                Repair::edit(format!("Declare a value admitted by {program}."))
            }
            Self::MissingConstantPin { expected, .. } | Self::WrongConstantPin { expected, .. }
                if context.invocation.is_some()
                    && !context.writable
                    && context.adoption.is_none() =>
            {
                Repair::edit(format!(
                    "The pin for {expected} was not written. Put the identity alone on a /// line and run superloop-lint project --write again. If a finding says the file could not be written, repair that first."
                ))
            }
            Self::MissingConstantPin { .. } => Repair::action(
                "Regenerate the pin.".into(),
                context.sweep(),
                Action::Project,
                matches!(context.projection, Projection::Review),
            ),
            Self::WrongConstantPin { .. } => Repair::action(
                "If the value change is intended, regenerate the pin.".into(),
                context.sweep(),
                Action::Project,
                matches!(context.projection, Projection::Review),
            ),
            Self::UnwarrantedConstantPin { .. } => Repair::edit("Remove the unsupported pin."),
            Self::MissingConstantWarrant { identity, .. } => {
                Repair::edit(format!("Cite the rule that warrants {identity}."))
            }
            Self::NothingGoverned { cause, .. } => {
                if matches!(cause, crate::finding::UngovernedCause::NoActivation) {
                    *diagnosis = "No owner-policy pair is active".into();
                    Repair::edit(
                        "Declare a pair in .linter/policies.toml and its list in .linter/lists.toml.",
                    )
                } else if context.empty {
                    *diagnosis = "No files remain after selection".into();
                    Repair::edit("Check the universe and ignore rows in .linter/shape.toml.")
                } else {
                    *diagnosis = "No active owner has a file".into();
                    Repair::edit(
                        "Check the partitions in .linter/owners.toml against the selected paths.",
                    )
                }
            }
            Self::IncompleteAllowanceComparison { .. }
            | Self::OmittedLabelChecks { .. }
            | Self::InactiveProseOwner { .. } => Repair::embedded(),
            Self::UnreadTests { failed: true, .. } => {
                Repair::edit("Restore access to the source and run check again.")
            }
            Self::UnreadTests { owner, path, .. } => {
                let pair = Pair::singleton(owner, "profile.tests-conform");
                Repair::action(
                    format!(
                        "Review all findings for this owner and policy before accepting {path}."
                    ),
                    context.invocation.as_ref(),
                    Action::Append(&pair),
                    false,
                )
            }
            Self::UngovernedActivation { .. } => {
                Repair::edit("Check the owner’s inclusion rows in .linter/owners.toml.")
            }
            Self::VacuousSurface { .. } => {
                Repair::edit("Correct the surface to select participating paths.")
            }
            Self::UntrackedPath { .. } => Repair::embedded(),
            Self::MissingTrackedPath { path } => Repair::edit(missing_input(path, false)),
            Self::UnaccountedPath { path, .. } => {
                let path_hint = if crate::pattern::BytePath::decode(path)
                    .is_ok_and(|raw| raw.as_bytes().iter().any(|b| !b.is_ascii_graphic()))
                {
                    " *VCHAR does not match spaces or non-ASCII bytes. *PATHCHAR does."
                } else {
                    ""
                };
                Repair::edit(format!(
                    "Match it with one partition in .linter/owners.toml. Ignore it in .linter/shape.toml only if no check should read it.{path_hint}"
                ))
            }
            Self::MultiplyAccountedPath { .. } => {
                Repair::edit("Narrow the listed rows until exactly one matches.")
            }
            Self::MissingPolicyDependency { .. } => Repair::edit(
                "Activate the required pair in .linter/policies.toml and supply its list.",
            ),
            Self::SpdxMultiplyIncluded { .. } => {
                Repair::edit("Narrow the listed partitions to one match.")
            }
            Self::SpdxUngovernedPath { half, .. } => {
                Repair::edit(format!("Add a matching {half} partition."))
            }
            Self::SpdxUncataloguedType { half, .. } => {
                Repair::edit(format!("Exclude this path from the {half} section."))
            }
            Self::SpdxLinkedPath { .. } => Repair::edit("Exclude the link from this header check."),
            Self::SpdxIdleRow { .. } => {
                Repair::edit("Correct the pattern or remove the unused row.")
            }
            Self::SpdxMissingHeader { .. } => {
                Repair::edit("Add the required header in the file’s comment syntax.")
            }
            Self::SpdxWrongIdentifier { path, required, .. } => Repair::edit(format!(
                "Set the licence identifier in {path} to {required}."
            )),
            Self::SpdxRepeatedIdentifier { .. } => {
                Repair::edit("Keep one licence identifier header.")
            }
            Self::InterchangeMultiplyIncluded { .. } => {
                Repair::edit("Narrow the include rows to one match.")
            }
            Self::InterchangeGlossUncovered { .. } => {
                Repair::edit("Add an include row covering this path.")
            }
            Self::InterchangeLinkedPath { .. } => Repair::edit("Select the document itself."),
            Self::InterchangeIdleRow { .. } => Repair::edit("Correct or remove the unused row."),
            Self::FilePathCitation { .. } => Repair::embedded(),
            Self::FilePathGlossUncovered { .. } => {
                Repair::edit("Add an include row for this path.")
            }
            Self::FilePathGlossMultiplyIncluded { .. } => {
                Repair::edit("Narrow the include rows to one match.")
            }
            Self::FilePathIdleGlossRow { .. } => Repair::edit("Correct or remove the unused row."),
            Self::FilePathCarrier { .. } => {
                Repair::edit("Restrict the policy to supported file kinds.")
            }
            Self::InterchangeEnvelope { .. } => Repair::None,
            Self::NonTextName { encoding, .. } => {
                Repair::edit(format!("Rename the file using {encoding}."))
            }
        }
    }
}
