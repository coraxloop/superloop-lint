# Using superloop-lint

- [Which commands change files](#which-commands-change-files)
- [How to read a finding](#how-to-read-a-finding)
- [How to declare owners and checks](#how-to-declare-owners-and-checks)
- [How to assign files to owners](#how-to-assign-files-to-owners)
- [Which owners can cite each other](#which-owners-can-cite-each-other)
- [How to export labels](#how-to-export-labels)
- [How to write an outline](#how-to-write-an-outline)
- [How to restore missing parts](#how-to-restore-missing-parts)
- [How to read a burn report](#how-to-read-a-burn-report)
- [How to mark exceptions as kept in a burn list](#how-to-mark-exceptions-as-kept-in-a-burn-list)
- [Where to put the owner in a TODO or FIXME](#where-to-put-the-owner-in-a-todo-or-fixme)
- [How the writer updates lists](#how-the-writer-updates-lists)
- [How to write an allowance](../README.md#allowance-declarations--secindexlinterallowance-declarations)
- [What a policy checks](../README.md#choose-a-policy--secindexlinterchoose-a-policy)
- [Why a file is included or skipped](../README.md#the-corpus-universe--secindexlinterthe-corpus-universe)
- [How to format Markdown](../README.md#format-markdown)

## Which commands change files

The table covers project files and named outputs. See [the output options](../README.md#judging-command-output--secindexlinterjudging-command-output) for build reports and stamps.

|Command|What it changes|
|-------|---------------|
|`check`, `census`, `report`, `coverage`, `shape`, `citation-sites`, `fmt --check`, `burn`, `burn --audit`|Nothing|
|`project`, `assemble`, `fix`|Nothing unless you pass `--write`. Then `project` updates test indexes, folder matrices and constant pins. `assemble` rebuilds publications. `fix` updates labels.|
|`burn --append`, `burn --write`|`.linter/lists.toml`|
|`fmt`|Markdown files you name or files in the folders you name|
|`export`, `public-set`|The file you name with `--out`|

`citation-sites` emits the check recognizer's resolved citation sites as versioned JSON (`class.linter.citation-sites` 1.0.0) for the public cut, carrying addresses and paths but no document text.

To write a build report and stamp, supply both options `--write-report FILE --write-stamp FILE`. Direct checking creates neither file. The old options are refused.

## How to read a finding

Start with [the exit status](../README.md#read-a-refusal--secindexlinterread-a-refusal).

For a finding with `repair.kind` equal to `edit`, make the change in the message. If the text is absent, the diagnosis itself gives the edit. An optional `preview_argv` previews a follow-up writer. For `command`, run `argv` directly. For `accept`, review every proposed change for that owner and policy. Both arrays start with the executable. For `none`, inspect the reported input before choosing an edit. Keep each argument intact, including spaces in paths.

`check` joins findings from several checks. A finding on line 7 can precede one on line 1.

Lines and columns count from one. Columns count characters. The configuration object's `activations` list carries one entry per activated pair — its owner, its policy, the `paths` the declared partition attributes to that owner, the `surface_paths` the policy's own declared surface reaches over the participating corpus where its census domain declares one, the `findings` this binary ties back to the pair, and `tolerated`, the findings among them a typed subject allowance admits — beside `unattributed_findings`, the findings no pair produced, so that an activation governing nothing reads differently from one that measured a share and found nothing in it. The report's top-level `tolerated` totals admitted findings; an admitted finding keeps its `severity` and carries `tolerated: true`.

A finding's class is its `code` member.

|Code|Meaning|
|----|-------|
|``omitted_label_checks``|Failure for an owner whose declared omissions differ from its inactive label checks. The first message gives the shared edit.|
|``incomplete_allowance_comparison``|An open comment fence prevents the linter from comparing unused allowances.|
|``inactive_prose_owner``|Failure naming an owner, its Markdown source count, and the missing ``labels.mints-well-formed`` activation.|

The ``unresolved_citation`` finding names the searched owner and registered prefix for an imported label missing from that owner's registry; an unknown prefix remains ``unregistered_prefix``.

## How to declare owners and checks

The five required declaration documents — `owners.toml`, `environments.toml`, `policies.toml`, `lists.toml` and `shape.toml` — are found by filename. The namespaces of owners, environments, policies and shape are parsed and discarded, so these four kinds may keep corpus-owned identities such as ``org.example.linter.owners``. The lists envelope must be ``class.linter.lists``. Every ``policy-*.toml`` instance must carry a namespace beginning with ``class.linter.policy.`` followed by its declared domain; a catalogued policy's compiled identity fixes that domain unchanged across corpora. The loader refuses foreign lists and policy-instance namespaces before checking, naming the offending namespace and the expected identity or prefix. Renaming a document's file does not change its namespace identity.

Deployment keys shorten an instance namespace by removing the validated lists namespace's ``class.linter`` prefix; the remaining ``policy.<domain>`` component and the set entry identify the deployment. Policy activation is declared separately in ``policies.toml``. An instance under a corpus-owned prefix does not supply the catalogued policy's parameters or census surface and is refused rather than skipped; a genuinely absent census surface still receives the missing-surface finding. Corpora adopting this format rename lists, policy-instance and import-registry envelopes to the format namespaces while retaining their four corpus-owned core envelopes.

For an uncatalogued policy, an activation row may add ``programme = { package = "packages/NAME", binary = "NAME" }`` with a tracked repository directory and a nonempty binary name to defer checking and interpretation of its ``path_counts`` or ``allowances`` rows to that repository's own programme, explicitly reported in ``deferred`` and ``deferred_policies`` beside ``clean``, which judges only the catalogued policies.

Deferral covers the activation row and its list only: the published linter still decodes every ``policy-*.toml`` document under ``.linter/`` and refuses a namespace outside ``class.linter.policy.``, so a repository programme keeps its own parameter documents in its package rather than in ``.linter/``.

The `lists.toml` document is indexed by owner and every list pairs with a live activation, so it must be rewritten when the owner set changes. The writer preserves the contents and position of deferred rows, retains active family containers, and removes stale catalogued entries. In either mode the retained envelope ends before an inline owner, so a canonical rewrite does not duplicate that owner key. Malformed source refuses without a write; strict command preflight still refuses stale pairs, which `rewrite_lists` can prune in the text it returns from an already compiled plan.

Activations are per owner, with one pair for each owner and policy.

## How to assign files to owners

The owner file lists both local and imported prefixes in ``owners``. Local owners take named ``partitions`` of this tree; imported owners instead use ``imports = [{ registry = ".linter/imports/example.toml", renames = { EXAMPLE = "EXAMPLE" } }]`` and cannot take a partition. An imported alias cannot claim a local package name, even when the optional owner naming file is absent or has an empty prefix. A registry path is repository-relative and may stand anywhere under the root; ``.linter/imports/`` is the snapshot convention. The loader reads each registry before a command runs and refuses unreadable or malformed files and unknown namespaces or major versions. For each kind used by an imported label, the import and this corpus must share an environment name when both declare names for that kind; ordinary and extension rows both count. A refusal names the registry, kind and both name sets. Change this corpus's kind declaration to share a name, or choose a compatible registry. Imported mints resolve citations but do not enter this tree's mint counts.

## Which Rust packages are checked

Discovery starts at the root `Cargo.toml`. It reads the root package and the members of `[workspace]`, including those outside `default-members`. It follows local dependencies of members in a workspace until it finds no new packages. It reads build, development and target tables too. Inherited paths start beside the workspace manifest. The root and literal members may have ignored or unstaged manifests. A glob match or a path dependency needs a selected manifest. Each file belongs to the deepest member directory containing it. The file’s partition still decides who receives a finding.

Use `*` and `?` within a directory name. A match needs a manifest. Brackets are literal. A recursive `**` causes `traversal_failure`. List those directories or use a pattern for each depth. An exclusion covers the directory and its descendants unless a literal member path also covers them. A leading `./` or a trailing slash makes no difference. The comparison leaves `..` unresolved. For example, `members = ["crates/*"]` lets `exclude = ["crates/demo"]` remove the package. Naming `crates/demo` as a member keeps it.

The [guide](../README.md#correct-a-test--secindexlintercorrect-a-test) explains which checks read comments, tests and constants.

## Which owners can cite each other

Self reach and reach to a crate-bearing root are supplied during reconciliation, so neither needs a ``may_cite`` row. Explicit rows restating either are refused; owners with no other manifest edges need no source row. A root is crate-bearing when it owns a workspace package, including a member of a virtual workspace. A crateless root still needs explicit reach rows, and sideways manifest edges must still be declared.

An imported owner is a crateless endpoint of the may-cite relation: a citing owner, including the root corpus's prose, needs an explicit ``may_cite`` row to reach it, and without one a resolved citation raises the ordinary ``unreached_import`` finding. It has no partition or manifest in the importing tree, so the reach reconciliation counts its declared edge as reach but does not compare that edge with a manifest dependency; the crate-bearing subrelation remains the one reconciled in both directions. The layer counters count an import from the root to any other owner as ``downward_imports``, including an admitted imported-owner citation, and an import between two non-root owners as ``sideways_imports``; imported mints resolve citations without entering this tree's mint count.

A local crateless owner's Markdown mints enter its declared owner's registry when ``labels.mints-well-formed`` is activated, and a prefixed citation resolves there before an explicit ``may_cite`` row admits it; a sibling ``.md.j2`` template contributes no second mint.

## How to export labels

Without an export prefix, selecting one owner writes version one. With a prefix even one owner uses version two. ``superloop-lint export --root . --owner EXAMPLE --out labels.toml`` writes one local owner's labels in label order as deterministic TOML. Its ``namespace`` is ``class.linter.labels`` and its version identifies the format edition; an import under another namespace is refused with both the offending and expected namespaces. The ``source`` carries the owner and the exporting tree's full Git commit or ``unknown`` outside a checkout, ``kinds`` carries the declared environment, extension and reserved-kind relations, and each inline ``labels`` row names the label, its head, kind and repository-relative file. Unused kinds and reservation differences do not prevent an import.

Export refuses before writing if any selected label row would be malformed for the registry reader; the refusal names each invalid label, its file and the row's problem.

## How to write an outline

Enable `labels.outlines-conform` for the page that holds the table. Only rows on pages with the policy on count as coverage. `unclaimed_head` points to the first row tracking the document and tells you where to find the omitted heading.

Name each head once in `Head` and give its repository path in `Document`. Track all labelled heads in each document you name. Use double backticks for both cells and for the optional `Entry` label minted on this page.

For example, suppose `docs/guide.md` has just one labelled heading.

```text
## Setting up · `sec:guide:setup`
```

The outline can give both the heading and a summary.

```text
| Head | Document | Head title | Title |
| --- | --- | --- | --- |
| ``sec:guide:setup`` | ``docs/guide.md`` | Setting up | Setup |
```

`Head title` promises the written name, including any environment name such as **Rule (Setting up)**. Keep case, numbers, punctuation and quotes. Formatting and spacing do not count. In a `#` heading, the name ends at the first `·`. A label cited in a name is left out, but its parentheses stay. If the label kind differs from `sec` and the next paragraph opens with a bold name without its own label, use that name. An empty cell is reported. Use `Title` for your own words. For `stale_head_title`, prefer updating the cell because an allowance for the label also accepts later renames.

When the `assembly.md` of a declared publication has a row for one of its listed parts, add a tracking row for each labelled heading of every listed part on that page. `untracked_part` points to its `Part` row. For a selection, move the outline to another page. Rows for other documents do not count. A manifest without rows for its own parts is left alone. Edit the table yourself. Neither `fix` nor `project --write` updates it.

## How to restore missing parts

If an indexed parts directory is missing while the index still names parts inside it, restore the directory, include it in the checkout or stage its deletion with `git rm -r` and the directory name.

## How to read a burn report

The report's `burn.declared` counts the burn lists declared by activated migration policies, not the policies themselves, with one list per family and every family named in `burn.families`.

Every catalogued burn family accepts an optional ``exclude`` ABNF pattern beside ``prose`` and ``code`` on its owner table, including the root owner's table for a corpus-spanning census. The census subtracts exactly the matching paths before reading either surface, retains its derived owner-share exclusions, and reports both in ``burn.families[].excluded``. An exclusion belongs only to that policy; omitting it preserves the existing census, and a malformed pattern refuses the declaration.

A policy document copied from another corpus keeps that corpus's `prose`, `code`, and `exclude` surface paths until they are rewritten; when a burn policy censuses those paths, the report exposes them as `burn.families[].prose`, `burn.families[].code`, and `burn.families[].excluded`.

## How to mark exceptions as kept in a burn list

A path-count ratchet row may carry `kept = "reason"` when its occurrences are settled and retained, such as text a machine reads or prints. Its reason must contain non-whitespace text. The census still counts the file, and the ratchet still refuses growth above its ceiling and a stale ceiling above the census; lowering moves that ceiling to the census. Only debt accounting changes: the report retains `registered` and divides it into `kept` and `owed`, so zero `owed` obtained by marking rows remains visible as marking because `kept` is reported beside it.

## Where to put the owner in a TODO or FIXME

A notice header may carry one well-formed parenthesized ownership citation before or after its derived label, ahead of the summary colon. The citation stays out of the summary and derived name, remains visible to citation resolution, and survives the notice sweep. The sweep places the derived label before the ownership citation, including when the label was absent. Ordinary qualifiers retain their existing position after the marker; a citation inside the summary remains summary text.

## How the writer updates lists

The list writer removes the full assignment for stale dotted family and singleton keys. Before replacing a list file it parses the rendered TOML; an active dotted singleton that would duplicate a table refuses and leaves the source unchanged. A missing or unreadable source also refuses.

For copyright and licence see [the guide](../README.md#license--secindexlinterreadme-license).
