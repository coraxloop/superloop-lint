# Linter backlog · `spec:lintbacklog:plan`

A clean check should mean the linter read the right files. When it finds a problem, the author should know how to fix it. Once those answers are reliable, we can make them cheaper to obtain.

- **0.37.0** tells authors what to type before offering an exception.
- **0.38.0** cuts waiting time and removes redundant code.

Beyond these releases, requests guide work on interoperability, publishing and authoring conventions. We decline checks that would turn examples or writing preferences into obligations. Dates record requests or observations in 2026. S means a local change, M spans several components and L needs staged work.

## 0.37.0 — Repairs authors can apply

### Offer the repair first (M, 25 December)

**Need.** A missing test label can leave recording an exception as the only suggested command.

**Change.** For missing or wrong test labels, show `superloop-lint fix --profile test` and its `--write` form. Direct stale indexes, matrices and constant pins to `project --write` and stale assemblies to `assemble --write`. Explain how to attach a headless mint, correct an uncatalogued or misclassified head and assign an unaccounted path before offering allowances.

**Done when.** Following each suggestion clears its example without adding an exception. Empty input and missing ownership get different advice.

### Keep foreign read failures out of allowance records (S, 26 December)

**Need.** Owner A can cite a test in owner B's Python file. If B's census read or parse fails, `burn --append` can record A's unresolved citation as an allowance even though the graph is incomplete.

**Change.** Make a label-graph pair incomplete when any owner's read or parse failure can affect its resolution.

**Done when.** A's list stays unchanged after B's failed read and the result explains the skipped pair.

### Return failed reads from every library result (M, 26 December)

**Need.** Library coverage, report, export, citation-sites and citation harvest functions can discard census or citation read failures.

**Change.** Carry those failures in their existing result types and keep their callers from treating a partial scan as complete.

**Done when.** Each entry point returns the failed path and cause on a one-time reader failure.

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

**Change.** Move the package README’s area register with its anchors. Correct examples, observation coverage, matrix rules and the distinction between activated and whole-tree coverage. Explain root reach and how different tracked inputs change file citations. Show `\|` for a literal pipe in a table cell, including a code span. Consolidate outdated design notes around shipped decisions.

**Done when.** Examples work from a clean checkout, links resolve and historical instructions cannot be mistaken for current ones.

## 0.38.0 — Less waiting and less code

### Measure the same work before optimizing (S, 25 December)

**Need.** On one loaded machine, 0.30.1 used about 60% less processor time than 0.28.0. A further gain in 0.34.0 is not established.

**Change.** Repeat three serial comparisons on identical inputs before choosing the next bottleneck. Measure the full gate and its test portion before and after the changes below.

**Done when.** The comparison reports median user CPU and wall time separately, identifies the largest remaining cost and verifies equivalent results.

### Keep special files from blocking checkout reads (S, 25 December)

**Need.** A pipe replacing a path under `git-tracked` or `as-written` can block a read indefinitely.

**Change.** Check file type before opening selected paths in those modes.

**Done when.** A pipe produces a finite finding instead of hanging.

### Align fallback package naming (S, 25 December)

**Need.** `adoption.rs` derives names differently when the optional owner naming file is absent.

**Change.** Reuse the effective owner derivation shared by planning and matrices.

**Done when.** The same package derives one owner in all three readers.

### Parse table rows once (S, 25 December)

**Need.** `validate_table_rows` parses masked Markdown twice before serialization parses it again.

**Change.** Reuse one parsed table traversal for row validation and formatting.

**Done when.** Formatting keeps the same bytes and rejects the same bad rows with fewer parses.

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
- **Authoring.** Revisit table heads (25 October), authored to-dos (3 November), exported head text and display delimiters (7 December), and sibling test citations (25 December) with concrete examples and agreed conventions. On request, consider an opt-in check for a paragraph repeated word for word in one document (26 December): five repositories contain 27 repeated texts, many deliberate.
- **Distribution.** Define a fallible library interface (7 December) when an embedder needs it. Stage tagged installations and specifications (17 December) when installer support is agreed.

## Declined

- Reporting a bare pipe in a table's code span would flag literal code. Five repositories measured on 26 December contain no such case and 27 escaped pipes; the 0.37.0 guide should instead show authors to write `\|` because GitHub splits a cell at a bare pipe.
- Checking installed-document reachability belongs with publication because only that step sees all destinations.
- Checking citations in fences would reject examples that illustrate invalid syntax.
- Generating routes to invariants in contributing guides would omit the reasons to read particular rules first.
- Detecting deleted headings would require guessing whether an uncited heading disappeared deliberately.
- Checking internal identifiers in commit messages belongs with publication because a checkout may lack history. `labels.refused-patterns` already covers tracked prose.
- Requiring every paragraph or display to mint a label would turn explanations into separate claims.
- Treating letter-suffixed numbers as list markers would change the parser’s interpretation of ordinary prose.
- Imposing reader and grammar limits needs evidence of a workload that warrants them.
