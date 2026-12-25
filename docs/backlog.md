# Linter backlog · `spec:lintbacklog:plan`

A clean check should mean the linter read the right files. When it finds a problem, the author should know how to fix it. Once those answers are reliable, we can make them cheaper to obtain.

- **0.36.0** accepts correct repositories and exposes failed reads.
- **0.37.0** tells authors what to type before offering an exception.
- **0.38.0** cuts waiting time and removes redundant code.

Beyond these releases, requests guide work on interoperability, publishing and authoring conventions. We decline checks that would turn examples or writing preferences into obligations. Dates record requests or observations in 2026. S means a local change, M spans several components and L needs staged work.

## 0.36.0 — Correct verdicts

### Import labels unless the registries contradict each other (S, 12 December)

**Need.** An unrelated difference between kind tables forces authors to replace checked citations with dated links.

**Change.** In the snapshot loader, collect environment names by kind on each side, combining ordinary and extension rows. For each kind used by an imported label, refuse only if both sets are nonempty and have no name in common. Name the registry, kind and both sets. Keep reservations local. A shared name suffices because the label does not identify its original environment.

**Done when.** The reported pair imports. Different `Document` rows, one-sided kinds and unused differences pass. A used kind with disjoint names fails even when defined only by extensions. Update the differing-kinds test and import guide.

### Accept valid tables inside quotations (S, 23 October)

**Need.** The formatter counts a quotation marker as a third cell in a two-column table.

**Change.** Count cells within the parser’s header and row ranges instead of splitting the raw block.

**Done when.** Quoted tables with outer pipes, inline code and carriage returns survive two passes unchanged after formatting, and an extra cell still fails.

### Ignore devices in exclusive checkouts (S, 7 November)

**Need.** A device mounted inside a checkout appears as an untracked change even though Git cannot store it.

**Change.** In the tracked-exclusive walk, keep only regular files, links and directories.

**Done when.** A named pipe passes without special privileges. Untracked files and links still fail, and replacing a tracked file with a pipe reports it missing.

### Reject aliases that hide local packages (S, 25 December)

**Need.** Omitting an optional naming file can let an imported name collide with a local package.

**Change.** Use the matrix reader’s full package name fallback in the plan’s collision check.

**Done when.** The same collision fails with no naming file and with an empty prefix. A distinct alias passes.

### Report a failed Python citation read (S, 7 December)

**Need.** A second read can fail after a successful probe and silently lose citations.

**Change.** Distinguish reader failure from the syntax error inside a successful reader response. Record the former with its file and cause alongside the mixed-runtime check before publication.

**Done when.** A reader failure after a successful probe exits 1 without a success stamp. A syntax error still gives one finding and exit 3. Valid citations resolve.

### Report incomplete configuration discovery (S, 7 December)

**Need.** A directory error can make a declaration appear absent.

**Change.** Share one checked directory listing between snapshot discovery and member selection. Sort unknown names. Defer broader loader changes.

**Done when.** An unreadable directory or entry names the failing location and stops the check. Entry order changes nothing.

## 0.37.0 — Repairs authors can apply

### Offer the repair first (M, 25 December)

**Need.** A missing test label can leave recording an exception as the only suggested command.

**Change.** For missing or wrong test labels, show `superloop-lint fix --profile test` and its `--write` form. Direct stale indexes, matrices and constant pins to `project --write` and stale assemblies to `assemble --write`. Explain how to attach a headless mint, correct an uncatalogued or misclassified head and assign an unaccounted path before offering allowances.

**Done when.** Following each suggestion clears its example without adding an exception. Empty input and missing ownership get different advice.

### Help readers find a mistyped label (S, 17 November)

**Need.** A label written above a test can differ from the label its name generates. The reader sees only an unresolved citation elsewhere.

**Change.** Look up the written label only for unresolved citations. Use the existing test inventory to explain the mismatch even when test checks are inactive. Optionally suggest a unique close match among reachable labels if cheap.

**Done when.** The citation names the test carrying the mistaken label and shows its derived label even when the spellings are far apart. Ties produce no guess.

### Explain how to start a check (S, 1 December)

**Need.** Five missing-file errors give a newcomer no way to distinguish a wrong directory from an unconfigured project.

**Change.** If the `.linter` directory is missing, give one refusal naming the root and `superloop-lint check --help`. Show required declarations and Python prerequisites there. A bad prefix refusal should show `LIB2-DOCS` and explain that each hyphen-separated segment starts with an uppercase ASCII letter followed by uppercase letters or digits. An unaccounted path should suggest `*PATHCHAR` when `*VCHAR` excludes its bytes.

**Done when.** A reader can correct the root, an invalid prefix and a partition missing spaces or non-ASCII names using the supplied advice.

### Catch personal home paths in shared prose (S, 12 December)

**Need.** Shared prose can expose an account name and point readers to a path only the author can use.

**Change.** Add an optional class to `labels.refused-patterns` for `/home/NAME` and `/var/home/NAME`. Recommend tilde spelling. Keep fenced commands outside the check for now.

**Done when.** Both roots flag real names. Uppercase placeholders, fences and archives belonging to owners without this activation pass.

### Make the file census predictable (S, 28 September)

**Need.** A blank exclusion list can stop a check, and callers cannot see how long it took.

**Change.** Skip empty lines and use the existing timed result and completion log. Leave overlap policy unchanged.

**Done when.** Empty and newline-only lists agree, direct times match and build reports stay deterministic.

### Give readers one accurate guide (M, 25 December)

**Need.** Conflicting matrix examples and a long area register make the package guide hard to use.

**Change.** Move the package README’s area register with its anchors. Correct examples, observation coverage, matrix rules and the distinction between activated and whole-tree coverage. Explain root reach and how different tracked inputs change file citations. Consolidate outdated design notes around shipped decisions.

**Done when.** Examples work from a clean checkout, links resolve and historical instructions cannot be mistaken for current ones.

## 0.38.0 — Less waiting and less code

### Measure the same work before optimizing (S, 25 December)

**Need.** On one loaded machine, 0.30.1 used about 60% less processor time than 0.28.0. A further gain in 0.34.0 is not established.

**Change.** Repeat three serial comparisons on identical inputs before choosing the next bottleneck. Measure the full gate and its test portion before and after the changes below.

**Done when.** The comparison reports median user CPU and wall time separately, identifies the largest remaining cost and verifies equivalent results.

### Read each Python file once (M, 8 December)

**Need.** Setup, test discovery and citation checking can each start an interpreter for the same file.

**Change.** After the failed-read repair, share one original scan across consumers. Keep verification of rewritten candidates separate.

**Done when.** Counters show one original parse per selected file and reader failures remain visible.

### Skip fully ignored directories (M, 25 September)

**Need.** A check can walk an entire build tree before discarding its contents.

**Change.** Prune only when the ignore rule covers every descendant and the tracked set has no entry below the directory.

**Done when.** Adding ignored build output leaves traversal work unchanged, while partial matches and missing tracked files still get checked.

### Format only selected documents (M, 6 November)

**Need.** A whole-tree format can rewrite archives and third-party documents.

**Change.** Add `fmt --root` using the existing plan to select participating Markdown. Preserve explicit path mode.

**Done when.** Preview and write select identical paths, excluded files remain untouched and traversal errors still fail.

### Retire duplicate test implementations (L, 25 December)

**Need.** Maintaining two versions of old readers makes changes harder to review.

**Change.** Move useful predecessor assertions to tests of the current plan before removing retiring functions and superseded carrier code. Remove stale dead-code allowances, reconcile promised finding order with output, correct the label tuple-order comment and test failed report publication.

**Done when.** The old implementations have no remaining callers, each distinct behavior retains a witness and the gate comparison records the effect.

### Verify the release archive and the extracted tree (M, 25 December)

**Need.** The source archive check has stopped at `burn_evidence` since 0.32.0, and a missing Meson installation prevents testing the extracted tree.

**Change.** Reproduce the archive failure, repair the failing evidence step and run the existing acceptance checks with Meson available.

**Done when.** The same release passes cut, replay, archive verification and extracted-tree acceptance with recorded results.

## On request

- **Interoperability.** Compare producer and benchmark cases (1 November) and check declaration compatibility with a small shared suite (11 December).
- **Authored evidence.** Resume basis checking (12 December) once the adopter chooses duties, exemptions, roots, target kinds and accepted contracts.
- **Authoring.** Revisit table heads (25 October), authored to-dos (3 November), exported head text and display delimiters (7 December), and sibling test citations (25 December) with concrete examples and agreed conventions.
- **Distribution.** Define a fallible library interface (7 December) when an embedder needs it. Stage tagged installations and specifications (17 December) when installer support is agreed.

## Declined

- Checking installed-document reachability belongs with publication because only that step sees all destinations.
- Checking citations in fences would reject examples that illustrate invalid syntax.
- Generating routes to invariants in contributing guides would omit the reasons to read particular rules first.
- Detecting deleted headings would require guessing whether an uncited heading disappeared deliberately.
- Checking internal identifiers in commit messages belongs with publication because a checkout may lack history. `labels.refused-patterns` already covers tracked prose.
- Requiring every paragraph or display to mint a label would turn explanations into separate claims.
- Treating letter-suffixed numbers as list markers would change the parser’s interpretation of ordinary prose.
- Imposing reader and grammar limits needs evidence of a workload that warrants them.
