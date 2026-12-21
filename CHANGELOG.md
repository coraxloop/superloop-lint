# Changelog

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
