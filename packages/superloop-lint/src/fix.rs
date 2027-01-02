// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! The fix mode: writing the derived label at every standard place.
//!
//! The mechanization requirement of ADR-T-015, The test label profile, is
//! explicit that labels are never
//! maintained by hand at scale — the fix mode performs the sweep and the check
//! enforces it thereafter. This module is that sweep.
//!
//! # What it may and may not touch
//!
//! The fix mode writes labels; it never rewrites prose. Every edit is a whole
//! line inserted, or a whole line replaced when that line was itself nothing
//! but an attestation — an acute-delimited span and nothing else, which the
//! derivation-warrant inference rule (ADR-T-014, A calculus of documentation and source labels)
//! says warrants nothing when its text differs from the derivation. Every other
//! line of every file is left byte for byte as it was, line endings included.
//! Where the standard place cannot be reached that way — a block documentation
//! comment, or a final line mixing the label with an author's words — the asset
//! is reported and left alone, because a fix mode that guesses at prose is
//! worse than one that stops.
//!
//! # Idempotence
//!
//! Running the fix mode twice changes nothing the second time: an asset already
//! carrying its derived label at the standard place is left untouched, and every
//! insertion produces exactly the line that check then accepts.
//!
//! # The dirty-tree refusal
//!
//! Staged work provides a baseline for reviewing a sweep with git diff. Keep
//! unstaged tracked edits and untracked destinations out of that diff unless
//! the caller explicitly admits them.
//!
//! # The second profile's sweep
//!
//! ADR-T-016's to-do profile puts its standard place inside a line rather than
//! above one, so its sweep rewrites the marker's own line where the test
//! profile's inserts a line above an attribute. Everything else is shared: the
//! same whole-line editor applies the edits bottom-up, the same outcome counts
//! them, the same dry run withholds the write, and the same refusal reports a
//! place no edit reaches instead of guessing at it. The two sweeps differ in
//! where the label goes and in nothing else, which is what lets one command take
//! a profile rather than two commands take one each.
//!
//! Rewriting a line is a stronger power than inserting one, so the to-do sweep
//! bounds itself twice over. It rebuilds the line from the parts its own reader
//! parsed — prefix, marker, qualifier, label, summary — so no byte before the
//! marker moves and no continuation line is read at all, and it declines any
//! line whose recorded marker is no longer there.
//!
//! That rebuilt line is also what decides whether there was anything to do: both
//! sweeps ask whether the place already reads as the writer would write it, and
//! neither settles for the label being the right one. A right label in a form the
//! writer would not emit is a repair in both profiles — a label pressed against
//! the prose above it in one, a label missing the colon after it in the other —
//! because a form nobody repairs is a form that never converges.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`inserts_a_documentation_line_where_there_is_none`] | fix | A test with no documentation at all gains a documentation line carrying its derived label, so a bare test is brought into the inventory without anybody typing the label. |
//! | [`appends_a_line_to_existing_documentation`] | fix | Documentation an author already wrote is kept in full and the label is added below it, so a sweep adds to a test's prose and never replaces it. |
//! | [`replaces_a_wrong_attestation`] | fix | A label that is not the derivation is replaced by the one the site actually derives, counted as a repair rather than an insertion. Renaming a function and running the sweep is enough to put its label right. |
//! | [`separates_a_label_from_list_documentation`] | fix | The label is separated from the prose above it by a blank documentation line, so it begins a paragraph of its own rather than being swallowed into whatever the author's last line was — a list item, for instance. |
//! | [`inserts_a_separator_before_an_unseparated_label`] | fix | cites (´claim:fix:the-label-is-separated-from-the-prose-above-it´) |
//! | [`writes_a_label_directly_below_a_claim`] | fix | A claim standing above the label takes no separator: the record fixes the two labels as one paragraph below the gloss, and a break driven between them puts the claim out of the place its reader looks in. |
//! | [`never_overwrites_a_claim_standing_last`] | fix | A claim standing on the final line is authored text the sweep writes below rather than over. Its bare form is indistinguishable from a stale derived label, and replacing it would delete a statement no derivation could recompute. |
//! | [`leaves_a_correct_label_alone`] | fix | A site already correct is left byte-for-byte alone and its file is not counted as changed, so running a sweep over a conforming tree touches nothing. |
//! | [`is_idempotent`] | fix | A sweep is idempotent: running it a second time produces the same bytes and reports the site as unchanged, so the sweep can be run freely without a first run and a second disagreeing. |
//! | [`writes_nothing_on_a_dry_run`] | fix | A dry run leaves every file exactly as it was while still counting what it would have done, so the size of a sweep can be learned before any of it is committed. |
//! | [`preserves_indentation_and_line_endings`] | fix | A written line matches the indentation of the site it joins and the line endings of the file it enters, so a sweep over a nested or carriage-return-terminated source produces no incidental diff. |
//! | [`fixes_several_tests_in_one_file`] | fix | Every site in one file is swept in a single pass, each getting the treatment its own state calls for, and the positions of the later sites are not disturbed by what the earlier ones gained. |
//! | [`refuses_a_block_documentation_comment`] | fix | A standard place the sweep cannot repair is refused and the file is left untouched, with the refusal reported. The sweep would rather hand a site back to its author than guess at rewriting it. Documentation written as one block comment is such a site. |
//! | [`refuses_a_final_line_mixing_the_label_with_words`] | fix | cites (´claim:fix:a-place-the-sweep-cannot-repair-is-refused-and-left-untouched´) |
//! | [`writes_a_notices_label_into_its_marker_line`] | fix | A notice gains its label inside its own marker line, between the marker and the summary, which is the standard place for this profile: a notice is one line, and its label goes in it rather than above it. |
//! | [`keeps_a_notices_qualifier_where_it_stood`] | fix | A qualifier attached to the marker stays exactly where its author put it, with the label written after it, so an attribution or a date is neither moved nor absorbed into the derivation. |
//! | [`leaves_a_notices_continuation_line_alone`] | fix | Only the marker's own line is rewritten: a notice continuing onto the line below keeps that line untouched, because the continuation is prose the label never reads. |
//! | [`writes_into_a_trailing_comment_without_touching_its_code`] | fix | Every byte before the marker is kept, program text included: a notice trailing a statement gains its label without the statement being reformatted or moved. |
//! | [`rewrites_a_notices_wrong_label`] | fix | cites (´claim:fix:a-wrong-label-is-replaced-by-the-derivation´) |
//! | [`leaves_a_correctly_labelled_notice_alone`] | fix | cites (´claim:fix:a-site-already-correct-is-left-untouched´) |
//! | [`repairs_a_notices_right_label_in_a_non_canonical_form`] | fix | A notice carrying the right label in a form the writer would not have written is repaired rather than kept, on the same terms as the test profile's unseparated label: the standard place is a form and not merely a name, so a missing colon after the label, or spacing loose around it, is a repair the sweep counts. Were it kept, the line would be reported unchanged for ever and the sweep would never converge on it. |
//! | [`sweeps_notices_idempotently`] | fix | cites (´claim:fix:sweeping-twice-changes-nothing-the-second-time´) |
//! | [`writes_no_notice_on_a_dry_run`] | fix | cites (´claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing´) |
//! | [`preserves_a_notices_indentation_and_line_endings`] | fix | cites (´claim:fix:a-written-line-matches-the-files-indentation-and-line-endings´) |
//! | [`sweeps_several_notices_in_one_file`] | fix | cites (´claim:fix:every-site-in-one-file-is-swept-in-one-pass´) |
//! | [`reserves_the_label_of_a_refused_notice`] | fix | A refused notice keeps its label, so the last notice cannot take it. |
//! | [`refuses_a_notice_whose_marker_has_moved`] | fix | cites (´claim:fix:a-place-the-sweep-cannot-repair-is-refused-and-left-untouched´) |
//! | [`restores_a_perturbed_notice_to_the_canonical_form`] | fix | A notice perturbed by hand is restored to exactly the bytes the sweep writes from a clean line — not merely to something the reader accepts. The canonical form is taken from the writer itself rather than typed into the test, so the guarantee cannot drift with the writer: a label that is not the derivation, a label of the wrong area, and no label at all all converge on the one form, and the restored line then stands. |

use crate::observation::destination::write_project;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::finding::Finding;
use crate::profile::{self, CoveredAsset, is_sole_attestation, line_holds_claim};
use crate::todo::{CoveredNotice, Placement, place_label};

/// What one asset's standard place needed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Repair {
    /// A documentation line must be added.
    Insert,
    /// A line that is nothing but a wrong attestation must be rewritten.
    Replace,
}

/// One whole-line edit of one file.
#[derive(Debug, Clone, PartialEq, Eq)]
struct LineEdit {
    /// The one-based line the edit applies at.
    line: usize,
    /// Whether the line is replaced, or the text inserted before it.
    replace: bool,
    /// The line's new text, without its terminator.
    text: String,
}

/// What the fix mode did.
#[derive(Debug, Clone, Default, Serialize)]
pub struct FixOutcome {
    /// How many covered assets the sweep considered.
    pub covered: usize,
    /// How many carried no label at all and gained one.
    ///
    /// For the test profile that is a documentation line added above the
    /// attribute; for the to-do profile it is a label written into the marker's
    /// own line. The count is of assets that had no attestation and now have
    /// one, which is the fact a reviewer wants in either profile.
    pub inserted: usize,
    /// How many had a wrong attestation rewritten.
    pub repaired: usize,
    /// How many already carried their label at the standard place.
    pub unchanged: usize,
    /// How many were left alone because their standard place cannot be written.
    pub refused: usize,
    /// How many files the sweep rewrote.
    pub files_changed: usize,
    #[serde(rename = "files", serialize_with = "display_destinations")]
    destinations: Vec<PathBuf>,
}

fn display_destinations<S: serde::Serializer>(
    paths: &[PathBuf],
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(paths.iter().map(|path| crate::pattern::display_path(path)))
}

/// Whether tracked work differs from the index.
///
/// # Errors
/// Returns a refusal if Git cannot establish the staged baseline.
pub fn is_tree_dirty(root: &Path) -> Result<bool, String> {
    // Status can compare working files through configured clean filters.
    // Use the bytes on disk and refuse any difference from staged bytes.
    let filters = superloop_publication_profile::git(root)
        .args([
            "config",
            "-z",
            "--name-only",
            "--get-regexp",
            r"^filter\..*\.(clean|process)$",
        ])
        .output()
        .map_err(|error| error.to_string())?;
    if !matches!(filters.status.code(), Some(0 | 1)) {
        return Err(String::from_utf8_lossy(&filters.stderr).trim().to_owned());
    }
    let mut status = superloop_publication_profile::git(root);
    for name in filters
        .stdout
        .split(|byte| *byte == 0)
        .filter(|key| !key.is_empty())
    {
        let key = std::str::from_utf8(name).map_err(|error| error.to_string())?;
        if key.contains('=') {
            return Err(
                "Git filter name contains '='. Rename the filter before applying the sweep."
                    .to_owned(),
            );
        }
        let (driver, _) = key.rsplit_once('.').ok_or("Malformed Git filter key")?;
        status.arg("-c").arg(format!("{key}="));
        status.arg("-c").arg(format!("{driver}.required=false"));
    }
    let output = status
        .args([
            "status",
            "--porcelain",
            "-z",
            "--no-renames",
            "--untracked-files=no",
            "--ignore-submodules=all",
        ])
        .output()
        .map_err(|error| format!("could not run git: {error}"))?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    Ok(output.stdout.split(|byte| *byte == 0).any(|record| {
        !record.is_empty() && (record.get(1) != Some(&b' ') || record.starts_with(b"U"))
    }))
}

impl FixOutcome {
    fn record_change(&mut self, path: PathBuf) {
        self.files_changed += 1;
        self.destinations.push(path);
    }

    /// An untracked file matters only if this preview would rewrite it.
    ///
    /// # Errors
    /// Returns a refusal when Git cannot list the index.
    pub fn touches_untracked(&self, root: &Path) -> Result<bool, String> {
        let listing = superloop_publication_profile::git(root)
            .args(["ls-files", "-z", "--cached"])
            .output()
            .map_err(|error| error.to_string())?;
        if !listing.status.success() {
            return Err(String::from_utf8_lossy(&listing.stderr).trim().to_owned());
        }
        let tracked: std::collections::BTreeSet<_> =
            listing.stdout.split(|byte| *byte == 0).collect();
        Ok(self.destinations.iter().any(|path| {
            crate::pattern::path_bytes(path).is_none_or(|name| !tracked.contains(name.as_slice()))
        }))
    }
}

fn read_original(root: &Path, path: &Path, test_profile: bool) -> std::io::Result<String> {
    use crate::observation::{Counter, add};
    let span = if test_profile {
        crate::observation_span!("fix.test.original")
    } else {
        crate::observation_span!("fix.todo.original")
    };
    let _stage = span.entered();
    add(Counter::ReadAttempts, 1);
    add(Counter::ReadOriginalAttempts, 1);
    let result = crate::observation::destination::read_text(root, path);
    match &result {
        Ok(text) => {
            add(Counter::FilesRead, 1);
            let bytes = u64::try_from(text.len()).unwrap_or(u64::MAX);
            add(Counter::BytesRead, bytes);
            add(Counter::ReadOriginalBytes, bytes);
        }
        Err(_) => add(Counter::ReadFailures, 1),
    }
    result
}

/// Write the derived label at the standard place of every covered asset.
///
/// With `dry_run` set, every edit is computed and counted but no file is
/// written, so a caller can see the sweep before consenting to it.
#[must_use]
pub fn fix_profile(
    root: &Path,
    assets: &[CoveredAsset],
    dry_run: bool,
) -> (FixOutcome, Vec<Finding>) {
    let mut outcome = FixOutcome::default();
    let mut findings = Vec::new();
    let mut by_file = BTreeMap::<PathBuf, Vec<&CoveredAsset>>::new();
    let name_counts = test_names(assets);
    for asset in assets {
        outcome.covered += 1;
        by_file
            .entry(asset.test().path().to_path_buf())
            .or_default()
            .push(asset);
    }

    for (path, file_assets) in by_file {
        let before = (outcome.inserted, outcome.repaired);
        let text = match read_original(root, &root.join(&path), true) {
            Ok(text) => text,
            Err(error) => {
                findings.push(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&path),
                    message: error.to_string(),
                });
                continue;
            }
        };

        if crate::python::is_python(&path) {
            let rewritten = {
                let _stage = crate::observation_span!("fix.test.verify").entered();
                inspected(file_assets.len());
                fix_python_file(
                    &name_counts,
                    &text,
                    &file_assets,
                    &mut outcome,
                    &mut findings,
                )
            };
            if let Some(rewritten) = rewritten {
                if dry_run {
                    outcome.record_change(path);
                    continue;
                }
                let _stage = crate::observation_span!("fix.test.mutate").entered();
                let file = root.join(&path);
                if let Err(error) = write_project(root, &file, Some(&text), &rewritten) {
                    (outcome.inserted, outcome.repaired) = before;
                    findings.push(Finding::TraversalFailure {
                        path: crate::pattern::display_path(&path),
                        message: error.to_string(),
                    });
                } else {
                    outcome.record_change(path);
                }
            }
            continue;
        }

        let mut edits = Vec::new();

        let verify = crate::observation_span!("fix.test.verify").entered();
        inspected(file_assets.len());
        for asset in file_assets {
            match plan(asset) {
                Ok(None) => outcome.unchanged += 1,
                Ok(Some((Repair::Insert, edit))) => {
                    outcome.inserted += 1;
                    edits.push(edit);
                }
                Ok(Some((Repair::Replace, edit))) => {
                    outcome.repaired += 1;
                    edits.push(edit);
                }
                Err(reason) => {
                    outcome.refused += 1;
                    findings.push(Finding::UnfixableStandardPlace {
                        owner: asset.test().package().to_owned(),
                        asset: asset.test().function().to_owned(),
                        reason,
                        location: asset.test().location().clone(),
                    });
                }
            }
        }

        if edits.is_empty() {
            continue;
        }

        if dry_run {
            outcome.record_change(path);
            continue;
        }

        drop(verify);

        let rewritten = apply(&text, &mut edits);

        let _stage = crate::observation_span!("fix.test.mutate").entered();
        if let Err(error) = write_project(root, &root.join(&path), Some(&text), &rewritten) {
            (outcome.inserted, outcome.repaired) = before;
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(&path),
                message: error.to_string(),
            });
        } else {
            outcome.record_change(path);
        }
    }

    (outcome, findings)
}

fn test_names(assets: &[CoveredAsset]) -> BTreeMap<(String, String), usize> {
    let mut counts = BTreeMap::new();
    for asset in assets {
        let test = asset.test();
        *counts
            .entry((test.owner().to_owned(), test.function().to_owned()))
            .or_default() += 1;
    }
    counts
}

fn inspected(count: usize) {
    crate::observation::add(
        crate::observation::Counter::ItemsInspected,
        u64::try_from(count).unwrap_or(u64::MAX),
    );
}

fn fix_python_file(
    name_counts: &BTreeMap<(String, String), usize>,
    text: &str,
    assets: &[&CoveredAsset],
    outcome: &mut FixOutcome,
    findings: &mut Vec<Finding>,
) -> Option<String> {
    let targets: Vec<_> = assets
        .iter()
        .map(|asset| {
            let function = asset.test();
            let colliding = name_counts
                .get(&(function.owner().to_owned(), function.function().to_owned()))
                .is_some_and(|count| *count > 1);
            (
                function.location().offset()
                    - text
                        .get(..function.location().offset())
                        .unwrap_or_default()
                        .matches("\r\n")
                        .count(),
                function.function().to_owned(),
                asset.standard_place_text(),
                colliding,
            )
        })
        .collect();
    let mut pending = None;
    let input = crate::fmt::lf_view(text);
    match crate::python::repair_source(&input, &targets) {
        Ok((rewritten, statuses)) => {
            for (asset, status) in assets.iter().zip(statuses) {
                match status {
                    crate::python::RepairStatus::Kept => outcome.unchanged += 1,
                    crate::python::RepairStatus::Inserted => outcome.inserted += 1,
                    crate::python::RepairStatus::Replaced => outcome.repaired += 1,
                    crate::python::RepairStatus::Refused(reason) => {
                        outcome.refused += 1;
                        findings.push(unfixable_python(asset, reason));
                    }
                }
            }
            if rewritten != input {
                pending = Some(rewritten);
            }
        }
        Err(reason) => {
            for asset in assets {
                outcome.refused += 1;
                findings.push(unfixable_python(
                    asset,
                    format!("{reason}; expected {}", asset.standard_place_text()),
                ));
            }
        }
    }
    pending
}

fn unfixable_python(asset: &CoveredAsset, reason: String) -> Finding {
    Finding::UnfixableStandardPlace {
        owner: asset.test().package().to_owned(),
        asset: asset.test().function().to_owned(),
        reason,
        location: asset.test().location().clone(),
    }
}

// A refused notice keeps its label, so reconsider proposals until no new refusal appears.
fn refused_notices<'a>(ordered: &[&'a CoveredNotice]) -> BTreeMap<usize, &'a CoveredNotice> {
    let mut refused = BTreeMap::new();
    loop {
        let mut held = BTreeMap::new();
        for (index, &covered) in ordered.iter().enumerate() {
            let site = covered.notice();
            if let Some(label) = site.carried()
                && (label == covered.label() || refused.contains_key(&index))
            {
                held.entry((site.owner(), label)).or_insert(covered);
            }
        }

        let before = refused.len();
        for (index, &covered) in ordered.iter().enumerate() {
            let site = covered.notice();
            if site.carried() == Some(covered.label()) || refused.contains_key(&index) {
                continue;
            }
            if let Some(first) = held.get(&(site.owner(), covered.label())) {
                refused.insert(index, *first);
            } else {
                held.insert((site.owner(), covered.label()), covered);
            }
        }
        if refused.len() == before {
            return refused;
        }
    }
}

fn group_notices<'a>(
    notices: &'a [CoveredNotice],
    outcome: &mut FixOutcome,
    findings: &mut Vec<Finding>,
) -> BTreeMap<PathBuf, Vec<&'a CoveredNotice>> {
    let mut by_file: BTreeMap<PathBuf, Vec<&CoveredNotice>> = BTreeMap::new();

    let mut ordered: Vec<_> = notices.iter().collect();
    ordered.sort_by_key(|covered| {
        let site = covered.notice();
        (site.path().as_os_str(), site.location().offset())
    });
    let refused = refused_notices(&ordered);
    for (index, notice) in ordered.into_iter().enumerate() {
        outcome.covered += 1;
        let site = notice.notice();
        if let Some(first) = refused.get(&index) {
            outcome.refused += 1;
            let location = first.notice().location();
            let label = notice.label();
            let reason = if first.label() == label {
                format!(
                    "{location} also derives {label}. {}, then run fix again.",
                    crate::todo::summary_advice(site.location())
                )
            } else {
                format!(
                    "{location} still carries {label}. Repair that notice first, then run fix again."
                )
            };
            findings.push(Finding::UnfixableStandardPlace {
                owner: site.owner().to_owned(),
                asset: site.summary().to_owned(),
                reason,
                location: site.location().clone(),
            });
            continue;
        }
        by_file
            .entry(notice.notice().path().to_path_buf())
            .or_default()
            .push(notice);
    }

    by_file
}

/// Write the derived label at the standard place of every covered notice.
///
/// The to-do half of the sweep. With `dry_run` set, every edit is computed and
/// counted but no file is written, exactly as the test profile's sweep does.
#[must_use]
pub fn fix_todos(
    root: &Path,
    notices: &[CoveredNotice],
    dry_run: bool,
) -> (FixOutcome, Vec<Finding>) {
    let mut outcome = FixOutcome::default();
    let mut findings = Vec::new();
    let by_file = group_notices(notices, &mut outcome, &mut findings);

    for (path, file_notices) in by_file {
        let before = (outcome.inserted, outcome.repaired);
        let text = match read_original(root, &root.join(&path), false) {
            Ok(text) => text,
            Err(error) => {
                findings.push(Finding::TraversalFailure {
                    path: crate::pattern::display_path(&path),
                    message: error.to_string(),
                });
                continue;
            }
        };

        let mut edits = Vec::new();

        let verify = crate::observation_span!("fix.todo.verify").entered();
        crate::observation::add(
            crate::observation::Counter::ItemsInspected,
            u64::try_from(file_notices.len()).unwrap_or(u64::MAX),
        );
        for covered in file_notices {
            let notice = covered.notice();
            let placed = place_label(
                &text,
                notice.location().offset(),
                notice.marker(),
                covered.label(),
            );

            match placed {
                Ok(Placement::Kept) => outcome.unchanged += 1,
                Ok(Placement::Written(line)) => {
                    outcome.inserted += 1;
                    edits.push(LineEdit {
                        line: notice.location().line(),
                        replace: true,
                        text: line,
                    });
                }
                Ok(Placement::Rewritten(line)) => {
                    outcome.repaired += 1;
                    edits.push(LineEdit {
                        line: notice.location().line(),
                        replace: true,
                        text: line,
                    });
                }
                Err(reason) => {
                    outcome.refused += 1;
                    findings.push(Finding::UnfixableStandardPlace {
                        owner: notice.owner().to_owned(),
                        asset: notice.summary().to_owned(),
                        reason,
                        location: notice.location().clone(),
                    });
                }
            }
        }

        if edits.is_empty() {
            continue;
        }

        if dry_run {
            outcome.record_change(path);
            continue;
        }

        drop(verify);

        let rewritten = apply(&text, &mut edits);

        let _stage = crate::observation_span!("fix.todo.mutate").entered();
        if let Err(error) = write_project(root, &root.join(&path), Some(&text), &rewritten) {
            (outcome.inserted, outcome.repaired) = before;
            findings.push(Finding::TraversalFailure {
                path: crate::pattern::display_path(&path),
                message: error.to_string(),
            });
        } else {
            outcome.record_change(path);
        }
    }

    (outcome, findings)
}

/// Decide what one asset's standard place needs, if anything.
fn plan(asset: &CoveredAsset) -> Result<Option<(Repair, LineEdit)>, String> {
    let wanted = asset.standard_place_text();
    let test = asset.test();
    let line = format!("{}/// {wanted}", test.indent());

    let Some(doc) = test.doc() else {
        return Ok(Some((
            Repair::Insert,
            LineEdit {
                line: test.attribute_line(),
                replace: false,
                text: line,
            },
        )));
    };

    if !doc.is_line_oriented() {
        return Err(
            "its documentation is a block comment, which no whole-line edit reaches".to_owned(),
        );
    }

    let final_line = doc.final_line().unwrap_or_default();

    // The label must stand as its own paragraph: directly below authored doc
    // text, Markdown can read it as a lazy continuation of a list or
    // paragraph, so a blank documentation line separates them. The embedded
    // line feed relies on the carrier being line-feed-terminated, as the
    // whole-line editor already does for inserted lines.
    //
    // A claim line above is not authored prose and takes no separator. The
    // record fixes the order as gloss, claim, derived label, with the claim
    // standing directly above the label and nothing between them
    // (ADR-T-017, The test documentation policy), which is the placement the claim
    // reader enforces. The paragraph break belongs above the claim, where the
    // gloss ends, and the labels stand together as the one paragraph they are;
    // a break driven between them writes a comment the check refuses. The
    // judgment of what a claim line is comes from the standard-place
    // predicate in the profile module rather than a copy made here
    // (´rule:lintcontracts:burn-families´).
    let separator_needed = |above: &str| !above.trim().is_empty() && !line_holds_claim(above);
    let separator_above_last = |lines: &[String]| {
        lines
            .len()
            .checked_sub(2)
            .and_then(|above| lines.get(above))
            .is_some_and(|text| separator_needed(text))
    };

    if final_line == wanted {
        let lines = doc.lines();

        if separator_above_last(lines) {
            return Ok(Some((
                Repair::Replace,
                LineEdit {
                    line: doc.last_line(),
                    replace: false,
                    text: format!("{}///", test.indent()),
                },
            )));
        }

        return Ok(None);
    }

    // A claim standing last can mean the author has written the statement
    // and no sweep has yet written the derived label
    // below it. The label goes directly under the claim, adjacent, which is
    // where the record puts it and where the reader looks for it. The claim is
    // authored text and no sweep may overwrite it — its bare form is otherwise
    // indistinguishable from a stale derived label, and the replacement below
    // would delete a statement nothing could recompute.
    if line_holds_claim(final_line) {
        return Ok(Some((
            Repair::Insert,
            LineEdit {
                line: doc.last_line() + 1,
                replace: false,
                text: line,
            },
        )));
    }

    if is_sole_attestation(final_line) {
        let lines = doc.lines();
        let replacement = if separator_above_last(lines) {
            format!("{}///\n{line}", test.indent())
        } else {
            line
        };

        return Ok(Some((
            Repair::Replace,
            LineEdit {
                line: doc.last_line(),
                replace: true,
                text: replacement,
            },
        )));
    }

    if final_line.contains(profile::ACUTE) {
        return Err("its final documentation line mixes a label with other words".to_owned());
    }

    let appended = if separator_needed(final_line) {
        format!("{}///\n{line}", test.indent())
    } else {
        line
    };

    Ok(Some((
        Repair::Insert,
        LineEdit {
            line: doc.last_line() + 1,
            replace: false,
            text: appended,
        },
    )))
}

/// Apply whole-line edits to a text, from the bottom up.
///
/// Work upwards in the LF view so later edits leave earlier line numbers valid.
fn apply(text: &str, edits: &mut [LineEdit]) -> String {
    let input = crate::fmt::lf_view(text);
    let mut lines: Vec<_> = input.split_inclusive('\n').map(str::to_owned).collect();

    edits.sort_by(|left, right| {
        right
            .line
            .cmp(&left.line)
            .then(right.replace.cmp(&left.replace))
    });

    for edit in &*edits {
        let index = edit.line.saturating_sub(1);

        if edit.replace {
            if let Some(existing) = lines.get_mut(index) {
                let ending = if existing.ends_with('\n') { "\n" } else { "" };
                *existing = format!("{}{ending}", edit.text);
            }
        } else {
            lines.insert(index.min(lines.len()), format!("{}\n", edit.text));
        }
    }

    lines.concat()
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    use super::fix_todos;
    use crate::finding::Finding;
    use crate::test_support::{notices_of, sweep_notices as sweep_todos, sweep_profile as sweep};

    /// The acute the code syntax delimits a label with.
    const ACUTE: char = '\u{b4}';

    /// A test with no documentation at all gains a documentation line carrying
    /// its derived label, so a bare test is brought into the inventory without
    /// anybody typing the label.
    ///
    /// ´claim:fix:a-test-with-no-documentation-gains-a-line-carrying-its-label´
    /// ´test:unit:inserts-a-documentation-line-where-there-is-none´
    #[test]
    fn inserts_a_documentation_line_where_there_is_none() {
        let (rewritten, outcome, findings) = sweep("#[test]\nfn covered() {}\n", false);

        assert_eq!(
            rewritten,
            "/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n"
        );
        assert_eq!(outcome.inserted, 1);
        assert_eq!(outcome.files_changed, 1);
        assert!(findings.is_empty(), "nothing is refused: {findings:?}");
    }

    /// Documentation an author already wrote is kept in full and the label is
    /// added below it, so a sweep adds to a test's prose and never replaces it.
    ///
    /// ´claim:fix:existing-documentation-is-kept-and-the-label-added-below-it´
    /// ´test:unit:appends-a-line-to-existing-documentation´
    #[test]
    fn appends_a_line_to_existing_documentation() {
        let (rewritten, outcome, _findings) =
            sweep("/// Checks it.\n#[test]\nfn covered() {}\n", false);

        assert_eq!(
            rewritten,
            "/// Checks it.\n///\n/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n"
        );
        assert_eq!(outcome.inserted, 1);
    }

    /// A label that is not the derivation is replaced by the one the site
    /// actually derives, counted as a repair rather than an insertion. Renaming
    /// a function and running the sweep is enough to put its label right.
    ///
    /// ´claim:fix:a-wrong-label-is-replaced-by-the-derivation´
    /// ´test:unit:replaces-a-wrong-attestation´
    #[test]
    fn replaces_a_wrong_attestation() {
        let (rewritten, outcome, _findings) = sweep(
            "/// Checks it.\n/// \u{b4}test:unit:old-name\u{b4}\n#[test]\nfn covered() {}\n",
            false,
        );

        assert_eq!(
            rewritten,
            "/// Checks it.\n///\n/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n"
        );
        assert_eq!(outcome.repaired, 1);
        assert_eq!(outcome.inserted, 0);
    }

    /// The label is separated from the prose above it by a blank documentation
    /// line, so it begins a paragraph of its own rather than being swallowed
    /// into whatever the author's last line was — a list item, for instance.
    ///
    /// ´claim:fix:the-label-is-separated-from-the-prose-above-it´
    /// ´test:unit:separates-a-label-from-list-documentation´
    #[test]
    fn separates_a_label_from_list_documentation() {
        let (rewritten, outcome, _findings) = sweep(
            "/// Checks:\n/// - the case\n#[test]\nfn covered() {}\n",
            false,
        );

        assert_eq!(
            rewritten,
            "/// Checks:\n/// - the case\n///\n/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n"
        );
        assert_eq!(outcome.inserted, 1);
    }

    /// A label already correct but pressed against the prose above it gains its
    /// separator, which the sweep counts as a repair: the separation is part of
    /// the standard place and not merely a matter of taste.
    ///
    /// (´claim:fix:the-label-is-separated-from-the-prose-above-it´)
    /// ´test:unit:inserts-a-separator-before-an-unseparated-label´
    #[test]
    fn inserts_a_separator_before_an_unseparated_label() {
        let (rewritten, outcome, _findings) = sweep(
            "/// Checks it.\n/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n",
            false,
        );

        assert_eq!(
            rewritten,
            "/// Checks it.\n///\n/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n"
        );
        assert_eq!(outcome.repaired, 1);
        assert_eq!(outcome.unchanged, 0);
    }

    /// A claim standing above the label takes no separator: the record fixes
    /// the two labels as one paragraph below the gloss, and a break driven
    /// between them puts the claim out of the place its reader looks in.
    ///
    /// ´claim:fix:a-claim-above-the-label-takes-no-separator´
    /// ´test:unit:writes-a-label-directly-below-a-claim´
    #[test]
    fn writes_a_label_directly_below_a_claim() {
        let (rewritten, outcome, _findings) = sweep(
            "/// Checks it.\n///\n/// \u{b4}claim:demo:it-is-checked\u{b4}\n#[test]\nfn covered() {}\n",
            false,
        );

        assert_eq!(
            rewritten,
            concat!(
                "/// Checks it.\n///\n/// \u{b4}claim:demo:it-is-checked\u{b4}\n",
                "/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n",
            )
        );
        assert_eq!(outcome.inserted, 1);
    }

    /// A claim standing on the final line is authored text the sweep writes
    /// below rather than over. Its bare form is indistinguishable from a stale
    /// derived label, and replacing it would delete a statement no derivation
    /// could recompute.
    ///
    /// ´claim:fix:a-claim-standing-last-is-written-below-and-never-over´
    /// ´test:unit:never-overwrites-a-claim-standing-last´
    #[test]
    fn never_overwrites_a_claim_standing_last() {
        let (rewritten, outcome, _findings) = sweep(
            "/// \u{b4}claim:demo:it-is-checked\u{b4}\n#[test]\nfn covered() {}\n",
            false,
        );

        assert_eq!(
            rewritten,
            concat!(
                "/// \u{b4}claim:demo:it-is-checked\u{b4}\n",
                "/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n",
            )
        );
        assert_eq!(outcome.inserted, 1);
        assert_eq!(outcome.repaired, 0);
    }

    /// A site already correct is left byte-for-byte alone and its file is not
    /// counted as changed, so running a sweep over a conforming tree touches
    /// nothing.
    ///
    /// ´claim:fix:a-site-already-correct-is-left-untouched´
    /// ´test:unit:leaves-a-correct-label-alone´
    #[test]
    fn leaves_a_correct_label_alone() {
        let text = "/// \u{b4}test:unit:covered\u{b4}\n#[test]\nfn covered() {}\n";
        let (rewritten, outcome, _findings) = sweep(text, false);

        assert_eq!(rewritten, text);
        assert_eq!(outcome.unchanged, 1);
        assert_eq!(outcome.files_changed, 0);
    }

    /// A sweep is idempotent: running it a second time produces the same bytes
    /// and reports the site as unchanged, so the sweep can be run freely
    /// without a first run and a second disagreeing.
    ///
    /// ´claim:fix:sweeping-twice-changes-nothing-the-second-time´
    /// ´test:unit:is-idempotent´
    #[test]
    fn is_idempotent() {
        let (once, _outcome, _findings) =
            sweep("/// Checks it.\n#[test]\nfn covered() {}\n", false);
        let (twice, outcome, _findings) = sweep(&once, false);

        assert_eq!(once, twice);
        assert_eq!(outcome.unchanged, 1);
        assert_eq!(outcome.inserted, 0);
    }

    /// A dry run leaves every file exactly as it was while still counting what
    /// it would have done, so the size of a sweep can be learned before any of
    /// it is committed.
    ///
    /// ´claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing´
    /// ´test:unit:writes-nothing-on-a-dry-run´
    #[test]
    fn writes_nothing_on_a_dry_run() {
        let text = "#[test]\nfn covered() {}\n";
        let (rewritten, outcome, _findings) = sweep(text, true);

        assert_eq!(rewritten, text, "a dry run leaves the file alone");
        assert_eq!(outcome.inserted, 1, "but still counts what it would do");
        assert_eq!(outcome.files_changed, 1);
    }

    /// A written line matches the indentation of the site it joins and the line
    /// endings of the file it enters, so a sweep over a nested or
    /// carriage-return-terminated source produces no incidental diff.
    ///
    /// ´claim:fix:a-written-line-matches-the-files-indentation-and-line-endings´
    /// ´test:unit:preserves-indentation-and-line-endings´
    #[test]
    fn preserves_indentation_and_line_endings() {
        let (rewritten, _outcome, _findings) = sweep(
            "mod inner {\r\n    #[test]\r\n    fn covered() {}\r\n}\r\n",
            false,
        );

        assert_eq!(
            rewritten,
            "mod inner {\r\n    /// \u{b4}test:unit:covered\u{b4}\r\n    #[test]\r\n    fn covered() {}\r\n}\r\n"
        );
        for last in ["\r\n", "\n"] {
            let input = format!("/// A note.\r\n#[test]\r\nfn covered() {{}}{last}");
            let (changed, _, _) = sweep(&input, false);
            assert!(
                changed.starts_with("/// A note.\r\n///\r\n/// "),
                "{changed:?}"
            );
            assert!(changed.ends_with(&format!("#[test]\r\nfn covered() {{}}{last}")));
        }
    }

    /// Every site in one file is swept in a single pass, each getting the
    /// treatment its own state calls for, and the positions of the later sites
    /// are not disturbed by what the earlier ones gained.
    ///
    /// ´claim:fix:every-site-in-one-file-is-swept-in-one-pass´
    /// ´test:unit:fixes-several-tests-in-one-file´
    #[test]
    fn fixes_several_tests_in_one_file() {
        let (rewritten, outcome, _findings) = sweep(
            "#[test]\nfn first() {}\n\n/// Second.\n#[test]\nfn second() {}\n",
            false,
        );

        assert_eq!(
            rewritten,
            concat!(
                "/// \u{b4}test:unit:first\u{b4}\n#[test]\nfn first() {}\n\n",
                "/// Second.\n///\n/// \u{b4}test:unit:second\u{b4}\n#[test]\nfn second() {}\n",
            )
        );
        assert_eq!(outcome.inserted, 2);
        assert_eq!(outcome.files_changed, 1);
    }

    /// A standard place the sweep cannot repair is refused and the file is left
    /// untouched, with the refusal reported. The sweep would rather hand a site
    /// back to its author than guess at rewriting it. Documentation written as
    /// one block comment is such a site.
    ///
    /// ´claim:fix:a-place-the-sweep-cannot-repair-is-refused-and-left-untouched´
    /// ´test:unit:refuses-a-block-documentation-comment´
    #[test]
    fn refuses_a_block_documentation_comment() {
        let text = "/** Checks it.\nOver two lines. */\n#[test]\nfn covered() {}\n";
        let (rewritten, outcome, findings) = sweep(text, false);

        assert_eq!(rewritten, text, "the file is untouched");
        assert_eq!(outcome.refused, 1);
        assert!(
            matches!(
                findings.as_slice(),
                [Finding::UnfixableStandardPlace { .. }]
            ),
            "expected one refusal, got {findings:?}"
        );
    }

    /// A final line mixing a label into a sentence is refused too: rewriting it
    /// would mean editing the author's words, so it is reported instead.
    ///
    /// (´claim:fix:a-place-the-sweep-cannot-repair-is-refused-and-left-untouched´)
    /// ´test:unit:refuses-a-final-line-mixing-the-label-with-words´
    #[test]
    fn refuses_a_final_line_mixing_the_label_with_words() {
        let text = "/// see \u{b4}test:unit:covered\u{b4} here\n#[test]\nfn covered() {}\n";
        let (rewritten, outcome, findings) = sweep(text, false);

        assert_eq!(rewritten, text, "the author's words are left alone");
        assert_eq!(outcome.refused, 1);
        assert!(
            matches!(
                findings.as_slice(),
                [Finding::UnfixableStandardPlace { .. }]
            ),
            "expected one refusal, got {findings:?}"
        );
    }

    /// A notice gains its label inside its own marker line, between the marker
    /// and the summary, which is the standard place for this profile: a notice
    /// is one line, and its label goes in it rather than above it.
    ///
    /// ´claim:fix:a-notice-gains-its-label-inside-its-marker-line´
    /// ´test:unit:writes-a-notices-label-into-its-marker-line´
    #[test]
    fn writes_a_notices_label_into_its_marker_line() {
        let (rewritten, outcome, findings) = sweep_todos("// TODO: read the flag\n", false);

        assert_eq!(
            rewritten,
            format!("// TODO {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\n")
        );
        assert_eq!(outcome.inserted, 1);
        assert_eq!(outcome.files_changed, 1);
        assert!(findings.is_empty(), "nothing is refused: {findings:?}");
    }

    /// A qualifier attached to the marker stays exactly where its author put
    /// it, with the label written after it, so an attribution or a date is
    /// neither moved nor absorbed into the derivation.
    ///
    /// ´claim:fix:a-notices-qualifier-stays-where-its-author-put-it´
    /// ´test:unit:keeps-a-notices-qualifier-where-it-stood´
    #[test]
    fn keeps_a_notices_qualifier_where_it_stood() {
        let (rewritten, outcome, _findings) =
            sweep_todos("// TODO(ADR-L-320 2026-05-21): read the flag\n", false);

        assert_eq!(
            rewritten,
            format!(
                "// TODO(ADR-L-320 2026-05-21) {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\n"
            ),
            "the attribution stands where its author put it, and enters no derivation"
        );
        assert_eq!(outcome.inserted, 1);
    }

    /// Only the marker's own line is rewritten: a notice continuing onto the
    /// line below keeps that line untouched, because the continuation is prose
    /// the label never reads.
    ///
    /// ´claim:fix:only-the-markers-own-line-is-rewritten´
    /// ´test:unit:leaves-a-notices-continuation-line-alone´
    #[test]
    fn leaves_a_notices_continuation_line_alone() {
        let (rewritten, outcome, _findings) = sweep_todos(
            "// TODO: read the flag\n// before deciding anything.\n",
            false,
        );

        assert_eq!(
            rewritten,
            format!(
                "// TODO {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\n// before deciding anything.\n"
            ),
            "the continuation is prose the label never reads"
        );
        assert_eq!(outcome.inserted, 1);
    }

    /// Every byte before the marker is kept, program text included: a notice
    /// trailing a statement gains its label without the statement being
    /// reformatted or moved.
    ///
    /// ´claim:fix:every-byte-before-the-marker-is-kept-code-included´
    /// ´test:unit:writes-into-a-trailing-comment-without-touching-its-code´
    #[test]
    fn writes_into_a_trailing_comment_without_touching_its_code() {
        let (rewritten, outcome, _findings) =
            sweep_todos("let count = 0; // TODO: read the flag\n", false);

        assert_eq!(
            rewritten,
            format!(
                "let count = 0; // TODO {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\n"
            ),
            "every byte before the marker is kept, code included"
        );
        assert_eq!(outcome.inserted, 1);
    }

    /// A notice carrying a label that is not its derivation has it replaced,
    /// counted as a repair, so editing a summary and sweeping puts its label
    /// right.
    ///
    /// (´claim:fix:a-wrong-label-is-replaced-by-the-derivation´)
    /// ´test:unit:rewrites-a-notices-wrong-label´
    #[test]
    fn rewrites_a_notices_wrong_label() {
        let text = format!("// TODO {ACUTE}todo:code:something-else{ACUTE}: read the flag\n");
        let (rewritten, outcome, _findings) = sweep_todos(&text, false);

        assert_eq!(
            rewritten,
            format!("// TODO {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\n")
        );
        assert_eq!(outcome.repaired, 1);
        assert_eq!(outcome.inserted, 0);
    }

    /// A notice already carrying its derived label is left exactly as it is,
    /// and its file is not counted as changed.
    ///
    /// (´claim:fix:a-site-already-correct-is-left-untouched´)
    /// ´test:unit:leaves-a-correctly-labelled-notice-alone´
    #[test]
    fn leaves_a_correctly_labelled_notice_alone() {
        let text = format!("// TODO {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\n");
        let (rewritten, outcome, _findings) = sweep_todos(&text, false);

        assert_eq!(rewritten, text);
        assert_eq!(outcome.unchanged, 1);
        assert_eq!(outcome.files_changed, 0);
    }

    /// A notice carrying the right label in a form the writer would not have
    /// written is repaired rather than kept, on the same terms as the test
    /// profile's unseparated label: the standard place is a form and not merely
    /// a name, so a missing colon after the label, or spacing loose around it,
    /// is a repair the sweep counts. Were it kept, the line would be reported
    /// unchanged for ever and the sweep would never converge on it.
    ///
    /// ´claim:fix:a-right-label-in-the-wrong-form-is-a-repair´
    /// ´test:unit:repairs-a-notices-right-label-in-a-non-canonical-form´
    #[test]
    fn repairs_a_notices_right_label_in_a_non_canonical_form() {
        let canonical = format!("// TODO {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\n");

        for source in [
            format!("// TODO {ACUTE}todo:code:read-the-flag{ACUTE} read the flag\n"),
            format!("// TODO   {ACUTE}todo:code:read-the-flag{ACUTE}   :   read the flag\n"),
        ] {
            let (rewritten, outcome, findings) = sweep_todos(&source, false);

            assert!(
                findings.is_empty(),
                "nothing is refused in {source:?}: {findings:?}"
            );
            assert_eq!(
                rewritten, canonical,
                "the sweep writes its own form over {source:?}"
            );
            assert_eq!(
                outcome.repaired, 1,
                "and counts it a repair, as the test profile does"
            );
            assert_eq!(outcome.unchanged, 0);
            assert_eq!(
                outcome.inserted, 0,
                "the label was already there to be put right"
            );
        }
    }

    /// The notice sweep is idempotent on the same terms: a second run produces
    /// the same bytes and changes no file.
    ///
    /// (´claim:fix:sweeping-twice-changes-nothing-the-second-time´)
    /// ´test:unit:sweeps-notices-idempotently´
    #[test]
    fn sweeps_notices_idempotently() {
        let (once, _outcome, _findings) = sweep_todos("// TODO(ADR-L-320): read the flag\n", false);
        let (twice, outcome, _findings) = sweep_todos(&once, false);

        assert_eq!(once, twice);
        assert_eq!(outcome.unchanged, 1);
        assert_eq!(outcome.inserted, 0);
        assert_eq!(outcome.files_changed, 0);
    }

    /// A dry run of the notice sweep leaves the file alone while still counting
    /// what it would have written.
    ///
    /// (´claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing´)
    /// ´test:unit:writes-no-notice-on-a-dry-run´
    #[test]
    fn writes_no_notice_on_a_dry_run() {
        let text = "// TODO: read the flag\n";
        let (rewritten, outcome, _findings) = sweep_todos(text, true);

        assert_eq!(rewritten, text, "a dry run leaves the file alone");
        assert_eq!(outcome.inserted, 1, "but still counts what it would do");
        assert_eq!(outcome.files_changed, 1);
    }

    /// A notice rewritten inside an indented block keeps that indentation and
    /// the file's line endings.
    ///
    /// (´claim:fix:a-written-line-matches-the-files-indentation-and-line-endings´)
    /// ´test:unit:preserves-a-notices-indentation-and-line-endings´
    #[test]
    fn preserves_a_notices_indentation_and_line_endings() {
        let (rewritten, _outcome, _findings) = sweep_todos(
            "fn wrapped() {\r\n    // TODO: read the flag\r\n}\r\n",
            false,
        );

        assert_eq!(
            rewritten,
            format!(
                "fn wrapped() {{\r\n    // TODO {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\r\n}}\r\n"
            )
        );
    }

    /// Several notices in one file are all swept in one pass, and each keeps
    /// the marker word its author chose: the spelling of the marker stands and
    /// enters no label.
    ///
    /// (´claim:fix:every-site-in-one-file-is-swept-in-one-pass´)
    /// ´test:unit:sweeps-several-notices-in-one-file´
    #[test]
    fn sweeps_several_notices_in_one_file() {
        let (rewritten, outcome, _findings) = sweep_todos(
            "// TODO: read the flag\n\n// FIXME: write the other flag\n",
            false,
        );

        assert_eq!(
            rewritten,
            format!(
                "// TODO {ACUTE}todo:code:read-the-flag{ACUTE}: read the flag\n\n\
                 // FIXME {ACUTE}todo:code:write-the-other-flag{ACUTE}: write the other flag\n"
            ),
            "the marker's own spelling stands, and enters no label"
        );
        assert_eq!(outcome.inserted, 2);
        assert_eq!(outcome.files_changed, 1);
    }

    /// A refused notice keeps its label, so the last notice cannot take it.
    ///
    /// ´claim:fix:a-refused-notice-keeps-its-label´
    /// ´test:unit:reserves-the-label-of-a-refused-notice´
    #[test]
    fn reserves_the_label_of_a_refused_notice() {
        let source = format!(
            "// TODO {ACUTE}todo:code:read-the-flag{ACUTE}: write the flag\n\
             // TODO {ACUTE}todo:code:write-the-flag{ACUTE}: write the flag\n\
             // TODO: read the flag\n"
        );
        let (written, outcome, findings) = sweep_todos(&source, false);
        assert_eq!(written, source);
        assert_eq!(outcome.refused, 2);
        assert_eq!(findings.len(), 2);
    }

    /// A notice whose marker is no longer where the census found it is refused
    /// and the file left alone, so a sweep run against a stale census cannot
    /// write a label into a line that has become something else.
    ///
    /// (´claim:fix:a-place-the-sweep-cannot-repair-is-refused-and-left-untouched´)
    /// ´test:unit:refuses-a-notice-whose-marker-has-moved´
    #[test]
    fn refuses_a_notice_whose_marker_has_moved() {
        let root = tempfile::tempdir().expect("temporary directory");
        let relative = Path::new("src/demo.rs");
        fs::create_dir_all(root.path().join("src")).expect("create");

        let censused = "// TODO: read the flag\n";
        let notices = notices_of(censused);

        fs::write(root.path().join(relative), "// the notice has gone\n").expect("write");

        let (outcome, findings) = fix_todos(root.path(), &notices, false);
        let rewritten = fs::read_to_string(root.path().join(relative)).expect("read");

        assert_eq!(
            rewritten, "// the notice has gone\n",
            "a moved marker is left alone"
        );
        assert_eq!(outcome.refused, 1);
        assert!(
            matches!(
                findings.as_slice(),
                [Finding::UnfixableStandardPlace { .. }]
            ),
            "expected one refusal, got {findings:?}"
        );
    }

    /// A notice perturbed by hand is restored to exactly the bytes the sweep
    /// writes from a clean line — not merely to something the reader accepts.
    /// The canonical form is taken from the writer itself rather than typed into
    /// the test, so the guarantee cannot drift with the writer: a label that is
    /// not the derivation, a label of the wrong area, and no label at all all
    /// converge on the one form, and the restored line then stands.
    ///
    /// ´claim:fix:a-perturbed-notice-is-restored-to-the-form-the-sweep-writes´
    /// ´test:unit:restores-a-perturbed-notice-to-the-canonical-form´
    #[test]
    fn restores_a_perturbed_notice_to_the_canonical_form() {
        let (canonical, _outcome, _findings) =
            sweep_todos("// TODO(ADR-L-320): read the flag\n", false);

        let perturbed = [
            format!("// TODO(ADR-L-320) {ACUTE}todo:code:something-else{ACUTE}: read the flag\n"),
            format!("// TODO(ADR-L-320) {ACUTE}todo:test:read-the-flag{ACUTE}: read the flag\n"),
            "// TODO(ADR-L-320): read the flag\n".to_owned(),
            format!("// TODO(ADR-L-320) {ACUTE}todo:code:read-the-flag{ACUTE} read the flag\n"),
            format!(
                "// TODO(ADR-L-320)   {ACUTE}todo:code:read-the-flag{ACUTE}   :   read the flag\n"
            ),
        ];

        for source in perturbed {
            let (repaired, outcome, findings) = sweep_todos(&source, false);

            assert!(
                findings.is_empty(),
                "nothing is refused in {source:?}: {findings:?}"
            );
            assert_eq!(outcome.refused, 0);
            assert_eq!(
                repaired, canonical,
                "the sweep restores the canonical form of {source:?}"
            );

            let (again, outcome, _findings) = sweep_todos(&repaired, false);

            assert_eq!(again, canonical, "and the restored line stands");
            assert_eq!(outcome.unchanged, 1);
        }
    }
}
