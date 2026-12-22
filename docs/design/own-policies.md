# Checking our own test documentation · `spec:ownpolicies:concept`

Maintainers use the source README matrices to find tests; reviewers use the in-source indexes to compare an implementation with its evidence. This note records the investigation and completed 0.31.0 adoption; it proposes no new invariant.

## Properties and policy choice

Keep test attestations consistent with discovered test identities, so renames cannot leave the inventory describing another function. Activate ``profile.tests-conform`` with its existing mint-well-formedness prerequisite. Keep published indexes and matrices equal to their source-derived projections, so additions, removals and changed claims reach readers. Activate ``projection.test-indexes-current`` and ``projection.test-matrices-current``; both require the test profile. This applies (`rule:lintcontracts:projections`), including its explicit absence markers and prohibition on inventing claims during generation.

Matrix derivation uses the full package name when the optional owner-names document is absent. A present document must carry exactly one text prefix-ignore entry or configuration refuses. A successful check of zero folders is no evidence about the existing matrices. This follows the configuration and dependency distinction in (`rule:lintcontracts:snapshot`) and (`rule:lintcontracts:verdicts`).

The document is optional for matrix derivation: the package manifest supplies the name, and removing no prefix is the derivation's base case. No required declaration is replaced by a per-file default. Other owner-name reconciliation readers retain their optional-document behavior.

Retain the five existing activations. Leave ``profile.claims-conform`` out of the first adoption: it closes the owner's authoring wave and demands a claim for every covered test, whereas projection freshness can honestly display an absent claim. Restore previously published statements now; author the remaining missing statements in a separate reviewed change, then activate it. Do not generate claims from function names or excuse them with blanket allowances. Other label/head/reach policies are separate adoption work, not prerequisites for these three policies; expanding this change to every policy would obscure its purpose.

## Evidence and classification

The deployed 0.30.1 checked a scratch copy of commit ``5655be229b7386f0966bc41314ff902204971ace`` with the four candidate policies and empty paired allowance lists added. Check exited 3: 240 failures and 51 warnings. Counts below classify diagnostic occurrences, not distinct tests.

|Policy|Repository debt|Policy friction|Linter defect diagnostics|
|------|--------------:|--------------:|------------------------:|
|``profile.tests-conform``|47|0|0|
|``profile.claims-conform``|169|0|0|
|``projection.test-indexes-current``|24|0|0|
|``projection.test-matrices-current``|0|0|0|
|Existing ``labels.mints-well-formed`` warnings|51|0|0|
|Other existing policies|0|0|0|

The missing attestations occur in seven source files, including 36 tests in ``data_citation.rs``. For example, ``malformed_selected_toml_counts_read_and_parse_failure`` has documentation but no final test label. The claims census has 133 unclaimed linter tests, 28 writer tests and eight publication-profile tests. A writer round-trip test such as ``deferred_footnote_math_blocks_round_trip`` deserves an authored statement of what equality it establishes; a label mechanically repeating its name would add nothing. These are authoring debt if the claims wave is closed, not evidence that every missing claim should be invented now.

The stale application index omits ``two_policies_on_one_empty_owner_make_one_advisory``. The 51 existing warnings are near-miss spans, such as a same-owner citation with stray brackets in ``docs/concepts/crateless-owners.md``; correcting notation is repository debt. No emitted diagnostic demonstrated a linter defect or a pointless obligation. The earlier 157-claim/20-index counts are not the baseline of this released tree; the fresh run gives 169 and 24.

The baseline had one linter defect outside those diagnostic counts: matrix activation silently checked zero folders. ``matrix::planned_folders`` skipped every source when ``Snapshot::declared_owner_names`` returned none. Matrix derivation now uses the full package name in that case, while the other naming readers retain their optional reconciliation semantics. The repository has no owner-names document.

A second scratch check supplied the existing owner-names document format with one empty prefix-ignore entry, meaning no prefix stripping. Without changing source or activating another policy, it discovered 13 folders, seven existing matrices and three stale matrices: the linter's ``src/README.md``, ``src/tests/README.md`` and ``tests/README.md``. These three additional findings are repository debt; that run exited 3 with 243 failures and 51 warnings. Six folders lack matrices and 16 of 92 indexed-source candidates lack indexes; the existing staged policies count those absences without failing them. Activation therefore promises freshness of published regions, not universal documentation coverage.

## Path to adoption

The snapshot loader refuses a present owner-names document whose prefix-ignore set is absent, empty, nontext or has multiple entries. Matrix derivation uses the existing owner-name spelling with an empty prefix when the document is absent. Regression cases cover activation without the document, malformed input and a single owner with several packages. Row probes cover the published README matrices. Do not use an empty folder count as success.

The three activations and their empty lists are installed. The absent owner-names document means no prefix stripping; a governed package whose name still cannot derive an owner yields a finding. The fixer inserted 47 attestations. Previously published statements on 88 tests are restored as authored claims, and the projection writer refreshes the indexes and matrices. Its second pass changes nothing. Linked index rows keep their 0.30.1 spelling; absent crate-root indexes stay absent because Rustdoc cannot resolve test links there. New indexes follow existing module documentation. No new census, exemption roster or maintenance command is needed.

The adoption includes snapshot validation and matrix derivation regressions, two existing registration files, 47 newly inserted test attestations, restored claims, refreshed indexes and matrices, and bootstrapped regions where a source or folder had none. The baseline count of 169 unclaimed tests is historical; the remaining claims adoption is a separate authoring review.
