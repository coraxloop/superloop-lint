# Changelog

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
