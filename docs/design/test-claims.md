# Test statements, optional claim labels · `spec:testclaims:concept`

`profile.claims-conform` requires each selected covered test to say what its assertions show. An authored claim label is optional under (`[ORCHESTRATION-conv:testdocs:two-labels]`). A sentence lets a maintainer find behavior, a reviewer compare the promise with assertions, and the next author see what to write. A label alone cannot do that: before this change, 352 of this repository's 1,034 minted labels repeated function names, and only 54 tests cited another claim. One consumer passed the old policy while 435 of its 669 tests said nothing.

## Reader and projections

The shared reader in `claim.rs` takes documentation lines before the first trimmed `# ` heading, drops blank lines and lines holding only label occurrences of any kind, with or without an owner in brackets, one or several, and joins the rest with spaces. The check, in-file index, and folder matrix use this reader. The reader does not parse Markdown or judge grammar; a lone link or code example can pass, and review decides whether text truly describes the assertions. It works over Rust documentation, Rust doc attributes, and Python docstrings delivered by the census.

An unlabelled sentence appears in both test tables with an empty Area cell. A mint projects its statement and authored area; a citation keeps its citation cell and area. A defective claim line projects an em dash so its malformed occurrence does not become a second generated finding. Pipes are escaped, and table headers stay unchanged. Before this change, tables showed a sentence only above a claim label. Reading the mint's statement from all introductory lines also keeps a sentence visible if the test label is missing. Other labelled cells and citation cells retain their rendering.

## Finding and coverage

`MissingClaimStatement` has wire code `missing_claim_statement` and owner, asset, and location fields. Selected silent tests receive this finding with counted allowances keyed by test name. A valid citation needs no local sentence, including when its mint is silent: the mint receives the one statement finding. A defective claim line receives its own finding and no second statement finding. Existing placement, collision, and resolution checks apply to written labels of activated owners.

Coverage adds `undocumented` to the `claim` object in check JSON. `unclaimed` continues to count tests without authored labels and is no longer a documentation-gap count. `packages_closed` retains its wire name for the number of selected packages. The label graph still measures authored claims and witnesses. JSON readers accept the new finding code and counter; library callers update exhaustive `Finding` matches. The old allowance key is refused as unknown. Consumers rename that key, use `burn --write` to remove allowances for already documented tests, then use `burn --append` to record remaining gaps. The unused `closed_waves` re-export was removed.

The shared finding hint points to `burn --append` and warns that it may add or increase other allowances in the selected pair. No compatibility layer translates old keys or rows.

This repository activates `profile.claims-conform` for its owners with empty allowance lists.

## Choice and limits

Mandatory claim labels and generated function-name labels were rejected because neither supplies evidence. Sibling-test-label citations were deferred because they change resolution and convention semantics. A separate policy or warning was rejected because counted allowances already support staged adoption. The line reader was chosen over Markdown parsing to keep the check and both tables aligned with the existing raw-cell projection. It can admit weak text, so assertions and review remain necessary. Broad rewriting of existing claimed sentences and unrelated serialized names stays outside this release.
