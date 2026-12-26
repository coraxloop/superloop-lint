# Changelog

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
