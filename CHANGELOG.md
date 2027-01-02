# Changelog

## 0.49.0

Run `check` first. If it reports nothing new, you have nothing to do unless you use `fix --profile todo`, workspace exclusions, local path dependencies or a legacy debt list.

- Review new findings in build scripts, examples, benches and copied packages. A target named by path in a workspace package’s manifest can have any suffix. The comment, test, constant and debt readers now recognise `.RS` too.
- `fix --profile todo` now labels plain to-dos in those files even when `check` passes. Review the paths in `files` before adding `--write`. Both fix profiles list them in preview and after writing.
- If a package under `exclude` used to be checked, read `unread_tests` first. Keep its labels while you decide where the package belongs. If it has its own `.linter` folder, add an `ignore` row here.
- Stage the `Cargo.toml` of every package found by a member pattern or a path dependency. Until then the linter skips that package.
- Files under a member’s `tests/` are test code even if the path continues with `src/`. Their legacy rows become stale and `burn --write` removes them. Review the preview for growth elsewhere too.
- A Rust file that is not UTF-8 stops the check. Convert it or exclude it with `ignore`.
- If local dependencies or exclusions change your packages, review owners, direct citation permissions and the matrix preview before running `project --write`. Replace recursive patterns with explicit directories or one pattern per depth.
- Rust callers of `census` supply no workspace. It counts every selected Rust file in the declared code area as production code, including test files. If you match `Finding::UnwarrantedCommentaryMint`, allow for its new field.

If you release the linter or install it for others, you can now build the dependencies you reviewed. [Review them](docs/concepts/install-form.md#review-dependencies) and run `ci/gate.sh --locked`. Without `--locked`, the script selects versions afresh and replaces `Cargo.lock`.

## 0.48.1

You can keep your current settings and commands. Checks give the same results and reports keep the same format.

- The last line on standard error now tells you where to look when a command fails. For exit 3, read the report. For exit 1, look for earlier error messages. Your log settings can hide them. If your program compares the words of these messages, use the exit status and, for formatter refusals, `rejected[].kind` instead.
- If the Markdown writer cannot preserve a block, `fmt` now points to `CONTRIBUTING.md` for a small public example and `SECURITY.md` for a possible security fault. A build without a repository address says it declares no reporting route.
- Try [First check](packages/superloop-lint/README.md#first-check--secindexlinterfirst-check) to find and fix a broken reference. The checkout’s own citations now pass without warnings.
- If you have only the program, [try one Markdown file](packages/superloop-lint/README.md#set-up-a-project) without Git or Cargo.
- Find instructions by [task](packages/superloop-lint/docs/reference.md) and read [what the tests protect](packages/superloop-lint/docs/areas.md). The guide corrects the advice on turning on checks, reading failures and refreshing generated tables.

## 0.48.0

### What may change for you

- If one owner uses the same to-do or legacy label in several packages, `check` now shows both locations. Change one of the first six words of the summary at the second location and update its label. Locations sort by path bytes, then by position in the file. Different owners can use the same label in one package. `fix --profile todo` no longer gives two to-dos of one owner the same label. It names both locations and exits 3, even within one file.
- If a test name gives no label, its folder matrix now says how many tests it leaves out. Run `superloop-lint project --write` once and review the changed matrices.
- If you read the JSON from `check`, `legacy.files_scanned`, `constant.files_scanned`, `constant.declarations`, `constant.covered` and `constant.by_program` now count only files and items whose file owner enabled the corresponding profile. `matrix.empty` no longer counts folders whose tests are all omitted. The `coverage` block now counts every covered test and its claims, even where test or claim checks are off. Those tests can witness an intent of their own owner.
- If you call `scan_todos` from Rust, pass the file owner after the package name. The package determines the label area and the owner determines where the label must be unique. `verify_matrices` and `write_matrix` treat a matrix with an omitted-test count as stale. For those folders, use `superloop-lint check` and `superloop-lint project --write`.

## 0.47.0

### What may change for you

- You have to do something if you enabled `labels.mints-well-formed` for an owner and left any of the seven label checks off. First update the linter everywhere you check the repository. Versions 0.46.0 and earlier refuse the new key. Run `check` as shown in the [upgrade guide](packages/superloop-lint/README.md#choose-label-checks). It fails and prints the edits for the whole repository. To keep all seven checks, copy the activations and list tables. To leave checks off, copy the `omitted_label_checks` assignment. The declaration versions stay the same.
- You need do nothing if each owner has all seven checks on or leaves label checks off entirely. Owners without label checks get no reminder. Review those owners if you rely on checks in Rust comments or Python test docstrings.
- You may see fewer findings about duplicate labels, reserved kinds, citations and generated regions. The owner of the file you would edit chooses each check. Comment syntax findings now belong to `labels.mints-well-formed`. Constant pin findings count under `projection.constant-pins-current`.

## 0.46.0

### What may change for you

- If a package and a source file have different owners, you may now see missing test labels, missing claims or wrong to-do labels where the source owner enabled the check. If only the package owner enabled it, those findings go away. Preview and repair follow the same rule.
- Outline findings now appear only on pages whose owner enabled `labels.outlines-conform`. Only rows on pages with the policy on count as coverage. Even in a repository with one owner, enable it for the page with the table to keep checking the rows. `unclaimed_head` now points to the first row tracking the document and names the missing heading’s location. An allowance for the table owner can cover it.
- You may see fewer findings about legacy labels and constant warrants. To check them, enable `profile.legacy-conform` and `profile.constants-conform` for the source owner.
- Only `unclaimed_head` changes allowance owner. If `check` reports `unused_allowance_capacity`, the old row permits more than it uses. Review `burn --audit` for both owners. Run `burn --write --owner OLD --policy labels.outlines-conform` with the old owner’s name to remove the unused row. The command can still exit 3 if a heading needs a row. In `as-written`, remove the old allowance by hand. Review the finding before accepting an allowance for the table owner. The upgrade moves no allowances.
- Seven label policies still report wherever the linter reads labels, even if nobody activated them. The linter reads comments in Rust sources and Python tests for every owner. The guide lists the seven policies.

### Generated tests

`check` now reads the same tests as `project --write` for indexes and folder matrices. A matrix can include tests from files whose owners have the test check off. A test whose name gives no label, such as `parses_URL`, gets no row. `project` no longer reports it where the file’s owner has the test check off.

## 0.45.1

Nothing changes in the linter. Some of its tests assumed details of Linux: a digest of the running executable, directory names that are not UTF-8, `/dev/full` and 512-byte units for `ulimit -f`. They no longer do. With `RUST_LOG` set to `warn` or `off`, some tests also failed on Linux. Now they pass.

The release instructions now ask you to review dependency changes before building and to install only a build of the selection you reviewed.

## 0.45.0

### What may change for you

- If you enable `labels.outlines-conform` and track any of a manifest’s own listed parts on that manifest, `check` may report `untracked_part`. Add a row for each labelled heading of the omitted part or move a partial outline to a separate page.
- With the same policy active, only a column named `Head title` in a tracking table can give `stale_head_title`. Update the wording or rename the column to `Title`.
- When you build the linter, Cargo may now select dependencies that need a newer Rust than 1.100. Update Rust if the build asks for it.

## 0.44.0

### What may change for you

- `check` reports a missing Python test file once. When a folder cannot be read in `as-written`, the linter withholds unread test counts and keeps the allowances until it can compare them.
- JSON now escapes U+007F through U+009F. If you compare bytes, expect different spelling for those characters.

### New command

`superloop-lint public-set --class included --out FILE` uses Git and `public-set.toml` to write the tracked paths selected for publication. Choose `excluded` for the rest. Choose a FILE that Git does not track. Exit 0 replaces FILE, exit 1 reports a runtime failure, exit 2 reports incorrect usage and exit 3 reports findings and leaves FILE alone.

## 0.43.0

### What may change for you

- You need Rust and Cargo 1.100 or later to build the linter.
- Each fresh checkout selects compatible registry versions at least seven days old. Keep the `Cargo.lock` that Cargo writes with your build.
- The full checks now need `cargo-deny` and internet access to check sources and advisories before compilation.
- The package Meson files are gone. Use the [Cargo instructions](README.md#build-and-install-a-release).

## 0.42.0

### What may change for you

- `check` now exits 3 with `unread_tests` when an owner uses `profile.tests-conform` and has Rust tests that were not read, or files with Python test names but no Python test file that was read. Before, it said nothing. Move Rust tests under `src/` or `tests/` in a package of the root `Cargo.toml`, or add their package to its members. For a workspace in a subfolder, a `.linter` folder beside its `Cargo.toml` checks that folder only. Python tests are read from `test_*.py` under `ci/` and `tests/`. To accept what remains, first review all findings of that owner and policy. `superloop-lint burn --append --owner OWNER --policy profile.tests-conform` accepts all of them that can be accepted. Restore files that cannot be read.
- `project --write` now exits 3 when a constant pin could not be written. It could exit 0 before. Put the identity alone on a `///` line and run it again.
- When two constants share an identity or a module comment shows it, each pin now goes to the constant that supplies its value.
- On Windows, printed repair commands now work in both PowerShell and `cmd.exe` for ordinary paths, including paths with spaces.

## 0.41.0

### What may change for you

- A missing, unreadable or unwritable path can now give `fmt` exit 3 with a report where it used to give 1 without one. Read `changed` for completed edits and `rejected` for failures before retrying. Other files can already have changed.
- `export` now needs permission to create a file in the output folder and replace the register. It now refuses symbolic links, pipes and devices, including `/dev/stdout`. Give it a regular file or a new name. Replacement breaks hard links and takes the folder's default access list, which can change who may read it. After an interruption, check that the export has stopped before removing a leftover `.publication-staged-*` file. An untracked copy can block writes in a tracked-exclusive checkout.
- `export` now refuses before writing if `--out` names the same file as `--write-report` or `--write-stamp`. With `--write-report` it used to replace the register with the report and exit 0.

### What gets better

- A failed replacement leaves the previous register intact. If only the report fails, the message tells you the register is complete.
- After a failed edit, `fmt`, `fix`, `project` and `assemble` check the original text and try to put it back if necessary. They tell you when to compare the file with a good copy.
- `project --write` keeps a test matrix when a tracked test is missing from a sparse checkout. Restore the source before regenerating.
- In `tracked-exclusive`, an unreadable folder gives one `traversal_failure` for the folder in place of a `missing_tracked_path` for each file. Restore access before retrying.
- In `tracked-exclusive`, an unreadable Git index is now reported alone. Files are no longer called untracked.

## 0.40.0

### What may newly fail

- With `public-set.toml`, `check` now refuses tracked names and rule patterns beginning with an ASCII letter and a colon, even on Linux. On Windows, a name like `a:b` can put a file outside the output directory. Rename the file or directory at the root and update its rules. Excluding it still leaves it in the index. Names like `notes:old` and `dir/a:b` still work.
- Even without `public-set.toml`, commands other than `fmt` exit 1 if `unpublished` in `.linter/owners.toml` or a `path_class` in the register it names starts with an ASCII letter and a colon. Rename the register and update its path, or change the class that begins that way.
- For library callers, `superloop-publication-profile` now returns `false` from `safe_path` and `None` from `classify_one` and `excluded_class` for `a:b`.

### What reads differently

- If `--write-report` or `--write-stamp` is empty, the error now names the option that needs a file name. Neither file changes on refusal.
- If both paths name the same output, the error now names the options you used, `--write-report` and `--write-stamp`.

### Replacing a report

The six shared crates move from 0.24.0 to 0.35.0. On Windows, replacing a `--write-report` file that another program has open should now work if that program allows deletion. The checker should also refuse `C:out` and the absolute path of the same file as a report and stamp pair. We have not tried either change on Windows.

## 0.39.0

### Restore missing inputs before checking or updating lists

- `check` now exits 3 when a selected file is missing, unreadable or outside a sparse checkout, even if only a licence policy reads it. Restore the file, include it in the checkout or stage its deletion. In a new project, stage your files first. An empty index also exits 3.
- If the index lists `public-set.toml` and the checkout lacks it, `check` now exits 3. Restore the manifest or stage its deletion.
- If the index lists assembly parts in a missing folder, `check` and `assemble` now exit 3 and leave the success stamp untouched. Restore the folder, include it in the sparse checkout or stage its deletion.
- A report or export that depends on a failed read exits 1 with no result. A failed comparison keeps its rows and reasons. Read the removal notices before committing a list change, especially after narrowing a surface or moving files between owners.
- `burn --write` no longer drops a row because its file is gone from disk. Restore the file, include it in the checkout or stage its deletion. Until then the pair keeps its rows and the command exits 3. In `tracked-exclusive` it refuses with exit 1.
- With `as-written`, `burn --write` no longer removes rows. It still lowers counts above zero. If a listed file is absent or counts zero, it exits 3. Review that row by hand.
- A listed file that its policy cannot read now holds the owner's list for that policy. Review the row by hand.

### Run repairs in a terminal

- Commands that write JSON directly, including `check`, `fmt`, `burn --write`, `citation-sites` and `export`, now accept terminal output. Check the last observation on standard error for the command and exit status. Redirect standard output to capture the same JSON.

### Read the JSON

- A stale entry in `check` and bare `burn` has a null `found` when the pair no longer selects the file. A removal can have `observed` set to null when the path left the selection. Check `cause` for `not_selected` or `zero` and `kept` for the recorded reason. Before replacing the list, `burn --write` sends one identified JSON notice per removal to standard error. Each notice carries `identity` and a readable `message`. If a notice fails, the list stays intact.
- The final observation ends with `message`. Consumers of standard error should accept removal notices as well as diagnostics and observations.
- In `tracked-exclusive`, a file outside a sparse checkout now has code `traversal_failure` instead of `missing_tracked_path`. A locally deleted file keeps `missing_tracked_path`. If the index still lists a missing assembly manifest or part, the finding uses one of these two codes instead of `missing_assembly_manifest` or `absent_part`.
- The record kind `tty_refusal`, the failure class `terminal` and the stage `admission.output` no longer appear.
- For library callers, `Finding::StaleBurnEntry` now has `found: Option<usize>`, and `FailureClass::Terminal` is gone.

## 0.38.0

### What may newly fail

- A path rule that refers back to itself now stops configuration with exit 1, even if it matches a prefix first. This includes cycles through other rules. Use ABNF repetition for a sequence or write out the allowed depths. Long paths and nested repetitions could previously exhaust the stack or keep a check running for minutes.
- A pipe, socket or device selected as a project file now gives a read error instead of waiting for input. Replace it with a regular file or remove it from the selection. If `burn --write` reports an incomplete owner and policy, restore the named input and retry. The affected rows and their reasons stay in the list. You can still supply a census list or an external register through process substitution.

### What reads differently

- Licence headers and generated Markdown accept CRLF. Project writers keep the original bytes of unchanged lines before and after an edit and use the file’s first line ending between them. The linter’s own checkout uses LF.
- `fmt --check` gives the first line that would change and a repair command. Read `changed[].line` and `changed[].repair.argv` in JSON when the name is valid UTF-8. An unclosed code fence at the end can put the reported line one past the end. On Windows, names discovered below a directory use `/`.
- To choose Python, set `SUPERLOOP_LINT_PYTHON` to one executable name or path. Leave it unset to try `python3`, then `python` if the first cannot start. On Windows a silent Store placeholder also leads to the second attempt. An interpreter that replies but lacks a required feature gives an error. JSON reports record the chosen runtime.

### What takes less time

- `check` prepares Rust facts with up to four workers, within the parallelism the operating system reports. Fewer than 32 Rust inputs run serially. On 28 December 2026 we ran the release binaries of 0.37.1 and this release three times each on two Linux checkouts, alternating versions. Median wall time for a check with 442 failures fell from 3.30 to 2.21 seconds. A clean check fell from 3.97 to 2.14 seconds.
- To run the tests as the gate does, use `cargo test --locked --workspace --no-fail-fast --profile gate`. A Linux comparison on 28 December 2026 ran all 1,253 tests at 0.37.1 in 13 and 14 seconds with this profile after a separate 61-second build. The default profile took 293 to 513 seconds across three runs.

### For library callers

Match `GrammarDefect::RecursiveRule` in place of `LeftRecursion`. Replace `lower_lists` and `lower_lists_with_plan` with `maintain_generated_with_plan(plan.control_write(), MaintenanceMode::Write, &[], &[])` to lower allowances across all active pairs. Inspect the returned `Control` for refusal or remaining failures. Use `rewrite_lists` to preview a rendering in memory.

When constructing `FormatChange`, supply the first differing line in `line` and the optional command in `repair`.

`write_index` and `write_matrix` return LF text, so pass the original and the returned text to `observation::destination::render` before saving to preserve the file’s line endings.

## 0.37.1

[Contributing](CONTRIBUTING.md) explains how to report a problem or offer a fix. [Security](SECURITY.md) explains what to report privately and how to send it. The linter behaves as it did in 0.37.0.

## 0.37.0

### Look back at your history

- Upgrade before running the linter on a project you don’t fully trust. In 0.36.1 and earlier, a project could make a writing command change files outside its directory, or bring outside text into a report or a published document. It needed a link or a declared path leading out of the project. If you only ran the linter on projects without either, you are unaffected. Otherwise, compare your files with a backup and reread what you published from that project.
- A project’s Git monitor setting could start a program when the linter queried Git. This concerns projects that reached you with their Git directory, for example in an archive. A clone does not carry the setting. Upgrade before checking unfamiliar projects. The linter now disables the monitor and on-demand object downloads. Before writing, `fix` disables clean and process commands and their required flag for its status query. If `fix --write` refuses a Git filter because its name contains `=`, rename that filter.
- Regenerating a stale publication could erase a correction made by hand in the published document. Look through the history of your published documents for corrections that vanished and put them into the parts. `assemble --write` rewrites every stale publication, so save such corrections first. It skips a publication with another finding.
- Sparse checkouts could lose licence, interchange and file-reference exceptions. Look for `S` in `git ls-files -t` beside paths removed from the lists. Restore lost reasons from history. Maintenance now skips an owner’s policy while one of its selected files is marked `skip-worktree` and absent. Restore the file with `git sparse-checkout disable`, or clear a mark you set yourself with `git update-index --no-skip-worktree PATH`. Review ordinary deletions before `burn --write`, which still retires their rows.
- A missing manifest under a workspace glob could make maintenance remove a member’s Rust rows. If `burn` names a tracked manifest, restore the package, recover lost rows and reasons from history and repeat the audit.
- A missing census declaration could make `burn --write` erase a family’s rows and reasons. If maintenance reports an undeclared surface, check the history of `.linter/lists.toml`, restore any lost rows and the named policy document, then run `burn --audit`. Audit, append and write now skip that family while comparing independent pairs.

### What may newly fail

- A link leading outside the project or into its Git directory is now refused where 0.36.1 followed it. For a linked document, `check` exits 3 and reports and export exit 1. Replace the link with a file or exclude its path with an ignore row in `.linter/shape.toml`. Links that stay inside the project can still be read. Project writers now refuse every link on the way to their file.
- `project`, `fix`, `assemble` and plain `burn` could succeed without reading a file when Git’s list was damaged or empty. They now report a failure. Every mode of `burn` refuses an unavailable or empty tracked list, as do reports and export. Restore the index or stage your files, then repeat the command.
- Ownership discovery could omit a package at the repository root. If your root manifest contains a package, rerun check and review its findings and exported labels. The package now participates even without a workspace table. Its sources under `src` and `tests` are read. If a deliberately broken fixture there fails the check, exclude it with an ignore row in `.linter/shape.toml`. Where packages overlap, the deepest package owns the file.
- `report`, `coverage`, `shape`, `citation-sites` and `export` could exit 0 with an incomplete answer after a file listing, read or parse failed. Check earlier results with `check` on the same revision and look for `traversal_failure`, `source_parse_failure` or `unpaired_backtick`. A clean check cannot rule out a transient read failure, so regenerate registries you rely on. These commands now exit 1 and publish nothing if a required input is unavailable, including in sparse checkouts. Except for `shape`, an unmatched backtick in governed prose can also stop publication. Graph readers require declared citation inputs. Export can still publish definitions when only citation data is missing or a commentary fence is open. Repair the input named on stderr and rerun.
- Reach discovery could lose dependencies on a second manifest read. If reach changed during a checkout, review the list diff after restoring the manifests and repeat the audit. Reach now reuses the ownership tables.
- A dependency under `target` could be invisible on every host. If a package uses a conditional normal, build or development dependency on another member, check for a new finding where the corresponding `may_cite` row is absent. Declare the intended direct edge or remove the dependency. All hosts now read the same tables, including paths inherited from `workspace.dependencies`.
- Package discovery could miss an omitted Python test. If Git tracks tests absent on disk, restore them before regenerating graph reports and exports. Check the message for the path.

### What reads differently

- `check` could report a problem without its repair or offer only an exception. Follow the edit or command in each message. If you recorded exceptions on earlier advice, run `burn --audit` and review them.
- After a commit hook refuses, `fix --write` could refuse staged work. Both sweeps now admit staged changes and unrelated untracked files. Stage tracked edits and any new files the preview would change, then review the sweep with `git diff`.
- Generated files could change together without notice. If a repair offers `project`, preview the full sweep and review affected pins, levels and citations before writing. A configuration refusal now takes precedence.
- A citation hint could point at a different test from the one you intended. Check the listed sites and change the test label and its citation together only after confirming the intended test.
- JSON now carries `repair` on reported findings and Meson census refusals and `fields.repair` on configuration refusals. Switch from comparing message strings to reading the code and repair kind. An edit without text uses the instruction in the message. Review optional writer arguments before running them. Tolerated findings ask for no change.
- Maintenance reports replaced `directions` with `repairs`. Update scripts to show edits before exceptions. Repair the findings for the named pair, run `burn --audit` and review any remaining growth before acting on `accept`.

### Smaller repairs

- A broken Rust file could make a correct `impls` pin elsewhere in the package look unnecessary. If a pin disappeared, restore it and repair the source before previewing `project`. Check, preview counts and writes wait for the package’s implementations before judging those pins. Other pin programs can proceed.

- A native directory separator other than `/` could prevent a tracked path from matching its partition. If a partition appears empty on such a host, keep `/` in declarations and repeat the check. Path conversion now uses `/` for comparisons and display.

- A blank line in a Meson declaration or exclusion list could stop a census. If a generated list contains blank lines, rerun `census` with the original inputs. Empty lines are skipped and spaces within filenames are preserved.

- Two readers could name the same TOML error twice. If their paths and causes agree, fix the file once and expect one finding.

**For library callers**

- The sweep outcome now keeps its preview destinations privately so the writer can check them against the index. Use `FixOutcome::default()` for an empty outcome. Check `touches_untracked` alongside `is_tree_dirty` when admitting a guarded sweep.
- A bare `Finding` used to mix advice into its display. Use `ReportedFinding::from(finding).message` for the combined message. Read the new `repair` field or match `Repair` and take the third element of each `Refusal::diagnostics()` tuple. Update matches on stale publications, blocked imports and publication findings to account for the new fields. Publication selections expose typed problems beside their existing strings.
- Library readers could return a partial value. Callers of report, coverage, shape and citation harvesting now receive `Result`. Propagate with `?` or handle `ReadError::Plan` and `ReadError::Reads` separately. Planned readers and citation lookups return the findings directly on failure. For export, distinguish `ExportError::Selection` from `ExportError::Reads`. Both error types implement `Display` and `Error`.
- A missing root or declaration directory used to produce five `MissingFile` refusals. An invalid export prefix was `Malformed`. Select the directory containing `.linter` with `--root`, or follow First check in the package README. For an invalid prefix, use the example in the refusal. Update exhaustive matches on `Refusal` for `MissingRoot`, `MissingDirectory` and `MalformedExportPrefix`. Use `diagnostics()` to print the correct parent file for nested refusals. `render_at` omits an unknown parent.
- Layer callers used to pass the root and a package slice to `derive_reach` and `verify_layers`. Pass `ExecutionPlan::workspace()` to reuse the manifests that established ownership.

## 0.36.1

- `project --write` could replace a README with just a test matrix and exit successfully. Look for sudden shrinkage in `git log --stat -- "*README.md"`. Restore lost prose from the preceding revision before regenerating. Only a missing README starts from scratch. A broken Rust or Python test source also holds back its folder’s matrix.
- A broken implementation file could make `project --write` erase trait constant pins elsewhere in the package. Check the trait’s history for lost pins. Only `impls` pins now wait for the other files. Repair the broken file before acting on a pin finding in that package.
- `assemble --write` could omit a section named by a malformed manifest row. Compare publication history with the intended order, repair the row and regenerate. A dangling link or a file in place of the parts directory now raises an error.
- `fix` could give two Python tests the same label after overlooking a workspace member. Check edited docstrings for duplicate names, repair the workspace and rerun the preview.
- A failed read could add a false unresolved citation or lower a count and erase a reason, even when `burn` failed. Review `git log -p -- .linter/lists.toml` for unexpected additions, reductions or deletions. Restore mistaken edits from the preceding revision, repair the input and run `burn --audit`. Maintenance skips affected comparisons and explains why. A report with failures exits 3. A refusal exits 1.
- A sparse checkout can still lose exceptions. For licence headers, interchange documents and file references, a listed path without a regular file counts as empty. Check deleted rows against the full checkout and restore lost reasons from history. Run `burn --write` only in a full checkout because it removes the row and its reason.
- A broken TOML citation source could be excused as `data_citation_bad_value`. Look for `traversal_failure` or `source_parse_failure` on a previously accepted file. Repair the file, then run `burn --write` to remove the obsolete allowance.
- `check` could silently pass unreadable files selected for file references, licence headers or interchange documents. Restore access or correct invalid text at the reported path. Unrelated repairs and publications can proceed. Check reports now retain earlier failures even if a retry succeeds. Reporting duplicate read or parse errors once can lower `failures` and `unattributed_findings`.

## 0.36.0

- Imports accept labels whose used kind shares an environment name with this corpus, including extension names. Unrelated kind and reservation differences no longer block citations. A used kind with disjoint names still refuses, naming the registry, kind and both sets; add a shared environment declaration in the importing repository or use a compatible registry.
- Quoted two-column tables with outer pipes, inline code pipes and carriage returns format without a false extra-cell refusal. A genuine extra cell still refuses.
- The `tracked-exclusive` checkout walk ignores devices and named pipes because Git cannot store them. A device replacing a tracked file is reported as `missing_tracked_path`; inspect its file type and restore the tracked file.
- Imported aliases now refuse collisions with local package names when the optional owner naming file is absent. Choose a distinct alias and update its registration and citations.
- A failed Python census or citation read now stops `check`, `export`, `report`, `coverage` and `citation-sites` publication with exit 1 and no success stamp. `check` names the path and cause on stderr; restore a working `python3` reader and retry. Burn maintenance needs `python3` when Python tests are selected; on a late read failure it skips the affected pair, publishes its result and exits 3. Plain `burn` needs no Python reader. JSON readers receive no success report from a refused command. Library callers of `report::check`, `report::check_with_plan`, `analyze` and `scan_code_citations` receive the failed citation read as a `traversal_failure` finding. The public `Refusal` enum adds `ImportedKind`, and `ImportedPackage` adds `package` and `without_naming`; exhaustive matches may need updating.
- Configuration discovery now refuses per-entry read errors with the location and cause instead of treating an unreadable entry as an absent declaration. Repair access to `.linter` and retry. Unknown member names have stable order. Library callers of configuration loading receive the refusal with its declaration path.

## 0.35.0

- `profile.claims-conform` requires an introductory test statement; an authored claim label is optional. `missing_claim_statement` replaces `missing_claim_label`. Existing statements on unlabelled tests now appear in test indexes and folder matrices with an empty Area cell. Tables change even where this policy is inactive: regenerate with `superloop-lint project --write --root ROOT` and review the diff.
- First rename `missing_claim_label` to `missing_claim_statement` in `.linter/lists.toml`; every command except `fmt` refuses the old key. Run `superloop-lint burn --write --root ROOT --owner OWNER --policy profile.claims-conform` to remove allowances for tests that already have a sentence, then `superloop-lint burn --append --root ROOT --owner OWNER --policy profile.claims-conform` to record remaining gaps. Review each diff, then regenerate checked tables with `superloop-lint project --write --root ROOT`. `burn --write` exits 3 while gaps remain, and both maintenance steps exit 3 while checked tables are stale; list edits still apply. If `check` reports `bare_generated_occurrence` in a table, a test sentence may quote a label: put it in double backticks in the test and regenerate.
- JSON check findings use `missing_claim_statement`, and the `claim` object in check JSON adds `undocumented`. `unclaimed` continues to count tests without authored labels, including tests that have statements. The `packages_closed` field still counts selected packages.
- Library callers must match `Finding::MissingClaimStatement` in place of `MissingClaimLabel`; the unused `closed_waves` re-export is removed. Configuration loading now retains pairing hints for decoded namespace defects, while unreadable and undecodable documents still defer dependent checks.

## 0.34.0

- Configuration refusals now name the file to edit relative to the selected root, or say that no single file is at fault. A nested refusal with no single file names its corpus. Command-line input paths keep the caller's spelling. Each reported defect has its own stderr JSON record with a `file` field when an address exists; quoted values in repair text remain unchanged.
- Retired import keys and grouped retired allowance rows have specific repair text. Malformed list rows and families report separately; the list decoder retains the existing singleton and family interpretations.
- Library API: `Refusal` adds `Nested`, `Register`, and `Unpaired`; changes `DuplicateNamespace`, `Envelope`, `Retired`, `Unreadable`, `MalformedText`, `MalformedPath`, `MalformedSelection`, and `UnknownOwner`; and removes the five `Unpaired*Section` variants. List shape defects are now `Declaration` refusals. `file()`, `leaves()`, `address()`, and `render_at()` expose the address and child defects. Printing `Nested` alone does not print its children: use `leaves()` and `render_at()` to report them. Exhaustive matches and struct literals must be updated.

## 0.33.0

- Retire owner-assertion import rows and fingerprint allowance rows. Both now refuse during declaration loading, including in nested corpora and maintenance modes.
- Upgrade imports: an `imports` row using `owner` now reports its `.linter/owners.toml` path and one-based row, then directs the author to replace `{ owner = "X", registry = "..." }` with `{ registry = "...", renames = { X = "X" } }`. The identity rename keeps the assertion that the registry exports X; a bare registry row silently loses that assertion. The new form also accepts version-two registries. Before converting, delete imported-owner policy activations, `non_participating` attachments and their list tables. Preserve registration, registry bytes and direct reach edges; update nested declarations and generator templates. This form has worked since 0.31.0, and the old spelling warned in 0.32.0.
- Upgrade allowances: fingerprint rows now refuse with their list locations and the instruction to delete fingerprint rows, then run `burn --append` and review the diff. A single read reports every retired row. Fingerprint rows warned in 0.32.0. Typed allowances remain available.
- Refusal diagnostics use one-based row numbers for import and typed allowance rows. A retired import also directs updates to generator templates and preservation of registration and direct `may_cite` edges.
- Library API: remove `Snapshot::advisories()`, `Finding::LegacyImportRow`, `Finding::LegacyFingerprintRow`, and `Refusal::MalformedFingerprint`. `snapshot::Allowance::subject` and `Finding::UnusedAllowanceCapacity::subject` are required typed subjects; their fingerprint fields and `control::Identity::Fingerprint` are removed. Exhaustive matches and struct literals must be updated.
- JSON maintenance responses call the unsupported typed-row anomaly `unsupported_allowance_row` instead of `unrecognized_fingerprint`. `unused_allowance_capacity` findings no longer include a `fingerprint` field.

## 0.32.0

- Imported owners in `nested` rows now refuse under either import spelling with one direct diagnostic instead of a containment diagnostic. Give the child partition a local owner and use a separate imported alias for external definitions; adjust declared reach where needed.
- A governed Rust folder whose test matrix label cannot be derived now reports `underivable_folder_matrix`, credited to `projection.test-matrices-current` and its owner. This can turn a previously passing `check`, `project`, `project --write`, or `burn` maintenance run into status 3. Rename the folder or deactivate that matrix pair for its owner.
- `check` reports non-failing `legacy_import_row` and `legacy_fingerprint_row` advisories at load, including rows in nested corpora. An advisory-only check returns 0, and advisories do not block `burn --write`. The old forms remain readable in 0.32.0 and are planned for removal in a later release.
- Remove the unreachable permissive snapshot-loader branch and unused declaration-core list context. Keep the list anomaly paths until fingerprint removal. Update documentation and this repository's own three imports to the new spelling.
- Library API: `Snapshot::advisories()` exposes loaded deprecation findings. `Finding` adds `UnderivableFolderMatrix`, `LegacyImportRow`, and `LegacyFingerprintRow`; exhaustive matches must handle them.
- Upgrade note: for an owner-assertion import, remove imported-owner policy and `non_participating` attachments with matching list tables, then replace `{ owner = "X", registry = "..." }` with `{ registry = "...", renames = { X = "X" } }`. Preserve registration and direct `may_cite` edges, and update generator templates and nested declarations. This conversion already works with 0.31.0. For every fingerprint allowance row, delete the row, run `burn --append`, and review the diff; a complete supported observation still fails as unused capacity until repaired. For an imported owner in a `nested` row, assign the child partition to a local owner and keep the import as a separate alias. For an underivable folder label, rename the folder or deactivate the matrix pair.

## 0.31.0

- Matrix freshness derives package names without prefix stripping when the optional `policy-owner-names.toml` is absent. A governed package whose name cannot derive a label owner reports `underivable_package_name`; a present owner-names document with an unusable prefix set refuses configuration, even without matrix activation.
- Activate test attestations, source test indexes, and README test matrices in this repository's own gate.
- Test index rows retain their 0.30.1 linked form. The writer leaves every absent `src/lib.rs` index absent, and new indexes follow existing module documentation after a license header.
- Restore previously published statements on 88 tests as authored claims before regenerating their index and matrix rows.
- Upgrade note: if your repository activates `projection.test-matrices-current` without an owner-names document, check may now report stale matrices that 0.30.1 skipped. A governed package whose name cannot derive an owner now fails as `underivable_package_name` even with an owner-names document; rename the package, change the prefix, or deactivate the pair. `project --write` can create READMEs in governed folders and append matrices to existing READMEs; review those files before committing. A `WrongMatrixLevel` repair can rename a matrix label, so update citations to the old label. An unusable owner-names document now refuses even without matrix activation: delete it for no stripping, use one empty text prefix entry, or repair its prefix. Existing linked test indexes need no rendering migration.

## 0.30.1

- Exclude normalized scientific-notation numerals such as `1e1000000` from `labels.refused-patterns` commit-id findings in code font and bare 40-character prose. Only a real commit id shaped as one digit `1`–`9`, one lowercase `e`, then digits becomes an accepted false negative; ids with leading zeros or a multi-digit mantissa still match. A counted `refused_commit_id` allowance row for an excluded numeral becomes unused capacity; `burn --write` removes it.

## 0.30.0

- Index Markdown and Rust reader locations and share current Rust facts across consumers. On the tools workspace, a matched 0.29.0 check used 92.67 billion instructions versus 33.14 billion for this version under Callgrind, a 64.2% reduction. Findings, positions, attribution, order, exits, stdout and generated bytes stay the same.
- Rust parse observation counters now count one actual parse, or one failed parse, per current source and package rather than one per consumer. Observation still cannot decide a result.
- Stage times can shift toward the first consumer of a source because it prepares shared facts; compare whole-command times across versions, as the command as a whole gets faster.
- One very long line still needs per-character column counting. Python reads and commentary tokenizing are not shared.

## 0.29.0

- Add opt-in `labels.refused-patterns` for selected owner Markdown prose. It recognizes configured structural classes, case-sensitive words and named ABNF patterns, including English month dates at sentence ends; email autolinks and bare wildcard globs are excluded. Typed counted allowances are maintained by `burn`.
- Preserve source-contiguous Markdown text across parser event splits for every consumer of the shared regions, including path and phrase recognition, legacy and residual checks, and the record-number census; attribute quoted segmented-owner allowance rows to their actual line.
- Expose email-autolink origin on public `Region::is_email_autolink` so a policy can distinguish an address from a relative destination without changing other destination readers.

## 0.28.1

- Count Rust parses and Markdown scans in command observations. Declare the check stages reached by `burn --audit`, `burn --append`, and `burn --write`. All observation profile tokens advance because shared counter coverage changed; consumers will see new `counter_scope`, `unmeasured`, and parse counts.
- Clarify import refusals: legacy rows retain their asserted owner, while new-form rows name effective owners or the registry path when no owner is known.
- Activate the repository's to-do, legacy, and constant profiles and constant-pin freshness policy.

## 0.28.0

- `.linter/owners.toml` accepts optional `export_prefix`, plus import rows with optional `prefix` and `renames`; its version remains `[1, 0, 0]`. Every effective imported name must be registered in `owners`. Partition, package and root-role collisions refuse for every import shape; policy activation, `non_participating` and nested-role collisions refuse for new-form aliases. Legacy `{ owner, registry }` imports retain their prior acceptance of those three rows because they can select checks or describe treatment without assigning a local partition.
- Bare `export` publishes every local owner in one `class.linter.labels` version-two registry. `export --owner` keeps selecting one owner; without a declared prefix it retains version-one bytes and report fields. Prefixed exports report sorted effective `owners`, `export_prefix`, `out` and total `labels`.
- Owner tokens now admit uppercase-letter-led segments separated by single hyphens in bracketed and `::` citations. Existing owner declarations, version-one registries and legacy import rows continue to work.
- Library users can decode and render the public version-two registry types; `Prefix::parse` accepts segmented owners. `Snapshot::imports()` is removed in favor of `Snapshot::normalized_imports()`, and `Adoption::with_imported` now takes the re-exported `NormalizedImport` type.
- Invalid legacy import rows now name the registry for an unknown owner; duplicate rows identify the conflicting import. Import refusals also identify the source owner and conflicting local role or registry.

## 0.27.1

- Family-keyed allowance pairs are unavailable to maintenance with an explanation, so append cannot write rows into a family table that cannot decode them. Empty family tables remain valid and grant no permission.
- Audit and maintenance runs that write no list bytes reuse their first burn census instead of compiling and censusing the tree again.

## 0.27.0 — breaking allowance maintenance

- Allowance rows now name a finding kind and its exact, readable subject fields with a positive `maximum`. Crossing subjects include the far owner and label; file paths and positions do not subdivide a subject. Check counts emitted findings across the owner's partition. Excess permission fails as `unused_allowance_capacity` and names `burn --write`; this failure cannot tolerate itself and does not block the write guard.
- Legacy `{ fingerprint, maximum }` rows still decode but tolerate nothing. After complete observation by a supported observer they are stale. Upgrade by reviewing one `burn --append` run to derive typed rows from current findings, then run `burn --write` to remove supported legacy and excess rows; repair subjectless findings. Unsupported allowance policies retain legacy rows with an explanation: review and remove those rows by hand. Review the generated diff because a same-subject finding in another file can use the allowance. Empty family-keyed allowance tables remain valid and grant no permission; family-keyed tables with rows are refused at decoding.
- `burn --audit` previews both directions; `burn --append` only adds or raises to current observed counts; `burn --write` only lowers or removes after complete observation. Repeatable exact `--owner` and `--policy` selectors limit writes, and incomplete pairs remain unchanged with reasons. The CLI no longer accepts a stdin request, authority batch, supplied counts or `--output` receipt. Automation must invoke the generator with selectors and review its diff.
- Maintenance publishes one JSON result on stdout with `selected_pairs`, per-target `coverage` and `reasons`, `skipped_pairs`, `state`, `equal`, `growth`, `shrink`, `stale`, separate `added`, `raised`, `lowered`, `removed` arrays, `unchanged_total`, `converged`, `applied`, `findings`, `failures`, `directions`, `families` and before/after list digests. Identity objects carry typed subject fields or path identity; changes carry previous and observed counts. The former audit/append request receipts and separate write-report shape are removed. Check findings add `unused_allowance_capacity` with root, owner, policy, typed subject or legacy fingerprint, maximum, observed count and register location. Untolerated findings with an admitted allowance pair add an append advice suffix to their check message.
- Maintenance exits 0 when no failing findings remain, 3 with them, 1 for runtime refusal and 2 for usage, including bare `burn --owner` or `--policy` without a maintenance mode. A result-publication failure can follow an already completed list write and is reported on stderr. Observation profiles for maintenance and write become `burn-maintenance-spans-v2` and `burn-write-spans-v2`; burn verify remains v1. The `burn.maintenance.request` stage is removed.
- The public library removes the old `maintain*`, `Append*`, `Audit*`, `Authority`, `Comparison`, `Operation`, `core_configuration` and `CoreConfiguration` interfaces. `UnreachedImport` and `PolicyImport` now carry `label`, `ParticipatingTrackingCell` carries `label`, and `DefectiveClaimLine` carries `labels`; these fields also appear in check JSON. `burn --write` leaves unchanged list bytes intact instead of canonicalizing them, and no longer emits the old invalid-rendered-lists refusal on that path. `burn --append` exits 3 while stale legacy rows remain for a later write.

## 0.26.0

- Amend the current owner prefixes requirement and ownership rule to state support for several crateless prose owners, declared citation edges, and the root prose restriction.
- Explain crateless citation refusals with owner declarations instead of manifest dependencies or private package premises.
- `ungoverned_activation` now emits one finding per empty owner with a `policies` JSON array instead of per-pair `policy` and optional `family` fields; `configuration.activations` retains per-pair policy, family, and count details.
- `policy_import` findings now carry a `crateless` JSON boolean.
- Malformed allowance rows now identify their owner, policy, row index, required form, and underlying decoder error. All malformed list entries now use more specific singleton and family error text; empty list tables retain their singleton validation, and family names `paths`, `allowances`, and `path_counts` remain valid.

## 0.25.0

- Commands and library captures publish schema-2 span observation records for declared work, counters, refusals and publication outcomes.
- Final `-spans-v1` profiles include reader, resolution, destination, assembly and burn coverage; maintenance refusals carry their phase-specific class.
- Compatibility: `fmt --check --write-report` build reports no longer carry nested `elapsed_micros` fields; direct formatter results retain their timing fields.
- Breaking library API for 0.25.0: `StageId`, `within_stage`, `within_result`, `enable_progress`, and the old `Operation` enum are removed. `record_operation` takes a profile; the observation layer and handle, `observation_span!`, `Profile`, and `observation_profile` are exported. `tracing-subscriber` is part of the public API, and `Control::Refused` has a public `class` field.
- Check no longer emits per-stage progress records. Its observation moves from schema 1 to schema 2 with renamed stages; every admitted command now ends stderr with one observation record.
- Diagnostics initialize before argument parsing. `--debug` reloads only the diagnostic filter and emits `diagnostic_filter_ready`; embedders can suppress observation counter logs with `superloop-lint-observation=off`.
- `output_policy::emit` now returns `Result<(), EmitError>` instead of `io::Result<()>`; `EmitError` and `audit_meson_census_classified` are new public exports.

## 0.24.1

- Markdown formatting preserves accepted inline spelling in list items beside an item that needs reflow, including bare tildes.

## 0.24.0

- Opt-in `labels.data-citations` checks declared TOML values and includes resolved sites in citation-sites export, public-cut input, and reverse lookup without minting graph edges.
- `report --cites` can now emit `from: null` for a TOML site; the public `CitationSite.from` type is `Option<Label>`. TOML locations add `key_path`, `entry`, `owner`, and `selecting_entries` fields to JSON output.

## 0.23.0

- First release from the `superloop-lint` repository. The program and its behaviour match the linter shipped in tools v0.22.0.
- Build identity names `superloop-lint` as the source repository.
- Dependencies use the published `superloop-tools-shared` v0.22.0 crates.
- The linter contracts and conformance documents live here under unchanged labels; the shared machine-output contract remains in the tools repository.
