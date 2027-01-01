# Estate Label Linter · `guide:indexlinter:overview`

The estate's label-calculus linter for repository prose and source code.

Its contracts and conformance documents are in this repository's `docs/spec/` directory under their original labels. The shared machine-output specification remains in the tools repository.

Every result and stderr record names the running build in `identity`, including informational results and refusals before a normal report exists. Both `--version` and `-V` emit one JSON version record on stderr with a readable message and the same identity. The artifact measurement comes from the running image, not a neighbouring build record; execute-only installs retain their commands and report a null digest with reason `unreadable`. Platforms without a running-image handle report `no-running-image-handle`. Unverified source provenance is explicitly unknown. The public envelope is defined in the tools repository’s ``docs/spec/output.md``; adding identity changes neither clean calculations nor exit statuses.

When Python source is read, `runtime.python` names the implementation and version reported by the reader process, without a path. This is observed evidence separate from the build identity. An invocation that observes different readers refuses rather than attributing both to one interpreter; it publishes no result or success stamp. Non-Python operations need no interpreter and carry no runtime member. Build reports retain runtime evidence and remain byte-stable for equal input, build and runtime.

Copyright (c) 2026 Torrust project contributors. Licensed under GPL-3.0-or-later; see [LICENSE-CODE](../../LICENSE-CODE).

Declare the repository carrier explicitly at top level in `.linter/owners.toml` with `root_owner = "OWNER"`, replacing `OWNER` with a name registered in `owners`. A root-files partition alone does not declare the carrier; paths outside every partition use this explicit root owner for label attribution while partition coverage still reports them. Assembly publication checks use `assembly.publications-current`.

An optional top-level `nested = [{ owner = "EXAMPLES", root = "docs/examples", reason = "Fictional instance tree checked as its own corpus" }]` row in `.linter/owners.toml` names a registered owner, a normalized relative directory inside its partitions containing a tracked `.linter/owners.toml` and a loadable `.linter/` snapshot, and a nonempty reason; the configuration report lists these rows.

Source evidence is compiled into the executable. `source_tree` identifies the checked commit's tree so equal public source can be recognized across different commit histories; it excludes dirty edits. Cargo observes clean, dirty or unknown source; `SUPERLOOP_LINT_RELEASE_TAG` requests release identity for a matching clean-HEAD tag, and `SUPERLOOP_LINT_PUBLIC_COMMIT` can supply an explicitly checked public commit. Source archives without Git can build with unknown identity but cannot verify an explicit commit claim. Neither variable is read by the running linter. Use the ignored `target/` directory for in-tree output; arbitrary unignored output still counts as dirty. The build observer watches Git metadata and indexed or existing nonignored files, excluding generated output. Newly created untracked files are observed on the next build-script run; they do not relabel an existing executable.

Build and install this standalone linter using the [repository release procedure](../../README.md#build-and-install-a-release). When qualifying a tools release, keep its `superloop-pack` cut compatible with the linter's identity envelope and strict citation-sites reader.

## First check · `sec:indexlinter:first-check`

Run `superloop-lint check --help` for the setup entry point. The examples below use a POSIX shell and run from the project directory throughout. Put `superloop-lint`, Git and Python 3 on PATH. Selected Python tests need an interpreter that supports isolated mode, string AST constants, end positions and the syntax under inspection. See [Python test reading](#python-test-reading).

The linter runs Git to read revisions, list tracked paths and check the working tree for changes. It uses `rev-parse`, NUL-separated `ls-files`, `config` and `status`, with optional locks, hooks, the file system monitor, submodule recursion and lazy fetching disabled. It runs Python to read selected tests as described above. The tests also use Git to create repositories and call `sh`, `bash` and `mkfifo`.

The first command creates a new temporary directory. Stay there for the demonstration. This example tracks one Rust package, writes its test matrix, then checks the result.

```sh
demo=$(mktemp -d) && cd "$demo" || exit 1
git init -q
mkdir -p .linter src
cat > Cargo.toml <<'EOF'
[package]
name = "demo"
version = "0.1.0"
edition = "2021"
EOF
cat > src/lib.rs <<'EOF'
/// Doubles a small number.
pub fn twice(n: u8) -> u16 { u16::from(n) * 2 }

/// The double of three is six.
/// ´test:unit:double-three´
#[test]
fn double_three() { assert_eq!(twice(3), 6); }
EOF
cat > .linter/shape.toml <<'EOF'
namespace = "org.example.linter.shape"
version = [1, 0, 0]
universe = "git-tracked"
ignore = []
EOF
cat > .linter/owners.toml <<'EOF'
namespace = "org.example.linter.owners"
version = [1, 0, 0]
root_owner = "DEMO"
owners = ["DEMO"]
partitions = [{ name = "all", owner = "DEMO", pattern = '*PATHCHAR' }]
may_cite = []
EOF
cat > .linter/environments.toml <<'EOF'
namespace = "org.example.linter.environments"
version = [1, 0, 0]
reserved_kinds = ["test"]
reserved_extensions = []
environments = [{ environment = "Section", kind = "sec" }, { environment = "Table", kind = "tab" }]
extensions = []
EOF
cat > .linter/policies.toml <<'EOF'
namespace = "org.example.linter.policies"
version = [1, 0, 0]
policies = [
  { owner = "DEMO", policy = "labels.mints-well-formed" },
  { owner = "DEMO", policy = "profile.tests-conform" },
  { owner = "DEMO", policy = "projection.test-matrices-current" },
]
omitted_label_checks = [{ owners = ["DEMO"], policies = ["labels.mints-unique", "labels.mints-kind-conform", "labels.citations-local-resolve", "labels.citations-import-form", "labels.citations-imported-resolve", "labels.citations-layer-conform", "labels.generated-regions-conform"] }]
EOF
cat > .linter/lists.toml <<'EOF'
namespace = "class.linter.lists"
version = [1, 0, 0]
[DEMO."labels.mints-well-formed"]
allowances = []
[DEMO."profile.tests-conform"]
allowances = []
[DEMO."projection.test-matrices-current"]
allowances = []
EOF
git add .linter Cargo.toml src/lib.rs
created=$(mktemp)
superloop-lint project --root . --write >"$created"
git add src/README.md
git -c user.name=Demo -c user.email=demo@example.org -c commit.gpgsign=false commit -qm "Start the example"
result=$(mktemp)
superloop-lint check --root . >"$result"
check_exit=$?
echo "$check_exit"
if [ "$check_exit" = 0 ] || [ "$check_exit" = 3 ]; then
  python3 -c 'import json, sys
print(json.load(sys.stdin)["failures"])' <"$result"
fi
```

Expect two zeroes, the exit status and the number of failures. The five tracked declaration files in `.linter` answer five questions. Shape selects the files. Owners assigns each path to one partition and names the root carrier. The environment file maps document heads to label kinds. The policy file activates checks by owner. Each activation needs its own table in the lists file. In a partition, `*PATHCHAR` matches zero or more path characters, including slashes, spaces and non-ASCII bytes. Git must know the new paths before the check can see them.

**In an existing project**, stay in the same shell and return to your project’s root. If it has no declarations, copy just the five TOML files from the example’s `.linter` directory.

```sh
mkdir -p .linter && cp "$demo"/.linter/*.toml .linter/
```

Keep your package manifest and sources. Replace `DEMO` in owners, policies and lists with one uppercase owner name. In shape, keep the tracked universe. If no check should read vendored files, replace `ignore = []` in `.linter/shape.toml` with this row.

```toml
ignore = [{ name = "vendored", pattern = '%s"vendor/" *PATHCHAR' }]
```

In owners, give that owner the whole tree with `*PATHCHAR`. Keep the environment file as written for ordinary Markdown.

DEMO names the seven checks it leaves off so you can see what a passing result covers. Owners that leave off the same checks can share a row. Remove each check as you enable it. Remove the owner when all seven are on. An allowance requires an active owner and policy pair.

To start with syntax alone, keep the omissions row and the syntax activation with its list table. Stage the declarations and any new files you want checked. Run `check` as above. Each owner and policy together form a maintenance pair. To keep today’s eligible findings temporarily, inspect the audit, append only for that pair and review the diff before committing it.

```sh
audit=$(mktemp)
superloop-lint burn --audit --owner DEMO --policy labels.mints-well-formed >"$audit"
cat "$audit"
```

If you approve the remaining exceptions, run the following commands with your owner name. Repair any finding that the policy cannot admit.

```sh
accepted=$(mktemp)
superloop-lint burn --append --owner DEMO --policy labels.mints-well-formed >"$accepted"
git diff -- .linter/lists.toml
cat "$accepted"
```

### Choose a policy · `sec:indexlinter:choose-a-policy`

Add the activation to `.linter/policies.toml` and the matching owner and policy table to `.linter/lists.toml`. For a policy that admits typed exceptions, start its table with `allowances = []`. The table shows prerequisites for the same owner.

|Policy|What it checks|Requires|
|------|--------------|--------|
|`labels.mints-well-formed`|Label syntax|None|
|`profile.tests-conform`|Derived test labels|`labels.mints-well-formed`|
|`projection.test-matrices-current`|Folder test tables|`profile.tests-conform`|
|`projection.test-indexes-current`|In-file test tables|`profile.tests-conform`|
|`profile.claims-conform`|Test statements|`labels.mints-well-formed` and `profile.tests-conform`|

### Read a refusal · `sec:indexlinter:read-a-refusal`

Keep the report outside the checkout. Use a fresh file for each invocation, even for previews. You can run a repair in a terminal. Direct mode prints JSON there and the last observation on standard error ends with the command outcome and exit status. If you passed `--root`, edit paths relative to that directory. Otherwise the command uses the current directory. Run suggested argument arrays from the directory in which you ran the original command.

- Exit 0 means the check passed. Inspect warnings in the report.
- Exit 1 means the command could not answer. Read the JSON lines on stderr. For a missing declaration directory, select the directory containing `.linter` or create the five files above.
- Exit 2 means the arguments were refused. Read the command’s help.
- Exit 3 means the check completed with failures. Read `findings` in the report. Start with the file and location in the first message.

A refusal on stderr puts its advice in `fields.repair`. For a finding with `repair.kind` equal to `edit`, make the change in the message. If the text is absent, the diagnosis itself gives the edit. An optional `preview_argv` previews a follow-up writer. For `command`, run `argv` directly. For `accept`, first read the whole selected maintenance pair. Both arrays start with the executable. For `none`, inspect the reported input before choosing an edit. Keep each argument intact, including spaces in paths. A build can publish a stable report and an empty success stamp together with `--write-report FILE --write-stamp FILE`. A failing verdict still publishes its report. Only success refreshes the stamp.

### Correct a test · `sec:indexlinter:correct-a-test`

The first two lines below rename `double_three` to `twice_three`. To fix the label manually, check after the rename. Replace just the final documentation line with `/// ´test:unit:twice-three´`. The delimiters are acute accents. Keep the sentence above it. To try the sweep, leave the old label in place after renaming the function. Stage the rename so you can undo just the sweep. In a real project, stage only the intended changes. Review which files the preview covers. The writer can fix some sites while refusing others. Inspect the diff, repeat the check and repair any remaining sites.

```sh
sed 's/fn double_three/fn twice_three/' src/lib.rs >src/new.rs
mv src/new.rs src/lib.rs
git add src/lib.rs
preview=$(mktemp)
superloop-lint fix --profile test --root . >"$preview"
python3 -c 'import json, sys
for row in json.load(sys.stdin)["findings"]:
    print(row["message"])' <"$preview"
cat "$preview"
```

After reviewing the preview, apply the sweep. The check can exit 3 because the rename left the generated matrix stale. Follow the next section to refresh it.

```sh
changes=$(mktemp)
superloop-lint fix --profile test --root . --write >"$changes"
git diff
result=$(mktemp)
superloop-lint check --root . >"$result"
python3 -c 'import json, sys
for row in json.load(sys.stdin)["findings"]:
    print(row["message"])' <"$result"
```

If you meant a different test, check its documented label before editing the citation. Pass `--allow-dirty` to `fix` only if you intend to review a mixed diff. To reduce a limit after fixing the listed sites, use `burn --audit` for the same owner and policy and review the proposed reduction before running `burn --write`.

A policy applies to a file when the owner of the file you would edit to fix the finding has activated that policy. The linter reads comments in Rust sources and Python tests for every owner. Near misses, unclosed commentary fences, malformed commentary citations and unwarranted commentary mints belong to `labels.mints-well-formed`. Citations and generated occurrences belong to their respective policies. An incomplete read still blocks answers that need it. Remove a check’s name from `omitted_label_checks` and run `check`. It prints the rows and tables to add. A package can contain files with different owners. Enable test, claim and to-do checks for the owner of the source file. Enable the folder matrix for the owner of its README. Tests in other owners’ files still supply rows. A name such as `parses_URL` gives no label. The matrix counts tests it leaves out for this reason. The source owner can rename the test to `parses_url` and add its label.

In `check`, each profile counts files and items whose file owner enabled that profile. Pin counts cover files whose owner enabled the pin check. Coverage counts all covered tests and their claims, including those in files where the checks are off.

With `profile.tests-conform`, `check` looks for tests outside the selected files. Rust functions count when an attribute path ends in the segment `test`, as in `#[tokio::test]`. Each qualifying function counts once. For example, `#[rstest] fn doubles(#[case] n: u8) { assert_eq!(n + n, 2 * n); }` contributes no test. A Rust file that does not parse is passed over without a finding. While a workspace manifest has a fault, `check` does not look for unread tests. If an owner has no selected Rust file, `unread_tests` names one example and counts the others. Otherwise each omitted Rust test file gets its own finding. Move tests under `src/` or `tests/` in a package the root manifest includes. For a nested workspace, running beside its manifest requires its own configuration and covers only that tree.

In `as-written`, `check` does not look for unread tests while a folder cannot be read. For Python, `check` reports one example and a count only when an owner has files named `test_*.py` or `*_test.py` and no Python test file was selected. It checks these names without starting Python. Rename helpers or move tests under `ci/` or `tests/` with the prefix `test_`.

An allowance names the example path and counts all files it represents. A larger group exceeds the allowance. Review the whole owner and policy before accepting growth with `superloop-lint burn --append --owner OWNER --policy profile.tests-conform`. When the example changes, review the new path and retire unused capacity with `burn --write`. Restore access to unreadable files first.

### Choose label checks

Update every copy of the linter before adding `omitted_label_checks`. To read the edits without JSON escapes, run

```sh
superloop-lint check --root . | python3 -c 'import json, sys
for f in json.load(sys.stdin)["findings"]:
    if f["code"] == "omitted_label_checks": print(f["message"], "\n")'
```

|Check|What it checks|
|-----|--------------|
|`labels.mints-unique`|A label has one definition in its owner.|
|`labels.mints-kind-conform`|Written labels respect reserved kinds.|
|`labels.citations-local-resolve`|Local citations reach a definition.|
|`labels.citations-import-form`|Imports stand in parentheses and name another owner.|
|`labels.citations-imported-resolve`|Imported citations resolve in the named owner.|
|`labels.citations-layer-conform`|Imports follow the declared dependency direction.|
|`labels.generated-regions-conform`|Generated regions cite labels correctly.|

### Refresh a matrix · `sec:indexlinter:refresh-a-matrix`

The package name supplies `demo`. Its `src` folder contributes unit tests. The writer creates `src/README.md` on request and derives this matrix from the test above.

```md
## Unit test matrix · `tab:demo:unit-test-matrix`

**Table (Unit test matrix)**

|Test|Area|Claim|
|----|----|-----|
|(`test:unit:double-three`)||The double of three is six.|
```

To cite the matrix in a Markdown paragraph, write ``(`tab:demo:unit-test-matrix`)``. After changing a name or folder level, check citations to the old label. Rows and cells must match in order. Cell padding, outer pipes and delimiter width or alignment can vary. Keep tabs out of the delimiter. If the README is missing, `project --write` can bootstrap it. Track it and any new parts before rechecking. Write ``\|`` for a literal pipe even inside a code span in a table cell. The checker compares indexes and pins byte for byte.

Preview by omitting `--write`. Review the preview before regenerating. Assembly applies to projects declaring parts.

```sh
preview=$(mktemp)
superloop-lint project --root . >"$preview"
cat "$preview"
changes=$(mktemp)
superloop-lint project --root . --write >"$changes"
git diff
assembly=$(mktemp)
superloop-lint assemble --root . >"$assembly"
cat "$assembly"
result=$(mktemp)
superloop-lint check --root . >"$result"
cat "$result"
```

## Overview · `sec:indexlinter:readme-overview`

Configuration discovery lists `.linter/` once and refuses a directory or entry read error with its location. Restore access and rerun the command; an unreadable entry is never treated as an absent declaration. Unknown entry names are reported in sorted order.

This package is the checker the label calculus names as its gate. It reads the corpus's authored prose, Rust sources and selected Python test sources, harvests every mint into its owner's registry, resolves every citation against those registries, validates every environment head against the kind registry read from the record's own tables, and reports what does not hold. Beside the gate it runs the inventory profiles for tests, to-do notices and declared constants, the claim census of the test documentation policy, the burn registers that ratchet a migration down to zero, and three generated surfaces — ADR-T-017's two projections, the in-file test index and per-folder test matrix, plus ADR-T-018's constant pins — which it verifies against their derived content and rewrites on request. Indexes compare bytes after line ending conversion and constant pins compare trimmed documentation lines; folder matrices ignore table-cell padding, optional outer pipes, and valid delimiter width or alignment while keeping cell content, row order and row count exact. Equivalent matrix layouts are preserved by the writer.

Matrix freshness derives names from full package names when the optional owner-names document is absent. A governed package whose name cannot derive a label owner reports `underivable_package_name`. A present document must contain exactly one text `name-prefix-ignore` entry; malformed naming inputs refuse configuration even without matrix activation. Matrix writing can create a folder README or append to one without a matrix, and repairing a wrong matrix level can rename its label and require citation edits.

Test indexes retain linked rows. An absent crate-root `src/lib.rs` index stays absent because links to test functions cannot resolve in Rustdoc; new indexes in other sources follow the module documentation after a license header.

A test statement is the introductory text before the first trimmed `# ` heading, excluding blank lines and lines holding only label occurrences of any kind, with or without an owner in brackets, one or several. `profile.claims-conform` reports a covered test that has neither a statement nor a citation of another test's claim. The statement appears in the index and folder matrix even when the test has no claim label. A citation occupies the cell in place of a local statement. Section headings and their bodies remain in source documentation but do not enter the cell.

Keep a cited label on a line with words when those words belong to the statement; a line holding only a label is omitted when the statement is read.

The commands divide by whether they judge. The check, the assembly, the burn census, the Meson graph census, the projection verification, `fmt --check` and the fix sweep exit 3 when their reports carry failures or, for formatter check, files that would change; formatter write mode likewise exits 3 when it records a rejection, while successfully applying guarded changes exits zero. The report, the coverage and the shape commands describe and exit zero however long their listings run, because a mint nobody cites, a promise nobody has kept and a long environment are all ordinary and none of them is a defect.

Formatter compatibility: a Markdown writer refusal is `serialization_failure`, replacing its former `source_parse_failure` classification. It first says the file was not changed, then names the block's starting line and a zero-width `input_range` at its known byte start. Before recovery advice, a lossless-spelling refusal names the first differing input event in the preferred rendering when available, without document text, and asks the author to reduce a copy to the smallest excerpt that still refuses, with the same writer detail, and share only non-private content with whoever supplied the build, together with its build record's source commit and binary SHA-256. The package declares no public issue route; a self-builder uses the excerpt as a test case for the Markdown writer in ``packages/pulldown-cmark-to-cmark``. A public repository or issue/contact metadata declaration needs the package owner's actual destination, not an invented maintainer address. Footnote context is supplied before serialization so ordinary blocks keep independent spellings and locations. Reference-dependent lists can still retain later blocks; the diagnostic states this limitation only after an actual deferral, and the start is not an identified offending cell. Ambiguous table-header and table-row refusals retain `source_parse_failure`, name the row's line and give its content byte range excluding CR and LF. All locations refer to the complete original file, including overlay slots. An integrity-guard refusal says the document is valid Markdown and directs a self-builder to a regression test in ``packages/superloop-lint/src/fmt.rs``; other readers can report a non-private excerpt with the build record's source commit and binary SHA-256. A rejected file is never overwritten, and the remaining files are still processed; the output contract defines the categories and unchanged statuses (``rule:output:linter-findings-status``).

Every judging command result carries its wall time as top-level `elapsed_micros`, and its completion log line carries the same wall.

Package attribution follows the declared partition's attribution of the package manifest, uses the declared root owner for the root package and carrier, and falls back to package-derived ownership only for uncovered packages. Test, claim and to-do checks, and the test and to-do fixes, select each file by its own owner.

```sh
superloop-lint check --root . >"$(mktemp)"
superloop-lint coverage --root . >"$(mktemp)"
superloop-lint project --root . --write >"$(mktemp)"
```

## Declared TOML citations

Activate `labels.data-citations` for the file's owner and declare selected literal TOML files in `.linter/policy-data-citations.toml`. For example, a deployment edge can carry `endpoint = "PROJECTA::req:site:one"` inside `edges = [{ endpoint = "..." }]`:

Add `{ owner = "PROJECTA", policy = "labels.data-citations" }` to `.linter/policies.toml`. The same owner also activates `labels.citations-local-resolve` and `labels.citations-imported-resolve`; the declared root owner activates `owners.reach-conform`. Keep those policies' own prerequisites active as required by the catalogue. Add this table to `.linter/lists.toml` even when there are no allowances:

```toml
[PROJECTA."labels.data-citations"]
allowances = []
```

Then declare the selected values:

```toml
namespace = "class.linter.policy.labels.data-citations"
version = [1, 0, 0]

[set.toml-citation]
endpoints = { segments = [{ key = "edges" }, { each = true }, { key = "endpoint" }] }

[owners.PROJECTA.toml-citation]
include = [{ name = "deployment-edges", toml-citation = "endpoints", pattern = '%s"docs/deployment-edges.toml"' }]
```

Only selected whole string values are citations; surrounding metadata and other TOML strings are untouched. A selected address has the form `OWNER::kind:area:slug` and resolves with prose reach. `key` names a decoded key, `index` selects one zero-based array element, and `each` selects existing array elements. A missing key, empty selection, ignored or absent file, malformed value, and unresolved address receive separate findings. Removing an element from an `each` array leaves no site to check for that deleted element; the declaration does not enforce array membership. Citation-sites export includes resolved TOML sites, while graph edge and orphan counts still measure citations from minted sources. A label cited only from TOML can therefore remain a graph orphan; reverse lookup lists the TOML file and key path with no source mint.

A data-citation allowance names the finding kind and the selected label or other tabled subject fields. Renaming a selecting entry can change that subject; review the new finding before generating a replacement allowance.

## Refused patterns

Activate `labels.mints-well-formed` and `labels.refused-patterns` for an owner in `.linter/policies.toml`. Select one entry in `.linter/policy-refused.toml`:

```toml
namespace = "class.linter.policy.labels.refused-patterns"
version = [1, 0, 0]

[set.refused.abstract]
classes = ["date", "commit-id", "path", "relative-link"]
path_roots = ["src", "docs"]
file_suffixes = ["rs", "md", "toml"]
words = ["/home", "/var/home"]
patterns = [{ name = "compiler-code", pattern = '%s"E0" 3DIGIT' }]

[owners.PROJECTA.refused]
use = "abstract"
```

Add ``[PROJECTA."labels.refused-patterns"]`` with ``allowances = []`` to ``.linter/lists.toml``. These words match literal roots. A placeholder such as ``/home/NAME`` and a query such as ``?folder=/var/home`` can both count. Use a portable example such as ``~/notes`` where possible. If one mention of the first root must stay, review the entire owner’s matches. With only that occurrence left, append records the following table.

```toml
[PROJECTA."labels.refused-patterns"]
allowances = [{ finding = "refused_word", text = "/home", maximum = 1 }]
```

```sh
superloop-lint burn --audit --owner PROJECTA --policy labels.refused-patterns >"$(mktemp)"
superloop-lint burn --append --owner PROJECTA --policy labels.refused-patterns >"$(mktemp)"
```

The count covers the whole owner. Review the diff for other increases. A `refused_pattern` row also names `pattern`. A maintenance write lowers or removes stale capacity after complete observation. The policy reads participating Markdown prose, including unlabelled text, table cells, blockquotes, single-backtick text and relative links.

The finding codes are `refused_date`, `refused_commit_id`, `refused_path`, `refused_relative_link`, `refused_word` and `refused_pattern`. Fenced and indented code, double-backtick displays, label mints and citations, documentation comments and imported owners are outside this policy; family-keyed allowance lists are unavailable. Dates use title-case English months without a trailing abbreviation period, `YYYY-MM-DD` optionally followed by `T` and `HH:MM[:SS[.fraction]]Z`, or a standalone UTC time of that shape. Commit ids require lowercase hexadecimal with at least one `a`–`f`; bare ids must be 40 characters. A token of one digit `1`–`9`, one lowercase `e`, then one or more digits is treated as a normalized scientific-notation numeral in both forms. Actual commit ids of that exact shape, along with all-digit and uppercase ids, are accepted false negatives. Ids with leading zeros or a multi-digit mantissa, such as `00415e3`, still match. A dotted token with at least three identifier-shaped components is conservatively excluded without a slash or explicit relative prefix. Bare wildcard globs such as `*.md` are excluded, while a bracketed filename such as `foo[1].rs` remains a path candidate because brackets can be literal filename characters. Named ABNF patterns match whole letter, digit and underscore components, not punctuation-bearing tokens.

Recognition does not join prose across emphasis, links or code spans. Words inside bare URLs can count, while prose tokens such as `spec.md#framing` and `Cargo.toml's` can be missed. Each occurrence of a reference-style link counts separately. Email autolinks are addresses, so they do not count as relative links.

## Python test reading · `sec:indexlinter:python-test-reading`

The label graph reads selected Python test files to derive labels and find citations even when their owner activates no test profile. The test profile decides which of those tests are *judged* for inventory conformance; omitting it does not prevent reading. A separate owner partition and `non_participating` also leave the files readable. A global corpus ignore removes a file before partitioning and therefore keeps it out of Python reading, but also removes it from every other check. The corpus may be Git tracked, tracked exclusive or as written; Python selection is applied to its surviving, attributed paths.

For each path, selection strips the deepest containing workspace package directory, if any, or uses the repository root as its base. The remaining path must have `ci` or `tests` as its first component, a basename beginning `test_`, and the exact lowercase `.py` extension. Thus `packages/demo/tests/test_build.py` qualifies when `packages/demo` is a workspace package, whereas `scripts/test_build.py`, `ci/build_test.py` and `ci_extra/test_build.py` do not. An owner partition root does not replace the package or repository base.

The reader parses source without importing or executing it. It counts ordinary and async `test_` functions, including methods and definitions behind syntactic control flow, but excludes functions nested beneath another function. It does not ask a test framework what it would collect. Every selected Python test currently has the `integration` class. Its label retains the entire function name and replaces underscores with hyphens: `test_build_ok` derives `´test:integration:test-build-ok´`. Bare function names collide within an owner, including across files, classes and Rust tests. A collision, or a name whose derived label fails the label grammar, requires the author to choose a different function name; the linter does not guess one.

Put the complete label alone on the last nonblank *logical* line of the decoded docstring, the string literal that is the function's first statement. The delimiters in the label below are acute accents, not apostrophes or backticks. A claim, if authored, stands immediately above the test label.

```python
def test_build_ok():
    """Checks a successful build.

    ´test:integration:test-build-ok´
    """
    pass
```

Set `SUPERLOOP_LINT_PYTHON` to one executable name or path. Spaces are part of the name. An empty value, a missing program or a program that fails the probe stops selection. Leave the variable unset to try `python3` on `PATH`, then `python` if the first command cannot start. On Windows the automatic search also tries `python` if `python3` gives no probe reply, as a Microsoft Store placeholder can do. A command that answers the probe must meet the requirements below. The first Python read selects the interpreter for the process, including repairs and their verification.

Python reading requires a working Python interpreter that supports isolated mode, string-valued AST constants, source end positions and the reader's JSON protocol. It uses only Python's standard library; corpus dependencies and test framework installation are unnecessary. The interpreter must understand the source syntax in the files the command reads. A failed census or citation read stops publication with the source path and reader cause; repair the reader and retry. A syntax error returned by a working reader remains an ordinary source finding. Burn maintenance skips an affected allowance pair, publishes its result and exits 3 after a late citation read failure; it needs Python when Python tests are selected. Plain `burn` needs no interpreter. In particular, `fix --profile test` reads only sources whose owners activate `profile.tests-conform`.

`superloop-lint fix --profile test --root ROOT` previews a Python docstring sweep; `--write` applies it after staging your changes. A workspace discovery failure holds all Python edits. A failed test census holds Python edits for the affected owner because another file can hide a duplicate name. It leaves an already correct site byte-identical, even if its quote spelling is outside the writer's subset. It inserts a triple-double-quoted first-statement docstring in a block suite with none, adds a label line to an ordinary multiline triple-quoted docstring with a reliable source map, and replaces a wrong sole test attestation only when that final line is physically isolated. It refuses an earlier misplaced test attestation, a one-line docstring needing expansion, a one-line suite, prefixed or concatenated strings, ambiguous source spans, and a final line mixing a test label with authored words. A final line with one claim occurrence beside ordinary words keeps those words and receives the new label below. The finding names the expected label and the precise limitation. Before writing, it rereads the candidate and checks test identities and expected labels, code outside docstrings, every unedited docstring's value, and the edited docstring's authored lines after removing the new label and separator or checking the replaced sole attestation. If any candidate edit is rejected, the entire file stays unchanged; repairable sites in other files still proceed. Its report keeps correct sites unchanged and earlier local refusals intact, while each tentative edit becomes a refusal naming the file's cause and that site's expected label.

If `fmt` cannot inspect, list, read or write a path, it continues with the others and exits 3 with a report. A folder can appear in `rejected`. In write mode `changed` lists completed edits. Check mode lists proposed edits without trying to write. An explicit link, special file or file with the wrong extension stops the request before edits with exit 1.

After a failed write to an existing file, `fmt`, `project`, `fix` and `assemble` check the saved text against the file, try to put it back if needed and check again. Keep a good copy. Termination, concurrent edits or a second disk failure can leave a partial file.

For each file that would change, `fmt --check` gives the first differing line and the repair command. In JSON, `changed[].line` counts from one and `changed[].repair.argv` gives the words to run from the same directory. On Windows, if a name contains a percent sign, a dollar sign or a backtick, pass the words from `repair.argv` directly to the program to avoid shell expansion. If a path cannot be represented in UTF-8, the report omits the command so that a replacement character cannot redirect the edit. Check mode keeps the file untouched. Markdown formatting, publication and generated test regions accept LF and CRLF. Project writers leave unchanged leading and trailing lines byte for byte. Lines in between take the first line ending in the destination. A new file or a file without a line ending uses LF.

## Judging command output · `sec:indexlinter:judging-command-output`

`check --root ROOT`, `project --root ROOT`, `assemble --root ROOT`, `fmt --check PATH...` and `census --root ROOT --declared FILE --excluded FILE --pattern REGEX [--required FILE]` have direct mode when neither output flag is present: their JSON report goes to standard output, including at a terminal. With `--write-report FILE --write-stamp FILE`, they use build mode: the JSON report is published atomically and compare-if-changed, then an empty success stamp is touched; standard output stays empty. A completed verdict with failures exits 3, publishes its report and leaves the stamp untouched. A lone output flag is a usage error, and an existing nonempty stamp is refused without changing its bytes. Check build reports omit measured wall time so equal results keep equal bytes.

`project --write`, `assemble --write` and `fmt` without `--check` write sources and refuse the output pair. The informational `report`, `coverage` and `shape` commands take no output pair.

A refused configuration leaves stdout empty and exits 1. Each reported defect has one stderr JSON record. Its `message` and `refusal` name the file to edit relative to `--root`, or say that no single file is at fault; `file` carries the same address when one exists. Nested defects name the full child path, and a nested defect with no single file names its corpus. Command-line input paths keep the caller's spelling. The `kind` remains `the declared configuration is not a snapshot`. Completed checks still publish their usual JSON report.

Every `check` attempt except one that panics ends with one identified `kind: observation` JSON line on stderr after semantic publication has been attempted, even when tracing is disabled or the check refuses before a report. A usage error instead ends with an `unadmitted` observation. The bounded stage tree names entered work, inclusive elapsed nanoseconds, outcome and failure class. Seven actual-work counters are measured: running-image read attempts and bytes, label-carrier read attempts, successful files and bytes, read failures, and entered evaluator batches. Twelve further counter names are explicitly unmeasured; an absent stage means its work was not reached. Loss flags mark omitted detail. Default INFO also reports bounded coarse stage completions; these progress records are supplementary. Capture stderr as JSON lines and select the `observation` kind for the final account. Help, version and other commands retain their existing records. Library callers may wrap a check in `record_operation` and receive the observation beside its unchanged result without process output. The boundary and build separation are specified at (`[TOOLS-inv:output:observation-never-judges]`) and (`[TOOLS-inv:output:observation-stays-out-of-build-artifacts]`) in the tools repository’s ``docs/spec/output.md``.

Run `superloop-lint public-set --class included --out FILE` at the repository root or pass `--root DIR`. Git supplies the tracked names and `public-set.toml` selects them. Use `--class excluded` for the remaining names. On exit 0, FILE contains sorted root-relative UTF-8 paths, one per line. An empty class gives an empty file. Split the list only at line feeds. A tracked path can be missing from the checkout. A submodule counts as one path. Stage a new `public-set.toml` before listing paths. FILE may be new or an existing regular file. Its folder must exist and Git must not track FILE. The command replaces it in one rename. Standard output reports `class`, `paths` (the count written) and `findings` as JSON.

Exit 3 leaves FILE alone and reports zero paths and the problems to fix, including a missing tracked manifest. Exit 1 means Git, the manifest or the output was unavailable. Exit 2 means the arguments need correction. Use the file only after exit 0.

## Meson graph census · `sec:indexlinter:meson-graph-census`

`superloop-lint census --root ROOT --declared FILE --excluded FILE --pattern REGEX [--required FILE]` audits the two newline-delimited repository-relative path lists and a Rust regex against the tracked-exclusive corpus; the optional TOML contract has a version array and rows carrying exactly `path`, `purpose`, `required` and `template`, and it lists required files, directory paths ending in `/` that must contain a tracked regular file, and last-component `*` patterns, while rows with `required = false` are ignored. It refuses an unlisted tracked path (`missing_path`), an untracked checkout path outside the shape's ignore rows (`untracked_path`), a missing tracked checkout path (`missing_tracked_path`), a stale declared or excluded path (`stale_declared_path`, `stale_excluded_path`), a declared path also matched by the pattern (`declared_pattern_overlap`), a repeated declared path (`duplicate_declared_path`), an index mode other than 100644 or 100755 (`invalid_tracked_mode`), a traversal failure (`traversal_failure`), a missing required file or directory (`missing_required_path`), an unmatched required pattern (`unmatched_required_pattern`), an invalid required list (`invalid_required_list`), and a required pattern with more than one `*` or a `*` outside its last component (`invalid_required_pattern`). The report names each refusal, and any refusal exits 3. In a Meson project, Meson writes the two list files from its explicit graph lists at configuration; the census reads them on every build, including when no declared input changed.

## Public-pack burn contract · `sec:indexlinter:public-pack-burn-contract`

Literal candidate offsets and the optional ASCII-letter boundary behavior follow the library contract (`[SUPERLOOPBYTEMATCH-guide:bytematch:literal-byte-matching]`). The linter supplies its declared values and surface policy; rejected boundary candidates remain eligible to reveal later overlapping occurrences.

The optional `public-pack.values-absent` policy declares one raw whole-file burn surface on its activating owner's table. Its keys follow the other policy documents: `surface` is an ABNF path pattern, `values` is a canonical repository-relative path, and optional `exclude` is an ABNF relation whose literal openings are path prefixes removed from this family alone. A minimal fictional declaration is:

```toml
namespace = "class.linter.policy.public-pack.values-absent"
version = [1, 0, 0]

[owners.PROJECTA]
surface = "*VCHAR"
values = "local/linter/example-burn.toml"
exclude = '%s"local" [ "/" *VCHAR ]'
```

The selected document is TOML with one non-empty `values` array. Every entry has exactly `value`, a non-empty string, and `match`, either `substring` or `identifier`:

```toml
values = [
  { value = "sagofink", match = "identifier" },
  { value = "example-loop", match = "substring" },
]
```

Normal mode requires that repository document and refuses the command when it is absent, unreadable, malformed, or empty. For an extracted tree, the global `--public-pack` flag selects superloop-pack snapshot mode; if the repository document is absent, `--burn-input PATH` supplies its read-only replacement and must resolve outside the repository. `--burn-input` is invalid without `--public-pack`, while superloop-pack mode needs it only when an activated family has lost its repository document:

```sh
superloop-lint --public-pack --burn-input /read-only/example-burn.toml check --root extracted
```

An owner may explicitly add `activation = "public-pack"` to this policy's table. Normal mode then validates the declaration without reading the private values document or emitting a measured external family. Public-pack mode retains the non-empty document requirement and outside-tree input validation. Omitting `activation` retains the normal-mode requirement above. The only accepted selector is `public-pack`; unknown owner fields, selections, selector values and selector types refuse even in normal mode. The closed owner vocabulary is `surface`, `values`, `exclude` and `activation`.

Substring mode matches at any byte position. Identifier mode matches only when neither immediately adjacent byte is an ASCII letter; starts, ends, digits, hyphens, underscores, at-signs, and every other non-letter are boundaries.

Both check and burn reports carry top-level `public_pack`. Their per-family burn objects retain the existing prose, code, exclusion, census, ratchet, and row fields; the external-value family additionally carries `declared`, the `substring`/`identifier` `mode` counts, `source` as the path actually read, and `source_kind` as `repository` or `external`. In a check report these objects are under `burn.families`; in a burn report they remain in the top-level `families` array.

## Writing a label in prose · `sec:indexlinter:writing-a-label-in-prose`

A single-backtick span holding a bare label and nothing else mints the label where it stands, so writing that bare span twice in participating prose creates a duplicate mint that the check refuses. Parentheses hugging the same span cite the label the owner minted elsewhere; when the span's interior brackets another owner's registered prefix before the label, those parentheses cite that owner's mint. An import-shaped span without those parentheses is reported rather than read as text. A doubled-delimiter span or a fenced block exhibits the label as text and makes neither a mint nor a citation. Any other span matching no occurrence form is ordinary text, so commands, paths and file names can use the same delimiters. Ordinary code spans and doubled-delimiter spans contribute their interior words to a heading's title or an opening bold run's name; occurrence spans, near misses and import-shaped spans do not. A bold run whose first word is in code font opens no head, even if later words could name an environment.

```md
The witness is minted at `sec:demo:witnesses`, cited at (`sec:demo:witnesses`), and exhibited at ``sec:demo:witnesses``.
```

In the worked line, the first span mints the witness where it stands, the parenthesised second span cites that mint without minting again, and the doubled-delimiter third span exhibits its spelling without making an occurrence. Standing in running prose, that first span would also be reported as a mint that heads nothing, because a mint pairs only with a heading or with a paragraph that opens on a bold environment name; a label is minted at its head and cited everywhere else. A second bare span of the same label anywhere in the owner's participating prose is reported as a duplicate mint; refer to it again with the parenthesised form.

Source comments use corresponding acute-delimited forms with the same reading at warranted mint positions and in citations; in a comment, a parenthesis carrying prose beside the label is a malformed citation and is reported rather than read as text, while in Markdown prose such a parenthesis does not hug the span, which therefore reads as a bare mint.

The cross-owner form is the bracketed prefix ``[OWNER-kind:area:slug]`` inside the citation's parentheses and single delimiters. A prefix comes from the owner's declaration, and the cited label must stand in that owner's registry; a retired label in an imported registry therefore fails as an unresolved citation.

## Publishing and importing owners

The adopted label calculus (`[ORCHESTRATION-lang:labels:label-language]`) permits owner tokens such as `POINT-DESIGN`: each segment begins with an ASCII uppercase letter and continues with uppercase letters or digits. In a bracketed citation, the owner ends at the first hyphen not followed by an uppercase letter (`[ORCHESTRATION-gram:labels:well-formed]`). The `::` data-citation form uses the same complete owner token.

Give `export` an existing folder and a regular file or a new name. It writes beside the register and replaces it in one rename. A new register follows the process umask. Replacement keeps the group and permission bits and preserves the owner when allowed. It breaks hard links and does not copy access lists. If the old register had an access list, its group may gain access, because the group bits then show the list's widest right. If the folder has a default access list, the new file takes it: people named there may gain access, and the register's group may lose it.

A producer can add `export_prefix = "POINT"` to `.linter/owners.toml` without changing the owners declaration's version `[1, 0, 0]`. Bare `export --out point.toml` then writes one version-two `class.linter.labels` registry for every local owner, including owners with no eligible labels. `export --owner DESIGN --out design.toml` writes a singleton version-two registry. The source lists the prefix, commit and sorted local owners; each label row names its local owner. Published names join the prefix and local name, such as `POINT-DESIGN`. Without `export_prefix`, the selected-owner command keeps its version-one bytes and report, while bare export refuses with status 1 and a usage observation. Unknown and imported selections also refuse with status 1.

For example, a consumer can import both `CONCEPT` and `DESIGN`, override the prefix, and give `CONCEPT` a shorter final name:

```toml
owners = ["APP", "DOCS", "OTHER-DESIGN"]
imports = [{ registry = ".linter/imports/point.toml", prefix = "OTHER", renames = { CONCEPT = "DOCS" } }]
may_cite = [{ owner = "APP", target = "DOCS" }, { owner = "APP", target = "OTHER-DESIGN" }]
```

The import brings in the whole source roster. `DOCS` is a complete rename; `OTHER-DESIGN` comes from the override and local name. Both effective names must be registered in `owners`. Unknown rename keys, missing registrations, collisions, malformed names and local partition, package or root-role claims refuse before a plan is returned. Import rows contain `registry`, optional `prefix` and optional `renames` keyed by exported local owner. An `owner` key refuses with conversion guidance: replace `{ owner = "X", registry = "…" }` with `{ registry = "…", renames = { X = "X" } }`. The identity rename keeps the assertion that the registry exports X; a bare registry row silently drops it. The new form accepts both version-one and version-two registries. Imported aliases refuse policy activation, `non_participating` and nested rows. Before conversion remove these attachments and corresponding list tables, including those in nested declarations and generator templates. Preserve owners registration and direct `may_cite` edges. The producer's `may_cite` edges are not imported; consumers grant direct reach separately for each effective owner.

## Head policy and document titles · `sec:indexlinter:head-policy`

`labels.mints-well-formed` reads label syntax; `labels.heads-conform` separately validates the heads in the activating owner's share. The head policy requires the same owner's `labels.mints-kind-conform`, which requires `labels.mints-well-formed`. An owner activating only mint well-formedness receives no head check.

Code-span words in a heading or recognized opening bold run belong to its written name and therefore to its head judgement. A division minting `sec` uses its format-supplied kind without a catalogue lookup; other divisions and bold heads answer for their written names, while a first-level document title answers under `Document`. Code font before a bold run prevents that run from opening a head. A bold run beginning with a code-font word also opens none, even when a plain catalogued word follows it.

A first-level Markdown heading is read as the environment `Document`, irrespective of its title words. The adopted base relation does not catalogue that environment. An owner checking document heads therefore needs a local extension row for each title genre it uses, such as `{ environment = "Document", kind = "guide" }` in the `extensions` array of ``.linter/environments.toml``. This repository declares `guide`, `plan`, `proposal`, `rec`, `reg`, `rep` and `spec` as document-title extensions. These rows extend the effective registry without changing the adopted base relation or imported registry compatibility.

## Allowance declarations · `sec:indexlinter:allowance-declarations`

By default, every declared owner with attributed Markdown sources, including the root and crateless owners, must activate ``labels.mints-well-formed`` with its paired list; otherwise configuration fails rather than silently omitting that owner's prose.

An optional top-level `non_participating = [{ owner = "UPSTREAM", reason = "Unchanged upstream archive" }]` relation in ``.linter/owners.toml`` exempts each named owner from label checks in prose and comments. Each row requires a unique registered owner and a nonempty reason, and that owner must activate no ``labels.*`` policy, including deferred policies. Its paths remain in the partition and census and in every other activated policy. Configuration reports list non-participating rows when present. This is an explicit declaration of upstream status, not a content-integrity attestation.

A declared nested corpus is another exemption from this owner's prose count, because its own snapshot is the evidence it is checked; only that owner's Markdown beneath the nested root is exempt, and its paths remain visible to all other policies.

Each activated owner-policy pair needs exactly one list in ``.linter/lists.toml``, using the policy's codec. A finding policy's empty list is `allowances = []`; a nonempty list contains readable subject rows:

```toml
namespace = "class.linter.lists"
version = [1, 0, 0]

[VENDOR."labels.citations-local-resolve"]
allowances = [
  { finding = "unresolved_citation_blocked_import", label = "rule:transport:framing", target_owner = "TRANSPORT", maximum = 1 },
]
```

The example shows the far owner on a blocked crossing. Each finding kind accepts its own exact subject fields and a positive `maximum`; the decoder identifies missing, surplus and malformed fields by owner, policy and row index. An activation's prerequisites must also be active with their own lists. Lists do not activate policies or bypass declaration refusal. Within an owner-policy pair, `check` counts emitted findings with the same kind and subject across the owner's partition. For `unread_tests` it counts the files each finding represents. The first `maximum` remain visible with `tolerated: true`; excess findings fail. A row whose maximum exceeds the complete current observation fails as `unused_allowance_capacity` and directs `burn --write`. Subjectless findings and freshness policies cannot be tolerated. The linter refuses fingerprint rows. Recover their reasons from history, replace the rows with an empty allowance list, then run `burn --audit` for that owner and policy and review each proposed exception. Family-keyed allowance tables with rows are refused. Unsupported allowance pairs retain their typed rows with an explanation; review and remove those rows by hand.

Run `superloop-lint burn --audit --root . --owner VENDOR --policy labels.citations-local-resolve` to preview both directions. `burn --append` adds missing subjects and raises low maxima to observed counts; `burn --write` lowers excess maxima and removes zero rows. The exact owner and policy selectors repeat as unions and intersect across selector types. Omit them to select all admitted pairs. Audit writes nothing. Incomplete pairs keep their rows with an explanation. Each mode emits one JSON result on stdout with selected pairs, coverage, comparisons, changes, unchanged totals, skipped pairs, family census, findings, directions and before/after list digests. Write directs remaining growth to append; append directs unused capacity to write and other defects to repair. Maintenance returns 0 when no failures remain, 3 with failing findings, 1 for runtime refusal and 2 for usage. No mode reads a stdin request or writes an output receipt.

Before `burn --write` replaces a list, it prints one JSON notice per removal on standard error. Read `message` for the policy, owner, row and advice. Review the previous count and the reason in `kept`. The notice carries the same `identity` as the result. A file read with no matches has `cause` set to `zero`. A path outside the selection has `cause` set to `not_selected` and `observed` set to null. In `check` and bare `burn` that stale row has a null `found`. If a notice fails, the list stays intact.

Restore an unread selected input before comparing its pair. If a listed path is still in the index but its prose or code setting selects nothing, check the policy file for a spelling mistake first. In an `as-written` archive, review a missing file’s row by hand. The row stays and the command exits 3. Other files are still compared and `--append` can add rows.

If a cited file moved, check the text that cites it. Move a row to a new owner by hand unless the family spans the corpus. After `git rm --cached` in `tracked-exclusive`, ignore or remove the remaining untracked file first.

## The corpus universe · `sec:indexlinter:the-corpus-universe`

`git-tracked` selects names from the index. It ignores untracked files. Readers report a selected file deleted locally. Restore it or stage its deletion. For a sparse checkout, include the file first. The linter reads any regular file present despite a sparse mark. The universe `as-written` takes checkout paths but does not inspect version control, so a file excluded by Git but not by the declared ignore relation can change the count between machines; `tracked-exclusive` takes the tracked base and holds the checkout to it after declared ignores, with `untracked_path` naming an uncovered checkout path and `missing_tracked_path` naming a tracked path absent from the checkout. An indexed row selected by a policy with no reader for that file holds the pair for manual review. A listed SPDX or interchange path still needs a regular file. Restore a missing file before checking its allowance. The tracked-exclusive walk ignores special files, which Git cannot store as tracked entries. A device or pipe replacing a tracked file is reported as `missing_tracked_path`; inspect that path's file type and restore the tracked file. A corpus that needs one declaration to give one number on every machine declares `tracked-exclusive`, because neither side can change unseen. A file outside a sparse checkout is reported as `traversal_failure` with the command that restores it.

## The area register · `sec:indexlinter:area-register`

Every claim this package mints names an area, and this register says what each area is for. The requirement it answers is ADR-T-017, The test documentation policy: an owner minting claims carries one register in its own prose, an entry per area, whose head prose states the stake — what is lost if claims of this area fail.

The stake is the one thing about an area that no census can compute and no individual claim states, because a claim says what the system does rather than why anyone should care that it does it. This owner is a peculiar case and the entries say so where it matters: because the package is the gate, the shallow answer for every area is that the gate stops meaning what it says, and the entries below are written to say instead what specifically stops being checkable and what a corpus would then quietly accumulate.

The areas are named after the modules that mint in them, with three exceptions worth knowing when a reader goes looking for the source: the owner area lives in the workspace-discovery module, the check area in the engine, and the report area is split across the finding taxonomy and the report envelope. That split makes the report area a genuine mixture, and the projection area — the largest here, covering two artefacts that share a staleness discipline and little else — is the clearest candidate for a split of its own. An unregistered area is a report line rather than a finding, so a claim minted in a new one is admitted and counted, and this register is what catches up.

**Section (adoption)** · `sec:indexlinter:area-adoption`

If this fails: the corpus loses its account of who owns what. Every resolution judgment runs through the signature, so a prefix mapping to no owner, or to two, decides whether an imported citation reaches a registry or reaches nothing — and a partition that leaves a source unowned quietly excuses that source from the calculus rather than failing it. Participation rides here too, and it now carries one datum rather than two: a document assembled from parts is read past, because its mints stand in the parts it was assembled from.

**Section (assembly)** · `sec:indexlinter:area-assembly`

If this fails: a document published from parts stops being those parts. Membership is checked both ways because the likely accident is writing a new part and forgetting to list it, which looks exactly like having finished; freshness is checked by exact byte comparison because a publication nobody republished is a document describing an older corpus. Lose either and a part is silently dropped from a publication, or an edited part sits unpublished indefinitely while the committed document reads plausibly and says something its own sources no longer say. The draft marker is the one deliberate suspension, and it suspends freshness alone.

If an indexed parts directory is missing while the index still names parts inside it, restore the directory, include it in the checkout or stage its deletion with `git rm -r` and the directory name.

**Section (burn)** · `sec:indexlinter:area-burn`

If this fails: the migration loses its ratchet. A register kept per file is what stops one document paying for another's regression, and it is checked in both directions, so a register allowed to overstate becomes a document about a corpus that no longer exists and the floor it was meant to be turns into a ceiling nobody has measured. The recognisers are the lint's own for the same reason: a census counting references its own way would drift from the gate's notion of what a reference is, and the tallies would keep falling while the debt stayed exactly where it was. Where a family censuses owner shares rather than the whole corpus, a register row is owned through the partition's attribution: when registering a crate as an owner re-cuts the partition, a row now attributed elsewhere makes the loader refuse the whole declaration, an audit names it as the `owner_path_mismatch` anomaly, and every append is refused while it stands, so the row leaves its former owner's table and the new owner records the debt by its own append, because silently following the re-cut would certify for the new owner debt it never counted.

A path-count ratchet row may carry `kept = "reason"` when its occurrences are settled and retained, such as text a machine reads or prints. Its reason must contain non-whitespace text. The census still counts the file, and the ratchet still refuses growth above its ceiling and a stale ceiling above the census; lowering moves that ceiling to the census. Only debt accounting changes: the report retains `registered` and divides it into `kept` and `owed`, so zero `owed` obtained by marking rows remains visible as marking because `kept` is reported beside it.

**Section (carrier)** · `sec:indexlinter:area-carrier`

If this fails: the checker judges a corpus that is not the one on disk. Everything downstream — minting, resolution, head validation — is drawn from whatever the carrier gathered, so a directory quietly skipped is a tree exempted from the calculus, and a document silently admitted is prose held to rules nobody meant it to meet. The distinction carrying the most weight is absence against unreadability: a tree that simply is not there costs nothing, while a tree that cannot be read must become a finding, because an unreadable corpus reported as an empty one passes every check there is.

**Section (census)** · `sec:indexlinter:area-census`

If this fails: the inventory stops being the tests that actually run. The census is read from the abstract syntax rather than from the bytes, so a test attribute inside a string literal, a macro body or a comment is never mistaken for the real thing, and files are enumerated rather than module declarations followed — the alternative visits one shared support module once per target and invents collisions that exist nowhere in the source. It also records the positions and indentation a later pass writes against, so an error here surfaces as a sweep laying lines in the wrong place rather than as a miscount.

**Section (check)** · `sec:indexlinter:area-check`

If this fails: a citation stops meaning that somebody said the thing. The two passes are kept strictly apart so that the order the corpus is traversed in decides nothing; resolution is total so that a label-shaped span reaching no mint fails rather than lapsing into text; and derived labels are seeded before the harvest so that prose citing a test breaks when the test is renamed instead of leaving a quiet lie behind. Weaken any of the three and the corpus goes on checking clean while accumulating references to statements nobody made, which is the exact condition the calculus exists to prevent. A declaration that activates nothing reports `nothing_governed` once beside any label-calculus findings, because the check still reads Rust files under src/ and tests/ in packages discovered through the root Cargo.toml and selected Python test files for the labels they derive and the citations they carry whatever is activated, while prose joins that harvest only for an owner activating `labels.mints-well-formed`; a declaration the loader refused receives no such report, because the command has already refused it rather than measured a corpus.

**Section (claim)** · `sec:indexlinter:area-claim`

If this fails: what a test establishes stops being written down where the test is. The claim is authored rather than derived, so nothing computes it and nothing recovers it once the placement rules stop holding: a claim below the derived label, sharing its line with other words, or stacked two to a comment is a statement the projections will render wrongly or not at all. Shared coverage rests on the mint-and-citation distinction, so losing that turns a scenario covered many times over back into something a reader must count by hand across many files.

**Section (cli)** · `sec:indexlinter:area-cli`

If this fails: the gate becomes unusable from anything but a human's eyes. The check, assembly, burn census and projection verification decide and exit accordingly; report, coverage and shape describe without judging and exit zero however long their listings run, which is what keeps advisory information out of the pass-or-fail decision. The sweep's refusal over a dirty tree is the other guarantee: a mechanical edit across thousands of files is reviewable only against a clean baseline.

**Section (comment)** · `sec:indexlinter:area-comment`

If this fails: the linter reads its own fixtures as the corpus's debt. A string literal may carry anything, and these sources carry plenty holding exactly the shapes the registers count — a reject table, a test's expected output, a URL whose authority is introduced by two solidi — so a scanner reading a string as commentary produces a census that can never reach zero without renaming the code. The quiet failures are the awkward cases: a leading quote opening a lifetime rather than a literal swallows everything up to the next quote in the file, and a raw string closing early takes the rest of its line with it.

**Section (constant)** · `sec:indexlinter:area-constant`

If this fails: a value stops being answerable to the argument that fixed it. The pin is what makes a change loud — every citation of a value dangles in the commit that moves it — so a derivation that is not injective, or a program that accepts a shape it cannot encode, turns that alarm into a silence, and a corpus goes on citing a number the code no longer holds. The census is the other half: a declaration the census misses is a value nobody can adopt, and a local or a test fixture the census wrongly reads is a warrant demanded where no record could ever exist.

**Section (coverage)** · `sec:indexlinter:area-coverage`

If this fails: the corpus loses the instrument the scenario matrix retired behind. An intent is a statement written down in prose that no test yet carries, and the join between the two registries is the whole of the evidence that nothing was dropped when a document full of promises stopped existing. Nothing here moves an exit status, deliberately, so an error is invisible in the verdict and shows only as a reviewer being told a promise is kept when no test establishes it — or being steered by figures computed from some corpus other than the one the gate judged.

**Section (fix)** · `sec:indexlinter:area-fix`

If this fails: labels go back to being maintained by hand at a scale where nobody can maintain them. The sweep's whole licence is that it writes labels and never rewrites prose: every edit is a whole line inserted, a line replaced when that line was nothing but an attestation, or a notice's own marker line rebuilt from the parts its reader already parsed — no byte before the marker moved and no continuation line read at all — and a place it cannot reach any of those ways is handed back to its author rather than guessed at. Lose that boundary and a mechanical pass edits somebody's sentences across thousands of files at once. Idempotence is what makes the sweep safe to run at all, since one whose second pass differed from its first could never be trusted with the first.

**Section (graph)** · `sec:indexlinter:area-graph`

If this fails: outline review loses its instrument without losing its exit status, which is the worst way to lose one. None of these questions is a rule and none can be — a mint nothing cites is often exactly right, since whole genres of environment are minted to be flipped in place or pinned later — so the listings are advisory and a long one is something a reviewer reads rather than something a run fails on. The derived inventory stays out of every listing for arithmetic reasons: admit it and the orphan listing runs to thousands with the handful anybody wanted buried somewhere inside.

**Section (head)** · `sec:indexlinter:area-head`

If this fails: an environment stops having an identity. Minting and heading are two halves of one act, so a head carrying no label names nothing a citation could reach, and a label standing away from every head names nothing at all — and both failures read, in the source, as perfectly ordinary prose. The recognition has to be narrow in both directions at once: a paragraph merely opening in bold is how running text stresses its first words, and reading every one of those as an environment head would find heads throughout prose that heads nothing, while missing the real shape leaves whole documents unlabelled and unremarked.

**Section (label)** · `sec:indexlinter:area-label`

If this fails: nothing downstream can trust the shape of what it holds. A value of the label type exists only for text matching the grammar exactly, which is what lets every later stage read a kind, an area or a name off the value instead of splitting the text again and disagreeing about the result. Rendering back to the source text is what keeps a label written into a report or a projection the same string its author wrote. Labels compare by kind, then area, then name. `export` sorts the printed labels, so `sec:a0:x` comes before `sec:a:x`.

**Section (layers)** · `sec:indexlinter:area-layers`

If this fails: a corpus cites what it never took on, and repo-wide policy stops being common. The empty may-cite relation is dormant and reconciles nothing, while one row wakes the reconciliation of every crate-bearing member against its manifest, because declaring reach commits to the whole graph and a declaration left partial would hide the rest of it. The root corpus's prose refuses every package-prefix import, even one its manifest reaches, before a declared row can admit it, because repo-wide policy resting on a package's private premise would cease to be common; it may cite an imported owner's published policy along a declared may-cite row, because that row takes the other repository's premise on as common policy. Every member reaches the crate-bearing root without a manifest edge, sideways imports between crate-bearing members follow manifest edges (a crateless endpoint needs an explicit row), and reach is reflexive but never transitive, because common policy must be citable by every member while an unstated second hop cannot license an import.

Self reach and reach to a crate-bearing root are supplied during reconciliation, so neither needs a ``may_cite`` row. Explicit rows restating either are refused; owners with no other manifest edges need no source row. A root is crate-bearing when it owns a workspace package, including a member of a virtual workspace. A crateless root still needs explicit reach rows, and sideways manifest edges must still be declared.

An imported owner is a crateless endpoint of the may-cite relation: a citing owner, including the root corpus's prose, needs an explicit ``may_cite`` row to reach it, and without one a resolved citation raises the ordinary ``unreached_import`` finding. It has no partition or manifest in the importing tree, so the reach reconciliation counts its declared edge as reach but does not compare that edge with a manifest dependency; the crate-bearing subrelation remains the one reconciled in both directions. The layer counters count an import from the root to any other owner as ``downward_imports``, including an admitted imported-owner citation, and an import between two non-root owners as ``sideways_imports``; imported mints resolve citations without entering this tree's mint count. The owner-reconciliation pin counts the declared owners as the manifest-derived owners, the repository owner and the imported owners, sorts rows aimed at imported owners with the crateless rows outside manifest comparison, and asserts that no imported owner receives a manifest edge. The declared-surface pin keeps its exact table of declaration documents, treats ``.linter/imports/`` as the registry loader's directory rather than a document, and adds imported owners to its owner count without adding partitions or declaration documents.

A local crateless owner's Markdown mints enter its declared owner's registry when ``labels.mints-well-formed`` is activated, and a prefixed citation resolves there before an explicit ``may_cite`` row admits it; a sibling ``.md.j2`` template contributes no second mint.

**Section (legacy)** · `sec:indexlinter:area-legacy`

If this fails: retiring a notation buys nothing, because the retired forms can still be written. The recognizer reads a source for the shapes the campaign leaves behind, and what holds a corpus to them is the burn ratchet: each family is enumerated per file in a register that may only shrink, over the surface its own list names. A per-document register in the checker was the earlier arrangement and it retires, because the ratchet already says which sources are counted and says it where the corpus can read it. Where a form may stand is as much of the rule as what it looks like: a form in code font is a token exhibited rather than a reference made, which is what lets the campaign's own documents name what they ban.

**Section (occurrence)** · `sec:indexlinter:area-occurrence`

If this fails: the difference between establishing a statement and referring to one stops being carried by the notation. Parentheses alone separate a mint from a citation, and brackets alone name another owner, so a reader confusing the forms either invents mints throughout ordinary prose or lets a cross-owner citation pass unresolved for the loss of two characters. Totality is what keeps the calculus safe to adopt: a span matching no form is ordinary text, so prose may quote commands, paths and file names in the same delimiters without any of them becoming an occurrence a run can fail on.

**Section (outline)** · `sec:indexlinter:area-outline`

If this fails: an outline and its document drift apart while readers still trust the outline.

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

**Section (owner)** · `sec:indexlinter:area-owner`

If this fails: the signature stops matching the tree it describes. Prefixes are computed from crate names by one rule rather than transcribed, so a package joins the corpus by joining the workspace and nobody writes a prefix by hand at a mint; the record's own table of owners is checked against the computed set rather than believed, which is the only thing keeping the document and the workspace from drifting apart unremarked. A manifest that cannot be read has to be reported rather than passed over, because owners going missing quietly means a run over a damaged tree reports a smaller corpus and calls it clean.

The owner file lists both local and imported prefixes in ``owners``. Local owners take named ``partitions`` of this tree; imported owners instead use ``imports = [{ registry = ".linter/imports/example.toml", renames = { EXAMPLE = "EXAMPLE" } }]`` and cannot take a partition. An imported alias cannot claim a local package name, even when the optional owner naming file is absent or has an empty prefix. A registry path is repository-relative and may stand anywhere under the root; ``.linter/imports/`` is the snapshot convention. The loader reads each registry before a command runs and refuses unreadable or malformed files and unknown namespaces or major versions. For each kind used by an imported label, the import and this corpus must share an environment name when both declare names for that kind; ordinary and extension rows both count. A refusal names the registry, kind and both name sets. Change this corpus's kind declaration to share a name, or choose a compatible registry. Imported mints resolve citations but do not enter this tree's mint counts.

**Section (profile)** · `sec:indexlinter:area-profile`

If this fails: a test's label stops being a fact about the test. The area comes from where the file sits and the name from the identifier with its separators rewritten, and nothing else feeds either, so a classification reading module nesting instead of the file would make a label change whenever somebody reorganised a source. Attestation is the sharper edge: the label at the standard place attests the derivation rather than naming the test, so a renamed function whose label was not updated must fail — otherwise a citation reaches a label that describes nothing any more, and the prose that cited it goes on reading as though it did.

**Section (projection)** · `sec:indexlinter:area-projection`

If this fails: the generated tables stop being owned by the labels and start being owned by whoever last typed in them. Both projections are compared byte for byte, so a hand-edit is indistinguishable from staleness and is treated as staleness: reported by the check, overwritten by the sweep. Recognition is by exact header row or by label rather than by position, which is what lets an author add a paragraph above a table without the generator losing track of its own region, and what leaves the corpus's many hand-written test tables as a migration backlog rather than as failures on the day the machinery lands.

**Section (prose)** · `sec:indexlinter:area-prose`

If this fails: the checker reads documentation as bytes rather than as prose, and the participation rule collapses with it. Delimiter pairing and block structure must be settled before any span's interior is read, or an occurrence inside a quotation or split across a wrapped list item reads differently from the same occurrence in a plain paragraph. The display boundary is what makes the calculus writable at all: a fenced block or a doubled-delimiter span exhibits a token without meaning it, so a document may show mints and citations while making neither, and an unpaired delimiter costs its own block rather than the whole file.

**Section (registry)** · `sec:indexlinter:area-registry`

If this fails: the vocabulary of environments stops being the recorded one. The classification relation is read from the decision record's own tables rather than transcribed, and the embedded edition is held against the committed document, so the two cannot drift apart unnoticed — a transcription would go stale in silence, and head validation would then reject names the record plainly catalogues. Presentation reduction is where the subtlety sits: prose must be free to qualify, number and nest a name without stepping outside the vocabulary, while a name catalogued in its own right has to beat the reduction that would strip it back to something it is not.

``superloop-lint export --root . --owner EXAMPLE --out labels.toml`` writes one local owner's labels in label order as deterministic TOML. Its ``namespace`` is ``class.linter.labels`` and its version identifies the format edition; an import under another namespace is refused with both the offending and expected namespaces. The ``source`` carries the owner and the exporting tree's full Git commit or ``unknown`` outside a checkout, ``kinds`` carries the declared environment, extension and reserved-kind relations, and each inline ``labels`` row names the label, its head, kind and repository-relative file. Unused kinds and reservation differences do not prevent an import.

Export refuses before writing if any selected label row would be malformed for the registry reader; the refusal names each invalid label, its file and the row's problem.

The generic repository's bare checkout requires the public-pack snapshot configuration for export: run `superloop-lint --public-pack --burn-input "$BURN" export --root . --owner ORCHESTRATION --out "$LABELS"` from that checkout. `$BURN` is a nonempty burn-values file outside the exporting tree, prepared from the generic repository's `docs/examples/linter/public-pack-burn.toml`; the public-pack burn contract governs its validation (`sec:indexlinter:public-pack-burn-contract`). Export without the snapshot configuration can refuse before writing labels, and a consumer's previously committed import does not establish that it matches the current generic label set.

**Section (report)** · `sec:indexlinter:area-report`

`check` joins findings from several checks. A finding on line 7 can precede one on line 1.

If this fails: a reader cannot act on what the run found. Locations count lines and columns from one and count columns in characters, so a reported position can be typed straight into an editor rather than landing past the text an accented letter displaced, and an offset beyond the end clamps rather than costing the whole run. The finding variants are kept apart on purpose because the repairs differ — one the sweep writes, one it rewrites, one only renaming fixes, one nothing may paper over — and the stable codes beside them are what let a consumer select the findings it cares about without parsing sentences. The configuration object's `activations` list carries one entry per activated pair — its owner, its policy, the `paths` the declared partition attributes to that owner, the `surface_paths` the policy's own declared surface reaches over the participating corpus where its census domain declares one, the `findings` this binary ties back to the pair, and `tolerated`, the findings among them a typed subject allowance admits — beside `unattributed_findings`, the findings no pair produced, so that an activation governing nothing reads differently from one that measured a share and found nothing in it. The report's top-level `tolerated` totals admitted findings; an admitted finding keeps its `severity` and carries `tolerated: true`.

A finding's class is its `code` member.

|Code|Meaning|
|----|-------|
|``omitted_label_checks``|Failure for an owner whose declared omissions differ from its inactive label checks. The first message gives the shared edit.|
|``incomplete_allowance_comparison``|An open comment fence prevents the linter from comparing unused allowances.|
|``inactive_prose_owner``|Failure naming an owner, its Markdown source count, and the missing ``labels.mints-well-formed`` activation.|

The ``unresolved_citation`` finding names the searched owner and registered prefix for an imported label missing from that owner's registry; an unknown prefix remains ``unregistered_prefix``.

The report's `burn.declared` counts the burn lists declared by activated migration policies, not the policies themselves, with one list per family and every family named in `burn.families`.

Every catalogued burn family accepts an optional ``exclude`` ABNF pattern beside ``prose`` and ``code`` on its owner table, including the root owner's table for a corpus-spanning census. The census subtracts exactly the matching paths before reading either surface, retains its derived owner-share exclusions, and reports both in ``burn.families[].excluded``. An exclusion belongs only to that policy; omitting it preserves the existing census, and a malformed pattern refuses the declaration.

A policy document copied from another corpus keeps that corpus's `prose`, `code`, and `exclude` surface paths until they are rewritten; when a burn policy censuses those paths, the report exposes them as `burn.families[].prose`, `burn.families[].code`, and `burn.families[].excluded`.

**Section (retired)** · `sec:indexlinter:area-retired`

If this fails: hundreds of references outlive the document that gave them meaning. Nothing outside the retired matrix defines what its ninetieth scenario is, or which promises one of its named divisions covers, so once that document goes a reference to either names nothing at all — and these references sit in test comments and planning prose where they read perfectly naturally. The bounds are what make the family countable: an unbounded rule would sweep up every mark and number in the corpus, giving the register a floor it could never reach, because reaching zero would mean rewriting prose that was never about the matrix.

**Section (shape)** · `sec:indexlinter:area-shape`

If this fails: the standard for a well-shaped record goes back to having no numbers attached to it. Nothing here is a rule and nothing may become one — a long environment may be exactly right, and a short one may be the sharpest paragraph in the corpus — so the report raises no finding and the reader decides. What gives the numbers their meaning is that the band comes from the documents the corpus already considers well shaped rather than from a constant somebody typed, and that divisions are measured apart, since a section heading whose next block is a subsection heads little but its own line.

**Section (snapshot)** · `sec:indexlinter:area-snapshot`

If this fails: a command stops having one coherent declaration snapshot to judge. The loader must distinguish absence from unreadability, keep the required surface closed, bind policy instance documents to their declared schemas, and join every owner-indexed list to a live activation; otherwise a command can silently run a partial policy or apply one corpus's declarations as another's.

The five required declaration documents — `owners.toml`, `environments.toml`, `policies.toml`, `lists.toml` and `shape.toml` — are found by filename. The namespaces of owners, environments, policies and shape are parsed and discarded, so these four kinds may keep corpus-owned identities such as ``org.example.linter.owners``. The lists envelope must be ``class.linter.lists``. Every ``policy-*.toml`` instance must carry a namespace beginning with ``class.linter.policy.`` followed by its declared domain; a catalogued policy's compiled identity fixes that domain unchanged across corpora. The loader refuses foreign lists and policy-instance namespaces before checking, naming the offending namespace and the expected identity or prefix. Renaming a document's file does not change its namespace identity.

Deployment keys shorten an instance namespace by removing the validated lists namespace's ``class.linter`` prefix; the remaining ``policy.<domain>`` component and the set entry identify the deployment. Policy activation is declared separately in ``policies.toml``. An instance under a corpus-owned prefix does not supply the catalogued policy's parameters or census surface and is refused rather than skipped; a genuinely absent census surface still receives the missing-surface finding. Corpora adopting this format rename lists, policy-instance and import-registry envelopes to the format namespaces while retaining their four corpus-owned core envelopes.

For an uncatalogued policy, an activation row may add ``programme = { package = "packages/NAME", binary = "NAME" }`` with a tracked repository directory and a nonempty binary name to defer checking and interpretation of its ``path_counts`` or ``allowances`` rows to that repository's own programme, explicitly reported in ``deferred`` and ``deferred_policies`` beside ``clean``, which judges only the catalogued policies.

Deferral covers the activation row and its list only: the published linter still decodes every ``policy-*.toml`` document under ``.linter/`` and refuses a namespace outside ``class.linter.policy.``, so a repository programme keeps its own parameter documents in its package rather than in ``.linter/``.

The `lists.toml` document is indexed by owner and every list pairs with a live activation, so it must be rewritten when the owner set changes. The writer preserves the contents and position of deferred rows, retains active family containers, and removes stale catalogued entries. In either mode the retained envelope ends before an inline owner, so a canonical rewrite does not duplicate that owner key. Malformed source refuses without a write; strict command preflight still refuses stale pairs, which `rewrite_lists` can prune in the text it returns from an already compiled plan.

Activations are per owner, with one pair for each owner and policy.

**Section (todo)** · `sec:indexlinter:area-todo`

If this fails: the deficiency backlog stops being measurable. A notice has no identifier the language gives it, so its author's own opening words are the identifier — the alternative, a slug written beside the label, is authorship wearing a derivation's clothes and lets the two disagree. Only the marker's own line feeds the name, which is what lets a reader confirm a label against the line it stands on and what stops re-wrapping a long notice re-deriving its label. The check and the register read through one recogniser for the reason the ratchet needs: two counters would eventually disagree about what a notice is.

## License · `sec:indexlinter:readme-license`

Copyright (c) 2024 The Torrust Developers.

This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3 or any later version.

See [LICENSE-CODE](../../LICENSE-CODE) for details.

The binary dispatcher exposes `export`, `citation-sites`, `check`, `census`, `report`, `coverage`, `shape`, `assemble`, `burn`, `project`, `fix` and `fmt`. `check`, `census`, `report`, `coverage` and `shape` inspect their subjects. `export` publishes the selected labels; `citation-sites` emits the check recognizer's resolved citation sites as versioned JSON (`class.linter.citation-sites` 1.0.0) for the public cut, carrying addresses and paths but no document text; `assemble --write` and `project --write` regenerate their declared outputs; `burn --audit` and `burn --append` publish burn evidence; `fix --write` and ordinary `fmt` change their named subjects, while `fmt --check` inspects them. Build report and stamp publication requires the explicit pair `--write-report FILE --write-stamp FILE`; direct checking creates neither output. No old report or stamp option is accepted.

A notice header may carry one well-formed parenthesized ownership citation before or after its derived label, ahead of the summary colon. The citation stays out of the summary and derived name, remains visible to citation resolution, and survives the notice sweep. The sweep places the derived label before the ownership citation, including when the label was absent. Ordinary qualifiers retain their existing position after the marker; a citation inside the summary remains summary text.

The list writer removes the full assignment for stale dotted family and singleton keys. Before replacing a list file it parses the rendered TOML; an active dotted singleton that would duplicate a table refuses and leaves the source unchanged. A missing or unreadable source also refuses.
