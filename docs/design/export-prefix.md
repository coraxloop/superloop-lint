# Export prefix design

**Implementation status:** the calculus amendment is adopted; the linter implements the segmented grammar, version-two registry and effective imported-owner resolution. Export command integration and its end-to-end witnesses complete this design.

## Authority and scope

Implement the export-prefix concept through the existing snapshot, exporter and reference readers. The choices below are proposed feature decisions, not newly minted invariants. (`[rule:lintcontracts:ownership]`) and (`[rule:lintcontracts:references]`) govern attribution and declared reach; (`[rule:lintcontracts:isolation]`) requires all commands to use the same validated plan. (`[rule:lintcontracts:snapshot]`) governs admission, (`[rule:lintcontracts:declarations]`) the versioned envelope, (`[rule:lintcontracts:projections]`) deterministic publication, and (`[rule:lintcontracts:verdicts]`) refusal behavior. These contracts do not currently specify prefix overrides or a registry version-two layout; those are decisions made here.

The design commits carried no source changes, registry regeneration, adoption edits or new labels. Implementation extends the existing owners in snapshot.rs and export.rs, not a second registry loader or naming service. Registry here means the portable label document in export.rs, not the environment-kind catalogue implemented in registry.rs.

## Declaration and grammar

Add optional top-level `export_prefix = "PNT"` to `.linter/owners.toml`. Omission retains legacy export. Presence requires a nonempty valid owner token; there is no empty-prefix escape. The root and each selected local owner follow the same concatenation rule. Imported owners cannot be exported as local owners. The declaration is independent of root_owner, partitions, policy activations and local may_cite edges.

Extend the owner token grammar to uppercase alphanumeric segments separated by single hyphens: each segment begins with an uppercase letter and continues with uppercase letters or digits. Use that grammar for local names, export prefixes and final aliases alike. Reject leading, trailing and doubled hyphens, lowercase, spaces and digit-led segments. The existing names remain valid. The owner ends at the first hyphen not followed by an uppercase letter. This also handles digit-led kinds; splitting at the first hyphen or looking only for lowercase is incorrect. Both bracket and double-colon carriers must accept the same resulting owner. Never recover a source prefix or local name by splitting a published name: explicit metadata supplies that boundary.

Keep one owners schema at version [1, 0, 0], adding optional export_prefix and the new import-row fields. There is no owners-version dispatch or migration bump. Old binaries refuse the new fields or missing legacy owner assertion; new binaries accept unchanged legacy declarations. The owners list explicitly includes every final imported alias. An imported alias may take no local partition, workspace package identity, root role, policy activation, non_participating row or nested row. Legacy `{ owner, registry }` imports retain their existing policy activation, non_participating and nested behavior: these rows can select checks or describe treatment of an imported owner without making it a locally attributed partition. Partition, package and root-role conflicts remain refusals for every import shape.

In existing code, `Prefix` means the complete owner token, such as POINT-DESIGN. The new export prefix means only the leading component, such as POINT; the import field named prefix overrides that component. Diagnostics say "owner" for complete tokens and "export prefix" for the leading component, including malformed-token and unregistered-owner messages. This terminology rule changes message text only: machine identities such as unregistered_prefix and all other finding codes remain unchanged.

## Outside prerequisite S: amend the label calculus

The owner grammar belongs to the orchestration repository's (`[ORCHESTRATION-lang:labels:label-language]`) and (`[ORCHESTRATION-gram:labels:well-formed]`), not to this linter. The published statements are prose, not character productions. Task S proposes these exact additions, preserving their existing sentences:

Under ``lang:labels:label-language``, append:

> An owner token consists of one or more segments of the form [A-Z][A-Z0-9]* joined by single hyphens. Each segment begins with an ASCII uppercase letter and continues with zero or more ASCII uppercase letters or digits.

Under ``gram:labels:well-formed``, append:

> In a bracketed interior, the owner ends at the first hyphen not followed by [A-Z]; if no such hyphen exists, it is not an imported citation. Validate the preceding owner as an owner token and the following label under the label grammar; malformed parts are not repaired into valid occurrences.

Under ``sig:labels:owners``, replace its second sentence with:

> A complete label is unique only within that owner; an imported citation names the target owner explicitly by its registered owner token, called its prefix in citation syntax.

The signature clarification distinguishes the complete registered owner from the new export-prefix component without changing ownership or uniqueness. After upstream adoption, task A replaces only the PREFIX portion of label.rs's quoted character grammar with these productions, leaving the adjacent word production unchanged:

```text
PREFIX ::= SEGMENT ("-" SEGMENT)*
SEGMENT ::= [A-Z][A-Z0-9]*
```

S owns only orchestration `adr/014-label-calculus.md`. The upstream owner adopts the amendment and publishes its label registry through its existing process; this lane neither changes that repository nor claims adoption. All implementation tasks land only after S is adopted. The typed triple and double-colon separator remain unchanged. A trailing hyphen remains invalid: the existing rejection of SPEC- is still correct, but claims describing all punctuation as invalid need revision.

## Export contract

`export` without `--owner` requires export_prefix and writes one registry containing every declared local owner, excluding imported owners. Include owners with no exported labels in the source roster; preserve existing label eligibility rules. No prefix means an export refusal (status 1, with the usage observation class) directing the author to declare one or use the legacy single-owner command. The declaration is valid for checking and legacy export; it is this requested command mode that lacks a required selection context. Malformed declared prefixes remain configuration refusals (status 1). Unknown and imported selections likewise retain status 1 with the usage observation class. This preserves current CLI behavior; the observation class does not determine the process exit. The usage-status-2 wording in (`[rule:lintcontracts:verdicts]`) is not used to silently change these existing exporter exits. Any reconciliation of that general wording with the exporter behavior is a separate contract decision, outside this feature. Keep `export --owner X` for existing scripts and deliberate producer-side selection: without export_prefix it emits the existing version-one schema and bytes; with export_prefix it emits version two with a singleton roster. Unknown or imported selections refuse.

Version two uses namespace `class.linter.labels`, version [2, 0, 0]. Source has exactly `export_prefix`, `commit` and `owners`, the last a sorted, unique list of exported local owner names. A repository with CONCEPT and DESIGN records both, even if DESIGN has no labels. The roster is nonempty. Each label row has `owner` (its local name), label, head, kind and file. Require row.owner to belong to source.owners. Uniqueness is by (local owner, label), so two owners may export the same triple. Sort rows by local owner then label. The published owner is derived as export_prefix plus a hyphen plus local owner; it is not duplicated on the wire. Preserve commit provenance, relative-file validation and kind relation semantics.

The registry version bump is necessary because the shapes are incompatible: source.owner disappears, source.owners replaces it and label rows gain owner. Unknown-field denial already makes old readers refuse; it is not itself the reason for the bump. Decode the envelope before selecting the version-specific payload. Unknown major versions refuse; do not silently decode version two as version one. Validate duplicate or malformed roster entries, unknown row owners and duplicate owner/label pairs before exposing any registry. Retain version-one parsing unchanged.

No local root role or may_cite edge is serialized. Source identity remains intact when imported under an alias; normalized resolution entries carry the effective owner separately. Original registry bytes are never rewritten to implement an override.

For legacy exports retain the report fields `owner`, `out` and `labels` unchanged. For version-two exports use `owners` (sorted effective published names), `export_prefix`, `out` and `labels` (total label rows). Omit singular owner even for a selected singleton version-two export. An empty-label owner still appears in owners. This is a deliberate machine-output shape change tied to registry format; document it and test both forms. Keep the existing output identity envelope and publication semantics.

## Import contract

A new-form import row has registry and optional prefix and renames, with no singular owner assertion. For a registry exporting CONCEPT and DESIGN:

```toml
owners = ["APP", "DOCS", "POINT-DESIGN"]

[[imports]]
registry = ".linter/imports/pnt.toml"
prefix = "POINT"
renames = { CONCEPT = "DOCS" }
```

Import every owner in source.owners; there is no subset field. For each local owner, use its rename value if present, otherwise concatenate the override prefix or source export_prefix with that local name. Here the effective set is DOCS and POINT-DESIGN. Rename values are whole final names. There is no implicit alias for the original published name. Validate all rename keys against the complete source roster, including owners with no labels.

Require every computed effective name to appear explicitly in the declaration's owners list. The owners list also contains local owners and other imports, so compare against registration by membership, not equality with the entire list. Preserve existing validation of remaining owner registrations. No additional import-level assertion duplicates this roster. Adding an exported owner therefore requires the consumer to acknowledge its effective name in owners before adoption succeeds. Importing all is simpler than a selection language; consumers still control citation permissions independently.

Retain legacy `{ owner, registry }` rows unchanged, alongside new-form rows when other imports migrate. Such a row requires a version-one registry, no override fields, and source.owner equality as today. For the new row form importing a version-one registry, normalize its source.owner to a singleton local roster with no default prefix. Without overrides retain source.owner exactly; an explicit prefix yields PREFIX-source.owner; a rename keyed by source.owner takes precedence. Reject mixing owner with new override fields or a version-two registry. Never guess a source prefix by splitting a legacy owner string.

Before a plan is returned, validate all effective names together. Refuse an unknown rename key, malformed token, unregistered effective name, two local owners mapping to one final name within a registry, overlapping final names across import rows (even identical files), or a final name claiming a local partition, package or root role. For new-form import rows, also refuse policy activation, non_participating and nested rows under an effective alias; legacy `{ owner, registry }` rows retain their prior acceptance of these rows. A shared owners-list entry is registration, not itself proof of a local collision; local roles supply that distinction. Keep containment and kind-relation checks. Refusals identify the import row, registry path, local source owner, effective alias and conflicting owner, row or local role. An unknown rename diagnostic lists available local keys; a missing registration lists the computed names to register. Use the existing configuration-refusal channel and exit 1, without a partial plan, under (`[rule:lintcontracts:verdicts]`).

Each permitted local-to-imported citation uses an ordinary may_cite row targeting the final alias. There is no whole-import edge or transitive grant. Imported aliases receive no partitions and do not inherit producer permissions. Existing external-registry treatment of root prose remains unchanged. A registry or multiple registries may contain the same triple under different owners; two imports may not share the effective owner. Prefixes are names, not trust identities or proof of provenance.

## Compatibility and adoption

Retain version-one readers and exporter behavior as regression witnesses. Consumers upgrade the executable first. A producer adopting prefixes adds export_prefix without changing the owners envelope and runs export without --owner to publish one registry. Consumers replace the desired registry files, replace migrated legacy import rows with one registry row and update owners registration and may_cite targets to the effective names. They either update citations or provide explicit renames preserving the old names. Other imports need no changes.

SUPERLOOPLINT with prefix SL exports SL-SUPERLOOPLINT, including when it is the only owner and root. A consumer uses `renames = { SUPERLOOPLINT = "SUPERLOOPLINT" }` with SUPERLOOPLINT registered in owners and no singular owner field to preserve existing citations. A producer that needs to keep serving old binaries retains the previously published version-one artifact as a separately identified legacy artifact; prefix adoption does not reinterpret or overwrite its meaning. No dual-publication command is introduced here.

## Focused evidence and task allocation

Paths below are relative to `packages/superloop-lint` unless explicitly marked repository root. File allocations are exclusive. Tests stay in existing inline test modules or existing test files; no new checker, fixture walker or registration mechanism is needed. A task needing another file reports the allocation defect before editing it.

|Task|Exact files|Evidence and dependency|
|----|-----------|-----------------------|
|S calculus|Orchestration `adr/014-label-calculus.md` only|Outside prerequisite above; upstream adoption precedes implementation landing.|
|A grammar|`src/label.rs`, `src/occurrence.rs`, `src/data_citation.rs`|After S: revise the prefix grammar claim and ``claim:label:the-grammar-rejects-every-ill-formed-prefix``, the accepts/rejects prefix tests and their explanatory text. Keep SPEC- rejected. Add digit-led kinds, hyphenated near-miss and undelimited-import witnesses, both citation forms and displayed non-citations.|
|C snapshot and resolution|`src/snapshot.rs`, `src/plan.rs`, `src/engine.rs`, `src/layers.rs`, `src/adoption.rs`, `src/tests/owner_reach.rs`, `src/tests/label_calculus.rs`, `src/finding.rs`|After S/A and B's registry API agreement: merged former C/D ownership. Normalize registry rosters and aliases; build imported membership from the roster even with no labels. Validate registration, overrides and all local-role exclusions. Test empty imported owners under root prose: missing-label resolution, never the local-owner prohibition. Use owner/export-prefix diagnostic terminology. Second phase, after B and F migrate their final accessor consumers: remove the legacy accessor in snapshot.rs, then hand back to F for the final gate.|
|B registry and exporter|`src/export.rs`|After S; prepare the version-aware registry API before C, retaining the existing API. After C exposes normalized imports, complete all-owner/singleton selection and report types here. Test incompatible shapes, unknown major 3, roster and row validity, duplicate pairs, cross-owner equal triples, deterministic output and both report forms. This task alone edits export.rs.|
|E documentation|Repository root `docs/spec/linter-contracts.md`; package `README.md`|After S and interface agreement, alongside builders: accepted schemas, terminology, grammar authority and adoption. No new invariant.|
|F integration|`src/lib.rs`, `src/application/inspect.rs`, `src/bin/superloop-lint.rs`, `src/bin/superloop-lint/commands/inspect.rs`, `tests/corpus.rs`, `tests/observation_export.rs`, `tests/finalizer_terminal.rs`, `src/README.md`, `src/tests/README.md`, `tests/README.md`|After A/B/C/E: optional CLI selector and report publication; end-to-end bundled imports, legacy compatibility, status-1 no-prefix refusal with usage observation class and terminal behavior. Update export-call signatures and move the unknown-major witness from 2 to 3. Own public re-exports and all three test indexes; builders hand proposed rows here, never edit shared indexes.|

B first exposes the registry API while preserving its existing API, allowing A and B preparation to proceed independently after S. C then adds a normalized import accessor beside Snapshot::imports(); the old accessor retains its exact legacy signature and serves only legacy consumers until migrated. C migrates all its allocated consumers together; B migrates exporter exclusion and F migrates command consumers plus the legacy accessor use in tests/corpus.rs:1532 (loaded.imports().get("PROJECTA")). New paths use the normalized accessor, never a partial legacy view of a multi-owner registry. The compatibility accessor is transitional, not a second authority. After B/F report their last consumers moved, C alone removes that accessor in snapshot.rs and verifies remaining uses; F then completes the integration gate and indexes. This explicit second C phase avoids concurrent edits and an unbuildable intermediate API break. Existing export_with_plan remains a legacy wrapper until F migrates observation and command witnesses; B owns its eventual retirement if needed.

C builds imported membership from every source roster entry, not just label rows. Test root prose citing a registered, reachable but empty imported owner: it remains external and receives the ordinary unresolved-label result. Test policy activations, non_participating and nested rows naming imported aliases as local-role refusals. The single integration owner collects public exports and generated index rows before each landing gate; builders hand those changes to F rather than widening their allocations. No two tasks own the same file.

The minimal acceptance matrix is legacy export/import unchanged; repository-wide export including root and empty-label owners; retained singleton export; default name, prefix override and rename precedence; invalid or unknown override; within-row and cross-row collisions and collisions with local roles; missing effective registrations; direct reach without inherited producer reach; both citation carriers with segmented names. Add digit-led kinds, hyphenated near-miss and undelimited-import cases, empty-owner root-prose behavior, unknown registry major 3 and both report shapes. Also retain snapshot containment and kind compatibility refusal tests. This design step runs only deployed documentation check and formatting check; it claims no implementation test results.
