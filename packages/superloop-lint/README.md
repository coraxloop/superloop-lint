# superloop-lint · `guide:indexlinter:overview`

`superloop-lint` finds broken references in your documents. It shows you which line points to a missing section. A reference here is a name in backticks with parentheses around it. The heading it points to carries the same name, as “First check” does below. The program also formats Markdown.

[Read a refusal](#read-a-refusal--secindexlinterread-a-refusal) · [Choose label checks](#choose-label-checks) · [Look up a task](docs/reference.md) · [Explore test areas](docs/areas.md)

## First check · `sec:indexlinter:first-check`

**Have only the program?** Try [Set up a project](#set-up-a-project) in an empty folder.

**Have the folder you built it in?** Start there. You need Git and Python 3 on your PATH. Add a blank line and this line at the end of `README.md`.

```md
See (`sec:demo:nowhere`).
```

Save the file. In Bash, send the log to a file so you can see the report.

```sh
superloop-lint check 2> ../check.log
```

Look near the end of the report. Under `findings` you’ll see one failure. It names the file and line and says “citation of sec:demo:nowhere resolves nowhere”. The command exits 3.

Remove both lines, save and run the same command again. Now `findings` is empty. The command exits 0.

No report? Open `../check.log`. Read `fields.message` on the first line. If the program can’t find Python 3, you’ll see “Python reader refused the command”. If you see “no .linter directory”, go back to the folder where you built the program. Both errors give exit 1. If your shell can’t find `superloop-lint`, use `target/release/superloop-lint` in its place.

### Read a refusal · `sec:indexlinter:read-a-refusal`

Look at the exit status on the last line of standard error.

- **Exit 3** means there’s something to fix. In the report, read the `message` in each `findings` row where `severity` is `failure` and `tolerated` is absent or false. For `fmt --check`, see `changed` and `rejected`. For `census`, see `refusals`.
- **Exit 1** means the command failed. Look for `fields.message` in earlier lines of standard error. `RUST_LOG=off` can hide the error. Check what changed before repeating a write.
- **Exit 2** means the arguments were refused. Read the command’s help.
- **Exit 0** means the check passed. Inspect warnings in the report.

Fix the file and run the same command again. Paths start at the folder you gave with `--root` or, by default, the current folder. Run suggested commands from the original folder. Ask whoever keeps the rules before accepting exceptions.

To print just the failures from a long check report, run

```sh
superloop-lint check 2> ../check.log | python3 -c 'import json, sys
for f in json.load(sys.stdin)["findings"]:
    if f["severity"] == "failure" and not f.get("tolerated"):
        print(f["message"], "\n")'
```

This gives you Python’s exit status in most shells. Run the check on its own for the linter’s status. If Python reports a JSON error, check whether the linter wrote a report. See exit 1 above.

See [How to read a finding](docs/reference.md#how-to-read-a-finding) for suggested repairs and commands.

## Set up a project

You need only the program and a shell such as Bash. The first command makes a new folder and takes you there. The five files in `.linter` say which files to read and what to check.

Paste this into your shell. The last two headings give the same name to two sections.

```sh
demo=$(mktemp -d) && cd "$demo" || exit 1
mkdir .linter
cat > .linter/shape.toml <<'EOF'
namespace = "org.example.linter.shape"
version = [1, 0, 0]
universe = "as-written"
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
  { owner = "DEMO", policy = "labels.mints-unique" },
  { owner = "DEMO", policy = "labels.citations-local-resolve" },
]
omitted_label_checks = [{ owners = ["DEMO"], policies = ["labels.mints-kind-conform", "labels.citations-import-form", "labels.citations-imported-resolve", "labels.citations-layer-conform", "labels.generated-regions-conform"] }]
EOF
cat > .linter/lists.toml <<'EOF'
namespace = "class.linter.lists"
version = [1, 0, 0]
[DEMO."labels.mints-well-formed"]
allowances = []
[DEMO."labels.mints-unique"]
allowances = []
[DEMO."labels.citations-local-resolve"]
allowances = []
EOF
cat > notes.md <<'EOF'
# Notes

## Storage · `sec:demo:storage`

Save a copy.

## Backup · `sec:demo:storage`
EOF
superloop-lint check
```

The check exits 3. It shows both places that define the same name. We call that name a label.

Replace the last heading with this line. The parentheses turn the second definition into a reference to the first.

```md
See (`sec:demo:storage`).
```

Run `superloop-lint check` again. It exits 0. Change `storage` to `storag` in the reference alone and try again. It exits 3 because the name is missing. Put the final letter back.

These are the five files.

- `shape.toml` selects files. Here `as-written` reads files on disk, including files Git ignores.
- `owners.toml` gives each file to a group called an owner. Here DEMO owns them all. `*PATHCHAR` matches any path.
- `environments.toml` pairs kinds of headings with the first part of a name. Here Section goes with `sec`.
- `policies.toml` turns on three checks for DEMO. They check how names are written, whether each name is unique and whether references within that group resolve.
- `lists.toml` has a table for each active check. Accepted exceptions go there.

For a project with no `.linter`, return to its root in the same shell and copy the five files.

```sh
mkdir -p .linter && cp "$demo"/.linter/*.toml .linter/
```

Replace `DEMO` in owners, policies and lists with one uppercase owner name. In a Git repository, set `universe = "git-tracked"` in `.linter/shape.toml`. That keeps build output out of the check unless you track it. To skip vendored files, replace `ignore = []` with this row.

```toml
ignore = [{ name = "vendored", pattern = '%s"vendor/" *PATHCHAR' }]
```

In `owners.toml`, give that owner the whole tree with `*PATHCHAR`. Keep the environment file as written for ordinary Markdown.

DEMO lists the five checks it leaves off in `omitted_label_checks`. Owners can share a row. Split the row before changing just one owner. Remove a row when its last owner or check goes away.

In a Git repository, stage the declarations and any new files you want checked. Run `superloop-lint check`. Fix what it finds. If something must stay for now, you can count it as an exception. Ask whoever keeps the rules first. This audit shows what would be recorded. It leaves the files alone.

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

### Choose label checks

Update every copy of the linter before adding `omitted_label_checks`.

To turn on a check, add its row to `policies` in `.linter/policies.toml` and its table to `.linter/lists.toml`. Run `check`. The `omitted_label_checks` finding prints the corrected list. It also offers to turn on the remaining checks.

To read the edits without JSON escapes, run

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

## Make a test matrix

Start in a fresh folder with Git and Cargo available. This example tracks one Rust package. Stay here for the rename and repair.

Use a POSIX shell with Git, Cargo, Python 3 and `superloop-lint` on your PATH. Selected Python tests need an interpreter that supports isolated mode, string AST constants, end positions and the syntax under inspection. See [Python test reading](#python-test-reading--secindexlinterpython-test-reading).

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

Expect two zeroes. The command succeeded and the report lists zero failures.

### Correct a test · `sec:indexlinter:correct-a-test`

Start in the [Rust example](#make-a-test-matrix). The first two lines below rename `double_three` to `twice_three`. To fix the label manually, check after the rename. Replace just the final documentation line with `/// ´test:unit:twice-three´`. The delimiters are acute accents. Keep the sentence above it. To try the sweep, leave the old label in place after renaming the function. Stage the rename so you can undo just the sweep. In a real project, stage only the intended changes. Review the paths in the preview’s `files` array. The writer can fix some sites while refusing others. Inspect the diff, repeat the check and repair any remaining sites.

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

After reviewing the preview, apply the sweep. The check can exit 3 because the rename left the generated matrix stale. Follow [Refresh a matrix](#refresh-a-matrix--secindexlinterrefresh-a-matrix) to refresh it.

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

A policy applies to a file when the owner of the file you would edit to fix the finding has activated that policy. The linter reads comments in Rust sources and Python tests for every owner. Near misses, unclosed commentary fences, malformed commentary citations and unwarranted commentary mints belong to `labels.mints-well-formed`. Citations and generated occurrences belong to their respective policies. An incomplete read still blocks answers that need it. A package can contain files with different owners. Enable test, claim and to-do checks for the owner of the source file. Enable the folder matrix for the owner of its README. Tests in other owners’ files still supply rows. A name such as `parses_URL` gives no label. The matrix counts tests it leaves out for this reason. The source owner can rename the test to `parses_url` and add its label.

**Which Rust files does a clean check cover?** The linter reads comments in every `.rs` file your settings select, including `.RS` and files inside nested trees with their own declarations. With `git-tracked`, stage new files first. A target named by path in a workspace package’s manifest counts even without the suffix. Test and constant labels need a workspace package. If a package is missing, keep its labels, stage its `Cargo.toml` and check the member and exclusion lists. Ignore a package that is a copy or has its own `.linter` folder.

A workspace package’s `tests/` and `src/tests/` hold test notices. All other Rust files hold code notices. The legacy check reads those code files too. The constant check reads only a workspace package’s `src/` outside `src/tests/`. If the file belongs to a member, move the labelled constant into that source tree or remove its label and review the citations. If the file belongs to an excluded package, check its membership first.

If a copied example carries labels from another project, repair the citations you maintain here. Even a deliberately broken Rust sample can contain readable comments, so put literal examples of labels in a fenced block inside the comment. For a folder you want to exclude entirely, use the [vendor example](#set-up-a-project) and remember that an `ignore` row also removes the folder’s debt, tests and label definitions from the check.

In `check`, each profile counts files and items whose file owner enabled that profile. Pin counts cover files whose owner enabled the pin check. Coverage counts all covered tests and their claims, including those in files where the checks are off.

With `profile.tests-conform`, `check` looks for tests outside the selected files. Rust functions count when an attribute path ends in the segment `test`, as in `#[tokio::test]`. Each qualifying function counts once. For example, `#[rstest] fn doubles(#[case] n: u8) { assert_eq!(n + n, 2 * n); }` contributes no test. This search skips Rust files it cannot parse. A selected file that fails to parse gets a finding. While a workspace manifest has a fault, `check` does not look for unread tests. If an owner has no selected Rust file, `unread_tests` names one example and counts the others. Otherwise each omitted Rust test file gets its own finding. Move tests under `src/` or `tests/` in a package the root manifest includes. For a nested workspace, running beside its manifest requires its own configuration and covers only that tree.

In `as-written`, `check` does not look for unread tests while a folder cannot be read. For Python, `check` reports one example and a count only when an owner has files named `test_*.py` or `*_test.py` and no Python test file was selected. It checks these names without starting Python. Rename helpers or move tests under `ci/` or `tests/` with the prefix `test_`.

An allowance names the example path and counts all files it represents. A larger group exceeds the allowance. Review the whole owner and policy before accepting growth with `superloop-lint burn --append --owner OWNER --policy profile.tests-conform`. When the example changes, review the new path and retire unused capacity with `burn --write`. Restore access to unreadable files first.

### Refresh a matrix · `sec:indexlinter:refresh-a-matrix`

The package name supplies `demo`. Its `src` folder contributes unit tests. The writer creates `src/README.md` on request and derives this matrix from the test in [Make a test matrix](#make-a-test-matrix). The table shows the original name. After the rename expect `twice-three`.

```md
## Unit test matrix · `tab:demo:unit-test-matrix`

**Table (Unit test matrix)**

|Test|Area|Claim|
|----|----|-----|
|(`test:unit:double-three`)||The double of three is six.|
```

To cite the matrix in a Markdown paragraph, write ``(`tab:demo:unit-test-matrix`)``. After changing a name or folder level, check citations to the old label. Rows and cells must match in order. Cell padding, outer pipes and delimiter width or alignment can vary. Keep tabs out of the delimiter. If the README is missing, `project --write` can bootstrap it. Track it and any new parts before rechecking. Write ``\|`` for a literal pipe even inside a code span in a table cell. Indexes must match exactly apart from LF and CRLF. Pins compare labels.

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

The linter’s contracts and conformance documents are in [the specification folder](../../docs/spec/). The shared machine-output specification remains in the tools repository.

Declare the repository carrier explicitly at top level in `.linter/owners.toml` with `root_owner = "OWNER"`, replacing `OWNER` with a name registered in `owners`. A root-files partition alone does not declare the carrier; paths outside every partition use this explicit root owner for label attribution while partition coverage still reports them. Assembly publication checks use `assembly.publications-current`.

An optional top-level `nested = [{ owner = "EXAMPLES", root = "docs/examples", reason = "Fictional instance tree checked as its own corpus" }]` row in `.linter/owners.toml` names a registered owner, a normalized relative directory inside its partitions containing a tracked `.linter/owners.toml` and a loadable `.linter/` snapshot, and a nonempty reason; the configuration report lists these rows.

When qualifying a tools release, keep its `superloop-pack` cut compatible with the linter's identity envelope and strict citation-sites reader.

The linter runs Git to read revisions, list tracked paths and check the working tree for changes. It uses `rev-parse`, NUL-separated `ls-files`, `config` and `status`, with optional locks, hooks, the file system monitor, submodule recursion and lazy fetching disabled. It runs Python to read selected tests.

Configuration discovery lists `.linter/` once and refuses a directory or entry read error with its location. Restore access and rerun the command; an unreadable entry is never treated as an absent declaration. Unknown entry names are reported in sorted order.

The checker reads kinds from `.linter/environments.toml`. It checks heads where `labels.heads-conform` is active. It also runs the active inventory profiles for tests, to-do notices and declared constants, the claim census of the test documentation policy, the burn registers that ratchet a migration down to zero, and three generated surfaces — ADR-T-017's two projections, the in-file test index and per-folder test matrix, plus ADR-T-018's constant pins — which it verifies against their derived content and rewrites on request. Indexes compare bytes after line ending conversion and pins compare labels; folder matrices ignore table-cell padding, optional outer pipes, and valid delimiter width or alignment while keeping cell content, row order and row count exact. Equivalent matrix layouts are preserved by the writer.

Matrix freshness derives names from full package names when the optional owner-names document is absent. A governed package whose name cannot derive a label owner reports `underivable_package_name`. A present document must contain exactly one text `name-prefix-ignore` entry; malformed naming inputs refuse configuration even without matrix activation. Matrix writing can create a folder README or append to one without a matrix, and repairing a wrong matrix level can rename its label and require citation edits.

Test indexes retain linked rows. An absent crate-root `src/lib.rs` index stays absent because links to test functions cannot resolve in Rustdoc; new indexes in other sources follow the module documentation after a license header.

A test statement is the introductory text before the first trimmed `# ` heading, excluding blank lines and lines holding only label occurrences of any kind, with or without an owner in brackets, one or several. `profile.claims-conform` reports a covered test that has neither a statement nor a citation of another test's claim. The statement appears in the index and folder matrix even when the test has no claim label. A citation occupies the cell in place of a local statement. Section headings and their bodies remain in source documentation but do not enter the cell.

Keep a cited label on a line with words when those words belong to the statement; a line holding only a label is omitted when the statement is read.

A Markdown writer refusal now has the kind `serialization_failure` instead of `source_parse_failure`. The message says the file is unchanged and the document is valid Markdown. It gives the block’s starting line when known. The zero-width `input_range` marks its byte start. A list that depends on a reference can delay several blocks. In that case the line can precede the problem. When the writer cannot keep the original spelling, it names the first differing input event if it can. It leaves out the document text.

Reduce a copy to the smallest excerpt that gives the same writer error. If you built the program, use it to test the Markdown writer. Share only a non-private excerpt with the build record’s source commit and binary SHA-256. Keep the whole document private. For a possible security fault read [SECURITY](../../SECURITY.md) first. For a public example follow [Contributing](../../CONTRIBUTING.md). The message points to these files in the repository named by the build. If the address is empty, the message says the build declares no reporting route.

Ambiguous table-header and table-row refusals retain `source_parse_failure`, name the row's line and give its content byte range excluding CR and LF. All locations refer to the complete original file, including overlay slots. An integrity-guard refusal says the document is valid Markdown and directs a self-builder to a regression test in ``packages/superloop-lint/src/fmt.rs``; other readers can report a non-private excerpt with the build record's source commit and binary SHA-256. A rejected file is never overwritten, and the remaining files are still processed; the output contract defines the categories and unchanged statuses (``rule:output:linter-findings-status``).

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

## Format Markdown

`superloop-lint fmt FILE` rewrites a Markdown file. Use `superloop-lint fmt --check FILE` to see what would change.

If `fmt` cannot inspect, list, read or write a path, it continues with the others and exits 3 with a report. A folder can appear in `rejected`. In write mode `changed` lists completed edits. Check mode lists proposed edits without trying to write. An explicit link, special file or file with the wrong extension stops the request before edits with exit 1.

After a failed write to an existing file, `fmt`, `project`, `fix` and `assemble` check the saved text against the file, try to put it back if needed and check again. Keep a good copy. Termination, concurrent edits or a second disk failure can leave a partial file.

For each file that would change, `fmt --check` gives the first differing line and the repair command. In JSON, `changed[].line` counts from one and `changed[].repair.argv` gives the words to run from the same directory. On Windows, if a name contains a percent sign, a dollar sign or a backtick, pass the words from `repair.argv` directly to the program to avoid shell expansion. If a path cannot be represented in UTF-8, the report omits the command so that a replacement character cannot redirect the edit. Check mode keeps the file untouched. Markdown formatting, publication and generated test regions accept LF and CRLF. Project writers leave unchanged leading and trailing lines byte for byte. Lines in between take the first line ending in the destination. A new file or a file without a line ending uses LF.

## Judging command output · `sec:indexlinter:judging-command-output`

Which commands can exit 3? The check, `public-set`, the assembly, the burn census, the Meson graph census, the projection verification, `fmt --check` and the fix sweep exit 3 when their reports carry failures or, for formatter check, files that would change; formatter write mode likewise exits 3 when it records a rejection, while successfully applying guarded changes exits zero. The report, the coverage and the shape commands describe and exit zero however long their listings run, because a mint nobody cites, a promise nobody has kept and a long environment are all ordinary and none of them is a defect.

Direct reports from `check`, `project`, `assemble`, `fmt` and plain `burn` include `elapsed_micros`. Build reports omit it.

Every result and stderr record names the running build in `identity`, including informational results and refusals before a normal report exists. Both `--version` and `-V` emit one JSON version record on stderr with a readable message and the same identity. The artifact measurement comes from the running image, not a neighbouring build record; execute-only installs retain their commands and report a null digest with reason `unreadable`. Platforms without a running-image handle report `no-running-image-handle`. Unverified source provenance is explicitly unknown. The public envelope is defined in the tools repository’s ``docs/spec/output.md``; adding identity changes neither clean calculations nor exit statuses.

When Python source is read, `runtime.python` names the implementation and version reported by the reader process, without a path. This is observed evidence separate from the build identity. An invocation that observes different readers refuses rather than attributing both to one interpreter; it publishes no result or success stamp. Non-Python operations need no interpreter and carry no runtime member. Build reports retain runtime evidence and remain byte-stable for equal input, build and runtime.

Source evidence is compiled into the executable. `source_tree` identifies the checked commit's tree so equal public source can be recognized across different commit histories; it excludes dirty edits. Cargo observes clean, dirty or unknown source; `SUPERLOOP_LINT_RELEASE_TAG` requests release identity for a matching clean-HEAD tag, and `SUPERLOOP_LINT_PUBLIC_COMMIT` can supply an explicitly checked public commit. Source archives without Git can build with unknown identity but cannot verify an explicit commit claim. Neither variable is read by the running linter. Use the ignored `target/` directory for in-tree output; arbitrary unignored output still counts as dirty. The build observer watches Git metadata and indexed or existing nonignored files, excluding generated output. Newly created untracked files are observed on the next build-script run; they do not relabel an existing executable.

`check --root ROOT`, `project --root ROOT`, `assemble --root ROOT`, `fmt --check PATH...` and `census --root ROOT --declared FILE --excluded FILE --pattern REGEX [--required FILE]` have direct mode when neither output flag is present: their JSON report goes to standard output, including at a terminal. With `--write-report FILE --write-stamp FILE`, they use build mode: the JSON report is published atomically and compare-if-changed, then an empty success stamp is touched; standard output stays empty. A completed verdict with failures exits 3, publishes its report and leaves the stamp untouched. A lone output flag is a usage error, and an existing nonempty stamp is refused without changing its bytes. Check build reports omit measured wall time so equal results keep equal bytes.

`project --write`, `assemble --write` and `fmt` without `--check` write sources and refuse the output pair. The informational `report`, `coverage` and `shape` commands take no output pair.

A refused configuration leaves stdout empty and exits 1. Each reported defect has one stderr JSON record. Its `fields.message` and `fields.refusal` name the file to edit relative to `--root`, or say that no single file is at fault; `fields.file` carries the same address when one exists. Nested defects name the full child path, and a nested defect with no single file names its corpus. Command-line input paths keep the caller's spelling. The `fields.kind` remains `the declared configuration is not a snapshot`. Completed checks still publish their usual JSON report.

Each admitted command ends standard error with an `observation` record. If the command line cannot be parsed, the record’s `operation` is `unadmitted`. Library callers can use `record_operation` to get the observation alongside the result without process output. Look in `counter_scope` for what it measured and `unmeasured` for what it left out. The boundary and build separation are specified at (`[TOOLS-inv:output:observation-never-judges]`) and (`[TOOLS-inv:output:observation-stays-out-of-build-artifacts]`) in the tools repository’s ``docs/spec/output.md``.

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

A bare label in single backticks defines it. A second definition fails where `labels.mints-unique` is on. A definition away from a head fails where `labels.heads-conform` is on. Put parentheses tight around the span to cite a definition. For another owner, put its registered prefix in brackets before the label inside the span. An import without parentheses fails where `labels.citations-import-form` is on. A doubled-delimiter span or a fenced block exhibits the label as text and makes neither a mint nor a citation. Any other span matching no occurrence form is ordinary text, so commands, paths and file names can use the same delimiters. Ordinary code spans and doubled-delimiter spans contribute their interior words to a heading's title or an opening bold run's name; occurrence spans, near misses and import-shaped spans do not. A bold run whose first word is in code font opens no head, even if later words could name an environment.

```md
The witness is minted at `sec:demo:witnesses`, cited at (`sec:demo:witnesses`), and exhibited at ``sec:demo:witnesses``.
```

In the worked line, the first span mints the witness where it stands, the parenthesised second span cites that mint without minting again, and the doubled-delimiter third span exhibits its spelling without making an occurrence. Use a heading for a definition where head checks apply. Put parentheses around later uses to cite it.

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

If an owner has participating Markdown files and lacks `labels.mints-well-formed`, look for `inactive_prose_owner` in the report. The check exits 3.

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

Look up commands, owners, outlines and reports in [the reference](docs/reference.md). Read [what the tests protect](docs/areas.md) to see why each check matters.

## License · `sec:indexlinter:readme-license`

Copyright (c) 2024 The Torrust Developers.

Copyright (c) 2026 Torrust project contributors. Licensed under GPL-3.0-or-later; see [LICENSE-CODE](../../LICENSE-CODE).

This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, version 3 or any later version.

See [LICENSE-CODE](../../LICENSE-CODE) for details.
