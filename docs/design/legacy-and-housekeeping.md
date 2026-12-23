# Legacy and housekeeping

## Decision and evidence boundary

Keep the migration features and the version-one registry reader. Deprecate the old import-row spelling before removing it. Remove unused fingerprint allowance decoding only after a warning release. Correct the imported-owner nested exception now: it promises a combination that the nested validator cannot validate. Do not equate an old name, a zero census, or a test-only implementation with dead code.

This proposal examines released 0.31.0, commit `a0daeebb7d37dc0220ce1a622c7fab8dc2b1288d`. The deployed binary on kranich reports that commit and source tree `12c0ccb9333531a36813509de57757e7be61f70a`. Four consumer snapshots completed `superloop-lint check --root ROOT` successfully. Torrust-index at `81756a98e3dec1894ff20ce25ae6868a2bb7f05b` has no `.linter/owners.toml`; its refusal is unavailable coverage, not evidence of disuse.

|Corpus|Snapshot|Legacy import rows|Other relevant declarations|
|------|--------|-----------------:|---------------------------|
|naturrhythmuszentrum|`c670371a8134ec684b318a1ed32ed01f99427bef`|1|No fingerprint allowance or path-count files|
|orchestration|`2224107cb7cd3f30c3c19ef065d5a0347ce9ee46`|1|Path counts; one nested local owner, EXAMPLES|
|peer-network-rs|`69badaa8881ecde17785311f64be5332af2611aa`|12|No fingerprint allowance or path-count files|
|tools|`8c4a045a0f9e68bb78adfaa62115145fba9df6c6`|1|Path counts|

Declaration inspection accompanies those runs: all nineteen imports (fifteen at consumer roots, one in orchestration’s nested corpus, and three in this repository) use `{ owner, registry }`; none of the four roots declares an imported owner as nested or non-participating, or uses `inclusions`. No fingerprint assignment was found in their tracked `.linter` files. A successful check alone is not branch coverage. These are input witnesses plus source reachability inspection, not instrumented coverage measurements. External Rust library callers and consumers of direct formatter JSON are not enumerated by the four CLI runs; assume they exist and retain their interfaces.

## Inventory and recommendations

The inventory groups paths by the behavior a user would lose: four product groups, six compatibility groups, and zero proven wholly unreachable groups. Test-only comparison implementations are recorded separately because tests do reach them. Counts below are physical source lines including comments and blanks, and actual test functions (excluding attribute text inside fixture strings) in the named module at the baseline. Shared-module envelopes are explicitly not deletion counts; their tests overlap multiple groups. Source paths are relative to `packages/superloop-lint/src`.

|Kind and path group|Size and tests|Corpus evidence|Recommendation|
|-------------------|--------------|---------------|--------------|
|Product: migration recognition, `legacy.rs` and token readers|1,329 lines, 19 local tests in legacy.rs|Orchestration and tools declare migration policies; recognizers also have fixture callers|Keep. Old prose is the feature's input, not an accepted old configuration dialect. Zero debt does not retire revival detection.|
|Product: marked implementation inventory, `legacy_profile.rs`|471 lines, 2 local tests|Orchestration has the implementation migration declaration; fixture coverage exercises markers|Keep. This inventories explicitly marked implementation; it is distinct from old-label recognition.|
|Product: retired reference families, `retired.rs`|338 lines, 6 local tests|Orchestration actively declares legacy.scenario-numbers, legacy.division-names, references.mark-numbered-absent and references.literal-set-absent; policy-references-scenarios.toml and policy-references-divisions.toml supply parameters|Keep. These readers serve an active consumer; removal would break its migration policies.|
|Product: directed retirement diagnostics, `snapshot.rs` inclusions handling|Field/comment block at 1965–1972 and declared_partition at 2010–2028; shared snapshot envelope 4,934 lines, 2 local tests plus surface-loading tests|No four-root inclusions input|Keep. It already refuses, naming partitions as the replacement; generic unknown-field refusal would save little and worsen migration.|
|Compatibility: legacy import spelling and local-role exceptions, `snapshot.rs`|RawImportRow at 1975–1988 and conditional branches within import loading at 3689–3835; shared snapshot envelope above; surface-loading and corpus integration witnesses|All four roots, nineteen rows across roots, the nested corpus and this repository; no imported nested row|Warn first for spelling, retain through one release, then remove owner assertion with an explicit replacement. Fix nested exception immediately as described below. Keep unrelated policy and non-participating treatment until separately migrated.|
|Compatibility: version-one registry decode/export/report, `export.rs`|1,117-line shared module, 6 local tests, including versioned shapes and report fields|All four legacy import consumers require V1; export callers are not measured by check|Keep V1. New import syntax can still read it; a spelling migration must not require coordinated producer re-export.|
|Compatibility: fingerprint allowance decoding, `surface.rs`, snapshot/control/application handling|Decoder branch 340–355: 16 lines; surface module 575 lines/3 tests; control module 2,537 lines/11 tests; dedicated control-and-lists and application witnesses|No fingerprint rows found in any four-root declaration tree; fixtures deliberately exercise stale rows|Warn first, then remove the codec and subjectless migration branches. These rows no longer tolerate findings, but incomplete observation deliberately preserves them; an immediate parser refusal would remove the maintenance escape route.|
|Compatibility: path-count codec, snapshot/surface/control/burn|Shared snapshot, surface and control envelopes above; burn-and-ratchets integration coverage|Orchestration and tools lists use path_counts; absent from the other two declaration trees|Keep. The legacy adjective is misleading: per-source counts remain the current representation of migration ratchets.|
|Compatibility: library adapters, report.rs/control.rs/plan.rs|Shared modules: report 1,647 lines/14 tests, control 2,537/11, plan 3,560/30; compatibility_plan and ControlObservationPlan::compatibility are representative entry points|CLI corpus checks do not establish external library usage; public re-exports and tests reach the adapters|Keep for this pass. They compile a plan or supply legacy lowering inputs; remove only through an API deprecation with named caller migration. Fix stale authority-request wording in report::burn now.|
|Compatibility: direct formatter timers, fmt.rs and CLI build projection|fmt.rs 1,553 lines/13 tests; observation_fmt has two direct/build witnesses|Check runs do not invoke formatting; dedicated tests witness both interfaces|Keep direct timers. Build projection already removes nested elapsed_micros; do not repeat the completed removal.|

Test-only retiring implementations span partition, workspace, depend, assembly, census, constant, spdx, interchange, reference, plan, subscribe, universe, matrix, carrier, code, todo and burn. They compare the execution plan with predecessor implementations and some still back ordinary behavioral tests. For example, partition's 213-line module has no local tests but is called from partition_and_universe; workspace has 440 lines/7 tests, depend 509/9, and assembly 1,637/24. They are unreachable in the production binary where guarded by `cfg(test)`, but not unreachable code. Keep them in this pass. A later removal must move each useful behavioral assertion to the live plan and retain an independent oracle where it detects shared implementation mistakes. No corpus can execute a test-only branch; the four runs are therefore not evidence for deleting its tests.

The public-pack fallback, absence handling, fixture identities and historical explanatory comments are not alternate obsolete input dialects. Keep the public-pack path and useful explanation. The inventory intentionally makes no claim that a keyword scan proves arbitrary dead-code absence; no deletion is justified solely by absence from that scan.

The legacy import-spelling and fingerprint allowance-decoding plans are done in 0.33.0. Their historical inventory and warning-stage examples remain as the record of the transition. A search of tracked Markdown found no inbound citation to a plan label in this note.

## Imported nested owners and contract text

`nested_directory` requires a tracked child `.linter/owners.toml` and requires every tracked child path to be attributed to the row's owner. An imported owner cannot have a local partition. Consequently the claimed legacy exception cannot describe a valid nested tree. Reject nested rows for imported owners independently of import spelling, with a diagnostic directing the author to a local owner for the nested partition and a separate imported alias for external definitions. Do not relax nested containment or add another ownership mode.

The affected paragraph is in the exported owner registries section of `docs/spec/linter-contracts.md`; it has no separate rule label. Its existing governing reference is ``rule:lintcontracts:references``, with ownership governed by ``rule:lintcontracts:ownership``. Do not mint a label for this proposal. Current sentence:

> Legacy `{ owner, registry }` imports retain their prior acceptance of these three rows, which can select checks or describe imported-owner treatment without assigning a local partition.

Proposed replacement in that same paragraph:

> Legacy `{ owner, registry }` imports retain policy activation except labels.refused-patterns, and non_participating rows. Nested rows require a local owner and refuse imported owners under either import spelling; their tracked child files must belong to that local owner's partition.

Leave the preceding new-form alias restriction unchanged. Update the matching historical claim in `docs/design/export-prefix.md` to point to this correction. A tree writing the contradictory form today receives a direct import/nested refusal instead of the existing nested containment failure. Its repair assigns the child partition to a local owner and adjusts declared reach as necessary; it does not gain an implicit citation edge. No warning release is needed for this already-invalid combination, but the changelog must explain the changed diagnostic and repair.

For eventual spelling removal, quote the current sentence in that same paragraph:

> A legacy import row `{ owner, registry }` accepts only a version-one registry and retains its exact owner assertion.

Proposed eventual replacement:

> Import rows contain registry, optional prefix, and optional renames keyed by exported local owner; owner assertions are refused with guidance to use renames when an explicit effective name is needed.

During the warning release keep acceptance and append a deprecation sentence instead. For V1 owner X, use `{ registry, renames = { X = "X" } }` to preserve both identity and the assertion that X exists: unknown rename keys refuse. First remove imported-owner policy/non-participating attachments and their corresponding list tables; new-form aliases refuse those attachments. Preserve owners registration, registry bytes, citations and direct reach edges. The verified conversion sequence below covers peer-network-rs rather than assuming these attachments are absent. No new invariant is proposed. Fingerprint retirement needs a declaration-grammar statement under ``rule:lintcontracts:declarations``: “Allowance rows name a supported finding, its exact typed subject fields, and a positive maximum; fingerprint-only rows refuse with guidance to delete the fingerprint rows, then run burn --append and review the diff.” This is proposed additional text, not a quotation from the current contract.

## Loose ends and document disposition

Report underivable folder labels in matrix.rs instead of silently continuing. Keep UnderivablePackageName for package failures; use a folder-specific finding through the existing finding/report owners for the distinct folder failure. Test a valid package with an invalid folder, preserve its path, and ensure the projection is not reported fresh. Add proposed text to ``req:conformance:projection-freshness``: “A governed folder whose matrix label cannot be derived produces a finding naming the folder; it is not silently omitted.” This is an addition under the existing requirement, not a new invariant.

Leave unmarked item macros alone. `walk_items` calls macro_carrier::invocation, which normalizes tokens and returns None without parsing an item file when no test marker exists. Arbitrary macro input need not be Rust item syntax. Counting that branch as a Rust file parse attempt would be false; attempting every macro would introduce false refusals. Keep marked-body parsing and refusal, and clarify the reader documentation if needed. No contract change is proposed.

Propose a documentation-only exemption for changes limited to tracked Markdown outside fixtures and generated regions. Exclude Rust doc comments, declarations, code, dependencies, build inputs, generated artifacts and any Markdown consumed as a test/build input. Use the binary built from the last fully gated base commit, recording that commit and binary identity; do not substitute an arbitrary released binary. Run its complete-tree check and tracked-Markdown formatting check. Contract changes additionally run affected behavioral tests. If the required base binary is unavailable, run the full gate. Update both CONTRIBUTING.md and root README.md. Retain the unconditional release sentence: “Every release runs ci/gate.sh at the release commit.” Preserve predecessor comparison and pack cut, replay and archive acceptance. This concept revision itself runs the full gate.

Keep EXTRACTION.md: its source commit, licence provenance and reasons for omitted tools-owned tests still serve a reader. Make its historical status explicit rather than presenting old dependency pins as current instructions. Keep both specifications. Keep design records explaining current behavior: own-policies, refused-patterns, allowance-maintenance, export-prefix, linter-performance and span-observation. Trim completed dispatch allocations and execution schedules from export-prefix and span-observation after preserving design rationale and linking the shipped release. For matching concept/design pairs (refused-patterns, export-prefix, linter-performance, span-observation), replace redundant implementation plans with a short superseded pointer only after checking inbound label citations. Mark forbidden-crossing-debt as implemented by allowance-maintenance; retain crateless-owners as an adopted-behavior explanation. Retain install-form because root README links to it, and declared-citations-and-basis pending a successor. Correct root README’s stale v0.22.0 shared dependency pin to Cargo.toml’s v0.24.0 commit 592b746db626348153f69a2501c2b1f3b3742ace. Age alone is insufficient reason for deletion; no bulk docs purge is recommended.

## Production order, size and delivery

First correct the nested sentence/diagnostic, add the folder finding and focused tests, and fix stale wording. Expect roughly 100–250 changed source/test lines plus documentation. Next publish import-spelling and fingerprint warnings using existing diagnostic and declaration owners, with upgrade examples in CHANGELOG.md; expect roughly 150–300 lines including tests. Run all four available corpora and the complete gate, preserving the unavailable fifth row. Warn on the nineteen observed imports, including the nested row without changing their meaning or success status. Do not make a warning release itself break consumers' gates.

After the 0.32.0 warning release, remove fingerprint decoding and legacy import spelling, with approximately 150–400 lines changed across decoder, validation, maintenance and tests. These are estimates, not sums of the shared-module envelopes. The replacement import form has worked since 0.31.0, and the upgrade note is sufficient to convert a consumer tree; continuing to decode retired rows would keep code alive for a state the contract no longer permits. The upgrade note must name the removed syntax, the first warning release, the replacement, and the final removal release. Retain V1 registry support, path counts, migration policies, library adapters, test oracles and direct formatter timers. The nested correction replaces an existing refusal; the folder finding can newly fail a previously passing gate with status 3; the later two removals change what users may write. Document cleanup is a separate final slice, perhaps 100–300 prose lines, with citation checks. No new checker, inventory command, register or data format is needed.

Assumptions: the supplied snapshots represent the four available consumers, not every possible library client; removal does not wait for consumer migration evidence after the 0.32.0 warning release. Source inspection and declarations establish the recommendations without claiming dynamic branch coverage. There is deliberately no promise to remove code merely to reach a deletion target.

## Consumer conversion and diagnostic delivery

The complete population is nineteen loaded legacy rows: naturrhythmuszentrum 1, orchestration root 1 plus docs/examples 1, peer-network-rs 12, tools 1, and this repository 3. Peer-network-rs also generates imports from docs/templates/.linter/owners.toml.j2. Its CLICOMMON and TESTKIT imports each have eleven policy activations and matching list tables: twenty-two of each. The policies cover ten labels checks and profile.tests-conform. These imported owners have no local partition. Remove those twenty-two activations and twenty-two tables before changing import spelling, and update the producer template and any generated-policy/list inputs in the consumer’s own change. Then convert each owner assertion to an identity rename. Check the generated output for drift. Do not remove owners registration or may_cite edges.

Scratch copies of all four corpora were converted and checked with deployed 0.31.0: all returned zero. Orchestration’s root and docs/examples declarations were both converted; its parent check loads the nested snapshot. Peer-network-rs passed after the twenty-two activations and tables were removed. The first scratch table-removal attempt produced invalid TOML in memory and was rejected before writing; the corrected table-boundary edit was parsed before checking. These experiments establish the declaration conversion, not the unrun template regeneration. Migrate this repository’s three rows in the warning release, and check both orchestration snapshots directly as well as through the parent. Keep registry V1 unchanged throughout.

Snapshot loading must retain advisory provenance separately from refusals and configuration findings: import spelling, source declaration path and row, and recursively collected nested advisory paths. NormalizedImport currently loses the spelling; extend the existing snapshot/loading owner, not a second scanner. nested_corpora currently retains only whether configuration(child).snapshot() exists; collect its advisory metadata before discarding the child result. Prefix locations with the nested root, deduplicate on declaration path and row, and retain child refusal detail when load fails rather than reporting only “root must hold a loadable .linter/ snapshot”.

Materialize non-failing deprecation findings in application/check.rs beside the vacuity reports, outside verify_configuration and verify_write_guard. Existing writer guards refuse any finding regardless of severity, so merely assigning Warning is insufficient. Import warnings reach normal and parent checks even when the import belongs to a nested snapshot. Fingerprint warnings use the same advisory channel for unsupported or incomplete observations; complete supported observations already fail as unused_allowance_capacity (since 0.27.0), which directs burn --write. In burn audit/append/write, publish advisory diagnostics through the existing output channel after admission, never insert them into coherence findings. Test that an import warning and an incomplete fingerprint warning do not independently change writer status or prevent successful list cleanup. Include nested-only warnings, source locations, deduplication, and retained child refusal detail in the integration witnesses.

While decoding is supported, complete stale fingerprint rows can be removed by burn --write; unsupported/incomplete rows may require explicit deletion. After decoder removal all maintenance first fails read_lists: the actionable refusal must say “Delete the fingerprint rows, then run burn --append and review the diff.” Append cannot recreate permission for unsupported or subjectless findings; repair those defects. It is not a digest-to-subject converter and may record other observed tolerable growth, so review is mandatory.

Resolve imports before nested containment, passing the effective imported-owner set into nested validation. For an imported nested owner, emit only the import/local-role refusal and skip nested_directory and recursive child loading for that row; retain containment checks for local owners. Do not simply remove !legacy in imported_rows, which would accumulate two refusals. In tests/corpus.rs, import_attribution_guards_refuse_conflicting_rows currently asserts absence of “claims a local nested corpus row” for legacy syntax; invert it and assert absence of the containment message. Retain the corresponding new-form witness and invalid-local-nested coverage.

The folder finding is a breaking gate correction even though no accepted syntax is removed: report it in CHANGELOG.md with repair by renaming the folder to a derivable name or deliberately deactivating the affected owner-policy pair. No warning release is required. Apply it in the production matrix walker and its test-only folders twin, which plan.rs compares. Add a valid-package/invalid-folder witness and retain plan parity. Corpus checks alone do not prove absence of skipped folders; inspect the tracked source-directory names before production landing.

The directed refusal for an import row’s partition key belongs with inclusions: keep its targeted explanation (snapshot.rs RawImportRow and imported_rows), not an obsolete accepted dialect. No additional removable group is inferred. Warning delivery and nested propagation put the warning slice near the upper end of 150–300 lines; budget an additional 100–200 test/plumbing lines if recursive diagnostics require it. Consumer declaration/template edits are separate from these linter estimates. Order remains correction, warning plus consumer migration, adoption verification, removal, then document cleanup.

## Exact documentation replacements by release

The blocks below supersede abbreviated replacements above. Current text is quoted verbatim; warning-stage and removal-stage text replace each entire quoted paragraph, so no obsolete new-form/legacy exception remains. Existing labels stay unchanged. Registry V1 export/report paragraphs not listed here remain unchanged. No label is minted.

### docs/spec/linter-contracts.md paragraph at baseline line 63

Current:

```text
The owners declaration keeps version `[1, 0, 0]`. A legacy import row `{ owner, registry }` accepts only a version-one registry and retains its exact owner assertion. A new row has `registry`, optional `prefix`, and optional `renames` keyed by exported local owner. It imports the entire roster. A rename is a complete final name and wins over the override prefix; otherwise the final name joins the override or source export prefix with the local owner. A new row importing version one has a singleton local roster and, without an override, retains the complete source owner. Every final name must appear in the declaration's `owners` list. Unknown rename keys, malformed or unregistered effective names, collisions between imported owners, and local partition, package or root-role claims refuse before a plan is returned. New-form aliases also refuse policy activation, `non_participating` and nested rows. Legacy `{ owner, registry }` imports retain their prior acceptance of these three rows, which can select checks or describe imported-owner treatment without assigning a local partition. The registry supplies definitions, not source reach: each permitted citation still requires its own direct `may_cite` edge under (`[rule:lintcontracts:references]`).
```

Warning release:

```text
The owners declaration keeps version `[1, 0, 0]`. A legacy import row `{ owner, registry }` accepts only a version-one registry and retains its exact owner assertion. A new row has `registry`, optional `prefix`, and optional `renames` keyed by exported local owner. It imports the entire roster. A rename is a complete final name and wins over the override prefix; otherwise the final name joins the override or source export prefix with the local owner. A new row importing version one has a singleton local roster and, without an override, retains the complete source owner. Every final name must appear in the declaration's `owners` list. Unknown rename keys, malformed or unregistered effective names, collisions between imported owners, and local partition, package or root-role claims refuse before a plan is returned. Imported owners cannot claim local partitions, packages, root roles or nested rows. Registry-form imports also refuse policy activation and non_participating rows. Deprecated owner-assertion imports retain other policy activations and non_participating rows, but labels.refused-patterns refuses every imported owner. Nested rows require a local partition owner. The registry supplies definitions, not source reach: each permitted citation still requires its own direct `may_cite` edge under (`[rule:lintcontracts:references]`). Owner-assertion imports are deprecated and produce non-failing advisories, including when loaded inside a nested corpus. Before converting, remove imported-owner policy/non_participating attachments and their corresponding list tables; preserve registration and direct reach. For source owner X, use registry with renames = { X = "X" } to preserve the owner assertion. Update generator templates as well as generated declarations.
```

Removal release:

```text
The owners declaration keeps version `[1, 0, 0]`. A row has `registry`, optional `prefix`, and optional `renames` keyed by exported local owner. It imports the entire roster. A rename is a complete final name and wins over the override prefix; otherwise the final name joins the override or source export prefix with the local owner. A row importing version one has a singleton local roster and, without an override, retains the complete source owner. Every final name must appear in the declaration's `owners` list. Unknown rename keys, malformed or unregistered effective names, collisions between imported owners, and local partition, package or root-role claims refuse before a plan is returned. Import rows contain registry, optional prefix and optional renames keyed by exported local owner. The owner key refuses with conversion guidance. Imported aliases refuse policy activation, non_participating and nested rows. Before conversion remove those attachments and corresponding list tables. An identity rename preserves the source-owner assertion because unknown rename keys refuse. The registry supplies definitions, not source reach: each permitted citation still requires its own direct `may_cite` edge under (`[rule:lintcontracts:references]`).
```

### packages/superloop-lint/README.md paragraph at baseline line 200

Current:

```text
The import brings in the whole source roster. `DOCS` is a complete rename; `OTHER-DESIGN` comes from the override and local name. Both effective names must be registered in `owners`. Unknown rename keys, missing registrations, collisions, malformed names and local partition, package or root-role claims refuse before a plan is returned. New-form aliases also refuse policy activation, `non_participating` and nested rows. Legacy `{ owner = "SUPERLOOPLINT", registry = "..." }` rows and version-one registries retain their prior acceptance of those three rows: they can select checks or describe imported-owner treatment without assigning a local partition. The producer's `may_cite` edges are not imported. Consumers grant direct reach separately for each effective owner. A new row importing version one retains that complete source owner unless it applies an override or rename.
```

Warning release:

```text
The import brings in the whole source roster. `DOCS` is a complete rename; `OTHER-DESIGN` comes from the override and local name. Both effective names must be registered in `owners`. Unknown rename keys, missing registrations, collisions, malformed names and local partition, package or root-role claims refuse before a plan is returned. Imported owners cannot claim local partitions, packages, root roles or nested rows. Registry-form imports also refuse policy activation and non_participating rows. Deprecated owner-assertion imports retain other policy activations and non_participating rows, but labels.refused-patterns refuses every imported owner. Nested rows require a local partition owner. The producer's `may_cite` edges are not imported. Consumers grant direct reach separately for each effective owner. A new row importing version one retains that complete source owner unless it applies an override or rename. Owner-assertion imports are deprecated and produce non-failing advisories, including when loaded inside a nested corpus. Before converting, remove imported-owner policy/non_participating attachments and their corresponding list tables; preserve registration and direct reach. For source owner X, use registry with renames = { X = "X" } to preserve the owner assertion. Update generator templates as well as generated declarations.
```

Removal release:

```text
The import brings in the whole source roster. `DOCS` is a complete rename; `OTHER-DESIGN` comes from the override and local name. Both effective names must be registered in `owners`. Unknown rename keys, missing registrations, collisions, malformed names and local partition, package or root-role claims refuse before a plan is returned. Import rows contain registry, optional prefix and optional renames keyed by exported local owner. The owner key refuses with conversion guidance. Imported aliases refuse policy activation, non_participating and nested rows. Before conversion remove those attachments and corresponding list tables. An identity rename preserves the source-owner assertion because unknown rename keys refuse. The producer's `may_cite` edges are not imported. Consumers grant direct reach separately for each effective owner. A row importing version one retains that complete source owner unless it applies an override or rename.
```

### packages/superloop-lint/README.md paragraph at baseline line 230

Current:

```text
The example shows the far owner on a blocked crossing. Each finding kind accepts its own exact subject fields and a positive `maximum`; the decoder identifies missing, surplus and malformed fields by owner, policy and row index. An activation's prerequisites must also be active with their own lists. Lists do not activate policies or bypass declaration refusal. Within an owner-policy pair, `check` counts emitted findings with the same kind and subject across the owner's partition. The first `maximum` remain visible with `tolerated: true`; excess findings fail. A row whose maximum exceeds the complete current observation fails as `unused_allowance_capacity` and directs `burn --write`. Subjectless findings and freshness policies cannot be tolerated. Legacy `{ fingerprint, maximum }` rows are readable for cleanup but tolerate nothing and are stale after complete supported observation. Family-keyed allowance tables are refused. Unsupported allowance pairs retain their rows with an explanation; review and remove those rows by hand.
```

Warning release:

```text
The example shows the far owner on a blocked crossing. Each finding kind accepts its own exact subject fields and a positive `maximum`; the decoder identifies missing, surplus and malformed fields by owner, policy and row index. An activation's prerequisites must also be active with their own lists. Lists do not activate policies or bypass declaration refusal. Within an owner-policy pair, `check` counts emitted findings with the same kind and subject across the owner's partition. The first `maximum` remain visible with `tolerated: true`; excess findings fail. A row whose maximum exceeds the complete current observation fails as `unused_allowance_capacity` and directs `burn --write`. Subjectless findings and freshness policies cannot be tolerated. Legacy `{ fingerprint, maximum }` rows are readable for cleanup but tolerate nothing and are stale after complete supported observation. Unsupported or incomplete fingerprint observations receive non-failing deprecation advisories outside write guards; complete observations already fail as unused capacity. Clean complete rows with burn --write, or delete unsupported rows explicitly. Family-keyed allowance tables are refused. Unsupported allowance pairs retain their rows with an explanation; review and remove those rows by hand.
```

Removal release:

```text
The example shows the far owner on a blocked crossing. Each finding kind accepts its own exact subject fields and a positive `maximum`; the decoder identifies missing, surplus and malformed fields by owner, policy and row index. An activation's prerequisites must also be active with their own lists. Lists do not activate policies or bypass declaration refusal. Within an owner-policy pair, `check` counts emitted findings with the same kind and subject across the owner's partition. The first `maximum` remain visible with `tolerated: true`; excess findings fail. A row whose maximum exceeds the complete current observation fails as `unused_allowance_capacity` and directs `burn --write`. Subjectless findings and freshness policies cannot be tolerated. Fingerprint-only rows refuse: delete those rows, then run burn --append and review the diff. Unsupported or subjectless findings require repair and cannot be converted into allowances. Family-keyed allowance tables are refused. Unsupported allowance pairs retain their rows with an explanation; review and remove those rows by hand.
```

### docs/design/export-prefix.md paragraph at baseline line 17

Current:

```text
Keep one owners schema at version [1, 0, 0], adding optional export_prefix and the new import-row fields. There is no owners-version dispatch or migration bump. Old binaries refuse the new fields or missing legacy owner assertion; new binaries accept unchanged legacy declarations. The owners list explicitly includes every final imported alias. An imported alias may take no local partition, workspace package identity, root role, policy activation, non_participating row or nested row. Legacy `{ owner, registry }` imports retain their existing policy activation, non_participating and nested behavior: these rows can select checks or describe treatment of an imported owner without making it a locally attributed partition. Partition, package and root-role conflicts remain refusals for every import shape.
```

Warning release:

```text
Keep the owners schema at version [1, 0, 0]. The owners list includes every effective imported alias. Imported owners cannot claim local partitions, packages, root roles or nested rows. Registry-form imports also refuse policy activation and non_participating rows. Deprecated owner-assertion imports retain other policy activations and non_participating rows, but labels.refused-patterns refuses every imported owner. Nested rows require a local partition owner. Owner-assertion imports are deprecated and produce non-failing advisories, including when loaded inside a nested corpus. Before converting, remove imported-owner policy/non_participating attachments and their corresponding list tables; preserve registration and direct reach. For source owner X, use registry with renames = { X = "X" } to preserve the owner assertion. Update generator templates as well as generated declarations.
```

Removal release:

```text
Keep the owners schema at version [1, 0, 0]. The owners list includes every effective imported alias. Import rows contain registry, optional prefix and optional renames keyed by exported local owner. The owner key refuses with conversion guidance. Imported aliases refuse policy activation, non_participating and nested rows. Before conversion remove those attachments and corresponding list tables. An identity rename preserves the source-owner assertion because unknown rename keys refuse. Local partition, package and root-role conflicts refuse for every import.
```

### docs/design/export-prefix.md paragraph at baseline line 60

Current:

```text
A new-form import row has registry and optional prefix and renames, with no singular owner assertion. For a registry exporting CONCEPT and DESIGN:
```

Warning release:

```text
A new-form import row has registry and optional prefix and renames, with no singular owner assertion. For a registry exporting CONCEPT and DESIGN: Owner-assertion imports are deprecated and produce non-failing advisories, including when loaded inside a nested corpus. Before converting, remove imported-owner policy/non_participating attachments and their corresponding list tables; preserve registration and direct reach. For source owner X, use registry with renames = { X = "X" } to preserve the owner assertion. Update generator templates as well as generated declarations.
```

Removal release:

```text
An import row has registry and optional prefix and renames, with no singular owner assertion. For a registry exporting CONCEPT and DESIGN:
```

### docs/design/export-prefix.md paragraph at baseline line 75

Current:

```text
Retain legacy `{ owner, registry }` rows unchanged, alongside new-form rows when other imports migrate. Such a row requires a version-one registry, no override fields, and source.owner equality as today. For the new row form importing a version-one registry, normalize its source.owner to a singleton local roster with no default prefix. Without overrides retain source.owner exactly; an explicit prefix yields PREFIX-source.owner; a rename keyed by source.owner takes precedence. Reject mixing owner with new override fields or a version-two registry. Never guess a source prefix by splitting a legacy owner string.
```

Warning release:

```text
Retain legacy `{ owner, registry }` rows unchanged, alongside new-form rows when other imports migrate. Such a row requires a version-one registry, no override fields, and source.owner equality as today. For the new row form importing a version-one registry, normalize its source.owner to a singleton local roster with no default prefix. Without overrides retain source.owner exactly; an explicit prefix yields PREFIX-source.owner; a rename keyed by source.owner takes precedence. Reject mixing owner with new override fields or a version-two registry. Never guess a source prefix by splitting a legacy owner string. Owner-assertion imports are deprecated and produce non-failing advisories, including when loaded inside a nested corpus. Before converting, remove imported-owner policy/non_participating attachments and their corresponding list tables; preserve registration and direct reach. For source owner X, use registry with renames = { X = "X" } to preserve the owner assertion. Update generator templates as well as generated declarations.
```

Removal release:

```text
For an import row reading a version-one registry, normalize source.owner to a singleton roster without a default prefix. Without overrides retain source.owner exactly; prefix yields PREFIX-source.owner; renames keyed by source.owner take precedence. An identity rename asserts the expected source owner. Reject owner assertions. Never guess a source prefix by splitting a source owner string.
```

### docs/design/export-prefix.md paragraph at baseline line 77

Current:

```text
Before a plan is returned, validate all effective names together. Refuse an unknown rename key, malformed token, unregistered effective name, two local owners mapping to one final name within a registry, overlapping final names across import rows (even identical files), or a final name claiming a local partition, package or root role. For new-form import rows, also refuse policy activation, non_participating and nested rows under an effective alias; legacy `{ owner, registry }` rows retain their prior acceptance of these rows. A shared owners-list entry is registration, not itself proof of a local collision; local roles supply that distinction. Keep containment and kind-relation checks. Refusals identify the import row, registry path, local source owner, effective alias and conflicting owner, row or local role. An unknown rename diagnostic lists available local keys; a missing registration lists the computed names to register. Use the existing configuration-refusal channel and exit 1, without a partial plan, under (`[rule:lintcontracts:verdicts]`).
```

Warning release:

```text
Before a plan is returned, validate all effective names together. Refuse an unknown rename key, malformed token, unregistered effective name, two local owners mapping to one final name within a registry, overlapping final names across import rows (even identical files), or a final name claiming a local partition, package or root role. Imported owners cannot claim local partitions, packages, root roles or nested rows. Registry-form imports also refuse policy activation and non_participating rows. Deprecated owner-assertion imports retain other policy activations and non_participating rows, but labels.refused-patterns refuses every imported owner. Nested rows require a local partition owner. A shared owners-list entry is registration, not itself proof of a local collision; local roles supply that distinction. Keep containment and kind-relation checks. Refusals identify the import row, registry path, local source owner, effective alias and conflicting owner, row or local role. An unknown rename diagnostic lists available local keys; a missing registration lists the computed names to register. Use the existing configuration-refusal channel and exit 1, without a partial plan, under (`[rule:lintcontracts:verdicts]`). Owner-assertion imports are deprecated and produce non-failing advisories, including when loaded inside a nested corpus. Before converting, remove imported-owner policy/non_participating attachments and their corresponding list tables; preserve registration and direct reach. For source owner X, use registry with renames = { X = "X" } to preserve the owner assertion. Update generator templates as well as generated declarations.
```

Removal release:

```text
Before a plan is returned, validate all effective names together. Refuse an unknown rename key, malformed token, unregistered effective name, two local owners mapping to one final name within a registry, overlapping final names across import rows (even identical files), or a final name claiming a local partition, package or root role. Import rows contain registry, optional prefix and optional renames keyed by exported local owner. The owner key refuses with conversion guidance. Imported aliases refuse policy activation, non_participating and nested rows. Before conversion remove those attachments and corresponding list tables. An identity rename preserves the source-owner assertion because unknown rename keys refuse. A shared owners-list entry is registration, not itself proof of a local collision; local roles supply that distinction. Keep containment and kind-relation checks. Refusals identify the import row, registry path, local source owner, effective alias and conflicting owner, row or local role. An unknown rename diagnostic lists available local keys; a missing registration lists the computed names to register. Use the existing configuration-refusal channel and exit 1, without a partial plan, under (`[rule:lintcontracts:verdicts]`).
```

### docs/design/export-prefix.md paragraph at baseline line 83

Current:

```text
Retain version-one readers and exporter behavior as regression witnesses. Consumers upgrade the executable first. A producer adopting prefixes adds export_prefix without changing the owners envelope and runs export without --owner to publish one registry. Consumers replace the desired registry files, replace migrated legacy import rows with one registry row and update owners registration and may_cite targets to the effective names. They either update citations or provide explicit renames preserving the old names. Other imports need no changes.
```

Warning release:

```text
Retain version-one readers and exporter behavior as regression witnesses. Consumers upgrade the executable first. A producer adopting prefixes adds export_prefix without changing the owners envelope and runs export without --owner to publish one registry. Consumers replace the desired registry files, replace migrated legacy import rows with one registry row and update owners registration and may_cite targets to the effective names. They either update citations or provide explicit renames preserving the old names. Other imports need no changes. Owner-assertion imports are deprecated and produce non-failing advisories, including when loaded inside a nested corpus. Before converting, remove imported-owner policy/non_participating attachments and their corresponding list tables; preserve registration and direct reach. For source owner X, use registry with renames = { X = "X" } to preserve the owner assertion. Update generator templates as well as generated declarations.
```

Removal release:

```text
Retain version-one readers and exporter behavior as regression witnesses. Consumers first remove imported-owner policy/non_participating attachments and matching list tables, including nested declarations and generator templates. Convert owner assertions to registry rows with identity renames when preserving source-owner assertions. Keep registration, registry bytes and may_cite edges unchanged for a spelling-only migration. Check each corpus and nested corpus. Prefix adoption remains separate: producers publish V2 rosters; consumers register effective names and update citations or preserve them with renames.
```

### CONTRIBUTING.md paragraph at baseline line 3

Current:

```text
Use the reviewed source tree and run `ci/gate.sh` from the repository root. The gate runs format, clippy, documentation, tests, release build, and the linter's own check and formatting check. Record the source commit, lockfile, compiler, Python version, gate wall and resource samples.
```

Warning release:

```text
Run ci/gate.sh from the repository root except for changes limited to tracked Markdown outside fixtures and generated regions that is not a test or build input. That exemption uses the binary built from the last fully gated base commit for complete-tree check and tracked-Markdown formatting check, recording source and binary identities; if unavailable, run the full gate. Contract changes also run affected behavioral tests. Rust doc comments, declarations, code, dependencies, build inputs and generated artifacts are not exempt. Every release runs ci/gate.sh at the release commit. Record the source commit, lockfile, compiler, Python version, gate wall and resource samples. Release qualification also requires predecessor comparison and pack cut, replay and archive acceptance.
```

Removal release:

```text
Run ci/gate.sh from the repository root except for changes limited to tracked Markdown outside fixtures and generated regions that is not a test or build input. That exemption uses the binary built from the last fully gated base commit for complete-tree check and tracked-Markdown formatting check, recording source and binary identities; if unavailable, run the full gate. Contract changes also run affected behavioral tests. Rust doc comments, declarations, code, dependencies, build inputs and generated artifacts are not exempt. Every release runs ci/gate.sh at the release commit. Record the source commit, lockfile, compiler, Python version, gate wall and resource samples. Release qualification also requires predecessor comparison and pack cut, replay and archive acceptance.
```

### README.md paragraph at baseline line 25

Current:

```text
Run `ci/gate.sh` from the repository root. Release qualification also compares predecessor behaviour and verifies the tools pack's cut, replay and archive acceptance.
```

Warning release:

```text
Run ci/gate.sh from the repository root except for changes limited to tracked Markdown outside fixtures and generated regions that is not a test or build input. That exemption uses the binary built from the last fully gated base commit for complete-tree check and tracked-Markdown formatting check, recording source and binary identities; if unavailable, run the full gate. Contract changes also run affected behavioral tests. Rust doc comments, declarations, code, dependencies, build inputs and generated artifacts are not exempt. Every release runs ci/gate.sh at the release commit. Record the source commit, lockfile, compiler, Python version, gate wall and resource samples. Release qualification also requires predecessor comparison and pack cut, replay and archive acceptance.
```

Removal release:

```text
Run ci/gate.sh from the repository root except for changes limited to tracked Markdown outside fixtures and generated regions that is not a test or build input. That exemption uses the binary built from the last fully gated base commit for complete-tree check and tracked-Markdown formatting check, recording source and binary identities; if unavailable, run the full gate. Contract changes also run affected behavioral tests. Rust doc comments, declarations, code, dependencies, build inputs and generated artifacts are not exempt. Every release runs ci/gate.sh at the release commit. Record the source commit, lockfile, compiler, Python version, gate wall and resource samples. Release qualification also requires predecessor comparison and pack cut, replay and archive acceptance.
```

CONTRIBUTING.md’s dependency and tools-owned assertion paragraph remains unchanged. Add the warning-stage advisory wording under the existing declaration grammar rule; at removal use the typed-allowance sentence proposed above. The package README fingerprint paragraph and the import paragraphs above are updated in the same releases as their implementation, not deferred to cleanup. Historical execution allocations in export-prefix are explicitly marked superseded when its normative paragraphs change.

Warning-stage addition to the existing declaration grammar rule, with no change to its other sentences: “Owner-assertion import rows and fingerprint-only allowance rows remain decodable for migration. Their deprecation advisories are reported outside configuration and write-guard findings, including advisories propagated from nested corpora; advisories alone never refuse maintenance. Complete supported fingerprint observations retain the existing unused-capacity failure and cleanup behavior.” At removal replace this addition with: “Import rows use registry, optional prefix and optional renames; owner assertions refuse with identity-rename guidance. Allowance rows use a supported finding, its exact typed subject fields and a positive maximum; fingerprint-only rows refuse with guidance to delete them, run burn --append and review the diff.”
