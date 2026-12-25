# Refusal locations

Design as built for 0.34.0. A configuration refusal tells a reader which authored file to edit, or says that no single file is at fault. Each reported defect has one stderr record. The address and repair text are composed separately so a quoted path in a value never becomes an address.

## Representation

`Refusal::file()` returns the member name held by a leaf with `.linter/` added, or `None` for a corpus-level defect. The one constructor convention is that variant fields for configuration members hold names relative to `.linter`; `file()` and the log record give the full path. The unreadable `.linter` directory, paths supplied on the command line, burn-value paths declared in policy documents, and the unpublished-label register's authored path are explicit exceptions because none is a member name. A register path rejected by the loader instead points to `.linter/owners.toml`, where that path was authored. The body quotes the rejected path.

`Refusal::render_at(root)` composes a corpus-relative address and body. A root corpus without one file renders as `CORPUS: no single file is at fault: …`; a nested corpus uses its own root in place of `CORPUS`. `Refusal::address(root)` returns the same file address for the log's `file` field. `fmt_body` owns the repair text. `Display` renders one refusal. A `Nested` refusal retains the child's own refusals but printing the container alone does not print them: `leaves()` returns each leaf and its corpus root in load order for `render_at()` and logging. Nested containers create no extra defect record.

`Unpaired` carries a source file, owner, policy, namespace and direction. It distinguishes an activation without a document, an activation without an owner section in a present document, and a section without an activation. `Register` carries the address and specific defect of the unpublished-label register. `Unreadable` carries its authored path as text. `Retired` groups retired allowance ordinals for one repair while each retired import row remains its own refusal. `Envelope` retains one description per envelope defect. A multiline parser error remains one JSON record with escaped newlines.

## List decoding and repair text

The list decoder returns separate shape defects. Snapshot loading renders each malformed shape as a `Declaration` refusal, each grouped retired allowance as a `Retired` refusal, and each other reported defect as its own record. Normal, deferred-policy and maintenance readers use the same decoder. No partial snapshot is admitted. Malformed TOML cannot yield independently decoded rows; already parsed independent families can. Two broken deferred lists produce two records.

An undecodable document is set aside so later list checks cannot make claims about declarations it might have contained; independently decoded documents still supply pairing hints. When two documents claim the same namespace, the first loaded document supplies that namespace and the duplicate receives a refusal.

The decoder preserves singleton and family interpretation. A family map has a table value and no non-table codec-key value; an empty table is a singleton. `paths`, `allowances` and `path_counts` remain valid family names when their values are tables. `allowance = []` remains an unknown singleton field. One grouped retired-allowance repair instructs the reader to delete every listed row before `burn --append`; the command renders the shared sentence. Assembly and projection repairs identify the authored defect before suggesting regeneration. The import repair names the retired owner key and its replacement, preserving the assertion made by each rename key.

## Output and choices

Each stderr JSON defect record has the existing `kind`, `refusal` and `message` fields, and a `file` field when one file is at fault. The `file` value is the same address that starts the text. The command keeps status 1 and empty stdout on a refused configuration. The [refusal-addresses rule](../spec/linter-contracts.md) records the reader-facing contract.

An accessor on `Refusal` was chosen over prefixing finished sentences because a body can contain quoted paths or code. A universal site and payload type would be uniform but has no demonstrated caller and would change every constructor. A typed `row` field on every log record would require a wider ordinal migration; the repair text retains known row numbers. A `corpus` field on every record could help a program group child defects, but no reader needs it today and the text already names the corpus. The existing `message` and `refusal` duplication is retained to avoid unrelated logging changes. There is no compatibility layer for the replaced variant shapes.
