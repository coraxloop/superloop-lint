# Export prefix design

**Implementation status:** the calculus amendment is adopted; the linter implements the segmented grammar, version-two registry and effective imported-owner resolution. Export command integration and its end-to-end witnesses complete this design.

## Authority and scope

Implement the export-prefix concept through the existing snapshot, exporter and reference readers. The choices below are proposed feature decisions, not newly minted invariants. (`[rule:lintcontracts:ownership]`) and (`[rule:lintcontracts:references]`) govern attribution and declared reach; (`[rule:lintcontracts:isolation]`) requires all commands to use the same validated plan. (`[rule:lintcontracts:snapshot]`) governs admission, (`[rule:lintcontracts:declarations]`) the versioned envelope, (`[rule:lintcontracts:projections]`) deterministic publication, and (`[rule:lintcontracts:verdicts]`) refusal behavior. These contracts do not currently specify prefix overrides or a registry version-two layout; those are decisions made here.

The design commits carried no source changes, registry regeneration, adoption edits or new labels. Implementation extends the existing owners in snapshot.rs and export.rs, not a second registry loader or naming service. Registry here means the portable label document in export.rs, not the environment-kind catalogue implemented in registry.rs.

## Declaration and grammar

Add optional top-level `export_prefix = "PNT"` to `.linter/owners.toml`. Omission retains legacy export. Presence requires a nonempty valid owner token; there is no empty-prefix escape. The root and each selected local owner follow the same concatenation rule. Imported owners cannot be exported as local owners. The declaration is independent of root_owner, partitions, policy activations and local may_cite edges.

Extend the owner token grammar to uppercase alphanumeric segments separated by single hyphens: each segment begins with an uppercase letter and continues with uppercase letters or digits. Use that grammar for local names, export prefixes and final aliases alike. Reject leading, trailing and doubled hyphens, lowercase, spaces and digit-led segments. The existing names remain valid. The owner ends at the first hyphen not followed by an uppercase letter. This also handles digit-led kinds; splitting at the first hyphen or looking only for lowercase is incorrect. Both bracket and double-colon carriers must accept the same resulting owner. Never recover a source prefix or local name by splitting a published name: explicit metadata supplies that boundary.

Keep one owners schema at version [1, 0, 0], with optional `export_prefix` and registry import fields. The owners list explicitly includes every final imported alias. An imported alias may take no local partition, workspace package identity, root role, nested row, policy activation or `non_participating` row. An import `owner` assertion refuses; use an identity rename to preserve its source-owner assertion. See the [references contract](../spec/linter-contracts.md) for restrictions and migration steps.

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

An import row has registry and optional prefix and renames, with no singular owner assertion. For a registry exporting CONCEPT and DESIGN:

```toml
owners = ["APP", "DOCS", "POINT-DESIGN"]

[[imports]]
registry = ".linter/imports/pnt.toml"
prefix = "POINT"
renames = { CONCEPT = "DOCS" }
```

Import every owner in source.owners; there is no subset field. For each local owner, use its rename value if present, otherwise concatenate the override prefix or source export_prefix with that local name. Here the effective set is DOCS and POINT-DESIGN. Rename values are whole final names. There is no implicit alias for the original published name. Validate all rename keys against the complete source roster, including owners with no labels.

Require every computed effective name to appear explicitly in the declaration's owners list. The owners list also contains local owners and other imports, so compare against registration by membership, not equality with the entire list. Preserve existing validation of remaining owner registrations. No additional import-level assertion duplicates this roster. Adding an exported owner therefore requires the consumer to acknowledge its effective name in owners before adoption succeeds. Importing all is simpler than a selection language; consumers still control citation permissions independently.

For an import row reading a version-one registry, normalize source.owner to a singleton roster without a default prefix. Without overrides retain source.owner exactly; prefix yields PREFIX-source.owner; renames keyed by source.owner take precedence. An identity rename asserts the expected source owner. Reject owner assertions. Never guess a source prefix by splitting a source owner string.

Before a plan is returned, validate all effective names together. Refuse an unknown rename key, malformed token, unregistered effective name, two local owners mapping to one final name within a registry, overlapping final names across import rows (even identical files), or a final name claiming a local partition, package or root role. Import rows contain registry, optional prefix and optional renames keyed by exported local owner. The owner key refuses with conversion guidance that identifies the declaration file and 1-based import row, gives the identity-rename rewrite, and names generator templates where applicable. Imported aliases refuse policy activation, `non_participating` and nested rows. Before conversion remove those attachments and corresponding list tables. An identity rename preserves the source-owner assertion because unknown rename keys refuse. A shared owners-list entry is registration, not itself proof of a local collision; local roles supply that distinction. Keep containment and kind-relation checks. Refusals identify the import row, registry path, local source owner, effective alias and conflicting owner, row or local role. An unknown rename diagnostic lists available local keys; a missing registration lists the computed names to register. Use the existing configuration-refusal channel and exit 1, without a partial plan, under (`[rule:lintcontracts:verdicts]`).

Each permitted local-to-imported citation uses an ordinary may_cite row targeting the final alias. There is no whole-import edge or transitive grant. Imported aliases receive no partitions and do not inherit producer permissions. Existing external-registry treatment of root prose remains unchanged. A registry or multiple registries may contain the same triple under different owners; two imports may not share the effective owner. Prefixes are names, not trust identities or proof of provenance.

## Compatibility and adoption

Retain version-one readers and exporter behavior as regression witnesses. Consumers first remove imported-owner policy and `non_participating` attachments and matching list tables, including nested declarations and generator templates. Convert owner assertions to registry rows with identity renames when preserving source-owner assertions. Keep registration, registry bytes and `may_cite` edges unchanged for a spelling-only migration. Check each corpus and nested corpus. Prefix adoption remains separate: producers publish version-two rosters; consumers register effective names and update citations or preserve them with renames.

SUPERLOOPLINT with prefix SL exports SL-SUPERLOOPLINT, including when it is the only owner and root. A consumer uses `renames = { SUPERLOOPLINT = "SUPERLOOPLINT" }` with SUPERLOOPLINT registered in owners and no singular owner field to preserve existing citations. A producer that needs to keep serving old binaries retains the previously published version-one artifact as a separately identified legacy artifact; prefix adoption does not reinterpret or overwrite its meaning. No dual-publication command is introduced here.

## Shipped implementation

The allocations and execution schedule are superseded by the implementation shipped in 0.28.0, warning update in 0.32.0 and removal in 0.33.0. The sections above retain the design rationale; the current import contract is in docs/spec/linter-contracts.md.
