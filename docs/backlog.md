# Linter backlog · `spec:lintbacklog:plan`

A clean check should mean the linter read the right files. When it finds a problem, the author should know how to fix it. Once those answers are reliable, we can make them cheaper to obtain.

Requests guide work on interoperability, publishing and authoring conventions. We decline checks that would turn examples or writing preferences into obligations. Dates give the day of the request or observation. A date without a year falls in 2026. S means a local change, M spans several components and L needs staged work.

## Planned work

### Respect activation for the seven label policies (M, 1 January 2027)

The guide lists the seven. Report their findings only where the file’s owner activated the policy, and let an allowance accept them there. Keep reading code comments for every owner. Give `unclosed_commentary_fence`, `malformed_commentary_citation` and `unwarranted_commentary_mint` a policy, and let `non_participating` cover comments too. First list the policies authors must enable to keep their current checks.

### Name the tests a matrix leaves out (S, 1 January 2027)

A test name such as `parses_URL` gives no label and no row. State the omission in the matrix, so its owner sees it without editing another owner’s file.

### Group to-do and legacy collisions by file owner (S, 1 January 2027)

Compare labels across packages owned by the same owner. This will catch a to-do label used in two packages and let different owners use the same label in one package.

### Count constant pin findings under their projection (S, 1 January 2027)

Credit missing, wrong and unwarranted pins to the destination owner’s pin policy so its report shows how many pins need attention.

### Count tests consistently across partitions (S, 1 January 2027)

Give `check` one counting rule for packages split between owners. Count a test as evidence for an intent even when the file owner has the test or claim check off.

### Identify the dependencies of a build (M, 31 December)

Two builds of one commit can select different dependencies. Consider including the digest of `Cargo.lock` in `--version`. Agree on the change with the owners of the shared build identity and its readers first.

### Build from a reviewed `Cargo.lock` (S, 1 January 2027)

Let the release check accept a reviewed `Cargo.lock`. Use that file for every locked build so reviewers know which dependencies went into the executable.

### Classify Rust files relative to the package (S, 28 December)

Give the legacy and implementation debt readers the same package-relative path. A parent named `src` can make an integration test look like production code. A parent named `src/tests` can hide production code.

### Find the library root from the manifest (S, 28 December)

Resolve the library target once, using `src/lib.rs` by default. Use that path when checking, previewing and writing test indexes. Review existing indexes before changing which file gets one.

### Match Cargo workspace membership (M, 28 December)

Compare bracket patterns and excluded members with Cargo before deriving owners, dependencies and projection inputs. Keep checking for tests outside the selected packages.

### Explain Git exclusions (S, 28 December)

Distinguish a reserved name from a Git store. For a nested checkout, name the outer index and identify a gitlink before suggesting that the author restore a missing file.

### Make the file census predictable (S, 28 September)

**Need.** Direct timing and completion records should be comparable.

**Change.** Reuse the timed answer in direct mode. Retain missing and aliased inputs, traversal cause, empty lines, lone output options, nonempty stamp, fmt and assemble writes in CLI coverage.

**Done when.** Direct elapsed_micros matches completion and repeated build artifacts agree byte for byte.

### Shorten the guide (M, 25 December)

**Need.** Reference material interrupts a first check.

**Change.** Aim for 2,200–2,600 words covering first check, authoring, regeneration, participation, debt, output and licence. Move the area register, build inputs and extended examples into package docs/areas.md, docs/build-inputs.md and docs/reference.md. Cover coverage scopes, tracked reach, observations and build timing. Consolidate refusal-locations into allowance-maintenance and own-policies into test-claims. Preserve export-prefix examples and rename rationale before retiring it. Account for legacy-and-housekeeping recommendations. Keep refused-patterns, span-observation and historical performance evidence.

**Done when.** Examples work, labelled decisions, stakes and anchors survive once, help links resolve and packaging includes the pages with unchanged area coverage.

### Parse table rows once (S, 25 December)

**Need.** Row validation repeats masked parsing.

**Change.** Share the traversal with serialization if formatter measurements justify it.

**Done when.** Parse counts fall with identical rendered bytes and refusal locations.

### Share original Python scans (M, 8 December)

**Need.** Readiness, test discovery and citation reading repeat work.

**Change.** First establish shared input identity and the effect on one-time failures. Keep rewritten candidate verification independent.

**Done when.** Each identical selected original parses once without suppressing a dependent failure.

### Prune fully ignored trees (M, 25 September)

**Need.** Build output can enlarge traversal.

**Change.** Measure a large ignored tree. Prune only with proven descendant coverage and no tracked descendant.

**Done when.** Extra ignored output costs no walk while partial matches and missing tracked files remain visible.

### Format participating documents (M, 6 November)

**Need.** A directory request can rewrite archives and vendor material.

**Change.** Offer fmt --root from plan selection alongside explicit paths.

**Done when.** Preview and write agree, exclusions remain untouched and traversal errors fail.

### Align fallback names (S, 25 December)

**Need.** Adoption can disagree with planning without the optional naming file.

**Change.** Share effective owner derivation with matrices and planning.

**Done when.** All three agree for the same package without that file.

### Verify release archives and extracted trees (M, 25 December)

**Need.** Archive evidence has stopped at burn_evidence since 0.32.0.

**Change.** Reproduce and repair evidence collection in release work, then run acceptance on the extracted tree. Keep required release checks in force.

**Done when.** The same release passes cut, replay, archive and extracted acceptance.

## On request

- **Wrapped heads.** Read a line break in a head as a space. This changes which heads are found and the text in `mintless_head` allowances.

- **Start Rust discovery below the repository root (M, 29 December).** When someone has such a repository, let one optional line name the Cargo manifest. Guessing by search changes the answer when a second manifest appears. Resolve inherited dependency paths beside the named manifest.

- **Export one owner from fewer inputs (29 December).** Revisit `export --owner` if unrelated definition failures regularly block publication. First show that package attribution, shared definitions and internal link targets are complete for the requested owner.

- **Export statement text by kind (28 December).** Optionally include each selected statement's text from its label definition up to the next label definition or heading, or EOF, for statement-by-statement release comparison.

- **Workspace discovery.** Decide whether to honour `workspace.exclude` (27 December). Exclusions change which packages supply owners, dependency edges and writer inputs. Review a glob with both included and excluded packages before changing the selection. Compare a member pattern containing `[ab]` with Cargo, since discovery treats the brackets as literal characters.

- **Interoperability.** Compare producer and benchmark cases (1 November) and check declaration compatibility with a small shared suite (11 December).

- **Authored evidence.** Resume basis checking (12 December) once the adopter chooses duties, exemptions, roots, target kinds and accepted contracts.

- **Authoring.** Revisit table heads (25 October), authored to-dos (3 November), exported head text and display delimiters (7 December), and sibling test citations (25 December) with concrete examples and agreed conventions. On request, consider an opt-in check for a paragraph repeated word for word in one document (26 December): five repositories contain 27 repeated texts, many deliberate. Name the whole path when a personal home path is refused (26 December), so that a counted exception says which path it accepts: one adopter found 117 occurrences of the bare roots, most of them necessary.

- **Distribution.** Stage tagged installations and specifications (17 December) when installer support is agreed. Maintain the imported Markdown writer in a fork of the original project, keep one patch branch per upstream state without rewriting any branch, and verify that the snapshot equals the corresponding patched tree (26 December). The form of the imported snapshot still needs a design. See (`[TOOLS-dec:linter:adopted-markdown-writer-fork-route]`).

## Declined

- Recording which policy noticed each unreadable file would change no result. When a shared file cannot be read, every comparison that may depend on it already stops.

- Writing some assembled pages although a folder could not be listed could miss an untracked file there. In `tracked-exclusive`, one such file forbids every write. The command would also have to report success beside a failed read.

- Letting `burn` compare one owner or folder while another cannot be read could remove a valid exception. File names outside the selection decide what counts as a file reference.

- Letting `project` write although a file is missing or cannot be read could produce a matrix or index without that file's entries.

- Letting `fix` go on with unread files, or checking only the edited files for uncommitted changes, could miss a test that already uses the same name.

- Compiling a byte regex for every path rule raised median check time on a large tools checkout from 2.716 to 4.430 seconds in three runs each on 28 December 2026.

- Reporting a bare pipe in a table's code span would flag literal code. Five repositories measured on 26 December contain no such case and 27 escaped pipes. The package guide shows authors how to write `\|` because GitHub splits a cell at a bare pipe.

- Checking installed-document reachability belongs with publication because only that step sees all destinations.

- Checking citations in fences would reject examples that illustrate invalid syntax.

- Generating routes to invariants in contributing guides would omit the reasons to read particular rules first.

- Detecting deleted headings would require guessing whether an uncited heading disappeared deliberately.

- Checking internal identifiers in commit messages belongs with publication because a checkout may lack history. `labels.refused-patterns` already covers tracked prose.

- Requiring every paragraph or display to mint a label would turn explanations into separate claims.

- Treating letter-suffixed numbers as list markers would change the parser’s interpretation of ordinary prose.

- Imposing reader and grammar limits needs evidence of a workload that warrants them.

- Comparing target paths misses modules and reports targets without tests.

- Reporting every Python test name flags helpers beside selected tests.

- Reading pytest settings would tie selection to one framework.

- Embedding the guide in JSON help makes it hard to read.

- Writing pins inside documentation attributes and one-line blocks adds two spellings without a known need.
