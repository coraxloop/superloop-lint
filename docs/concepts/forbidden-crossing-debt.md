# Forbidden crossing debt

**Status:** Implemented by [allowance maintenance](../design/allowance-maintenance.md). This concept records the original problem and rationale; current declaration guidance is in the contract and package README.

## Readers and problem

Authors adopting citation boundaries on an existing tree need to repair crossings over many commits without permitting new ones. Maintainers need a failed check to distinguish a forbidden citation from an obsolete tolerance. A useful register records specific tolerated findings, shows each repair in review, and loses capacity as repairs land.

Subject allowances belong to the citing owner's emitting policy. Each row names a finding kind, its subject and a positive maximum. Blocked imports belong to `labels.citations-local-resolve`; unreached imports belong to `labels.citations-layer-conform`. Lists do not activate policies or repair invalid declarations, under (`[rule:lintcontracts:declarations]`). Tolerance does not change citation reach under (`[rule:lintcontracts:ownership]`). Tolerated findings remain visible; absent and excess occurrences block under (`[rule:lintcontracts:verdicts]`).

The earlier implementation hashed the entire serialized finding, including location. The current row names the finding kind and natural subject, so moving a citation within the owner's share retains its identity. A repaired crossing leaves unused capacity until a complete burn write lowers or removes its row. Neither a zero migration-family census nor absence from an incomplete report establishes that a crossing has gone.

## Repair and review

Extend existing control observation and lowering rather than introduce another census. After complete observation of a supported owner-policy pair, lower each maximum to the smaller of its previous value and observed count; remove zero-count rows. Preserve incomplete pairs with explanations while other pairs and path-count lowering proceed. For fingerprint observers, completeness requires an execution route, a nondeferred pair and no evaluation-failure finding attributed to that owner or left unattributed. Ordinary policy violations are not evaluation failures.

Check reports unused capacity as a failure, like stale path-count entries. Its message directs maintainers to repair the register with burn write; missing or exceeded tolerance directs them to repair the tree or run burn append and review its diff. Emit this finding only during check attribution so it cannot block admission of the writer that fixes it. Check remains read-only. Authors run maintenance and review its diff; upgrading an existing excess register costs one authority-free burn write under (`[rule:lintcontracts:maintenance]`). Growth remains exclusively on the explicitly invoked append path under (`[rule:lintcontracts:burn-families]`).

## Separate growth and cleanup

Generate the register in two directions. `burn --append` observes selected owner-policy pairs, adds absent subjects and raises insufficient maxima to observed counts. `burn --write` lowers excess maxima and removes zero rows. Neither performs the other's work. Repeatable owner and policy selectors limit their scope; incomplete pairs remain untouched with reasons. Deferred, unsupported and planless pairs are unavailable by design and receive explanations only; failed evaluations receive failure findings. The same model covers path-count families through their own recognizers and existing semantic eligibility, without changing their per-source identities.

Growth is an explicit author action whose diff review reads. Cleanup can be routine without silently admitting defects. Handwritten stdin requests and authority batches have retired in favor of observed generation, following the adopted revision of (`[rule:lintcontracts:maintenance]`) and (`[rule:lintcontracts:burn-families]`). Audit is the read-only preview. Reports list additions, increases, decreases, removals and skipped pairs with reasons.

Each direction is idempotent on an unchanged, completely observed tree. Increase followed by decrease leaves observed counts for eligible selected pairs. Check names append or repair for untolerated findings, write for unused capacity, and repair alone for untolerable kinds. Neither command invents configuration or makes an incomplete observation zero.

## Readable subjects and upgrade

An allowance names a finding kind and its subject, with a maximum, under the governing owner and policy. Crossings name the far owner and label together, because labels are unique within an owner; import-form findings use their already carried prefix and label, without resolving another owner field; local label findings name their label; other natural subjects include an asset, head text or corpus. The design enumerates every admitted kind and its exact fields. Producers expose missing labels directly. Malformed constructs without a reliable subject become untolerable rather than retaining an opaque fingerprint escape hatch.

Count each kind and subject across the owner's whole partition, independent of file or position. A repaired citation site can therefore be spent by a new site of the same kind and qualified label elsewhere before lowering. Another kind or label cannot spend it. Duplicate mints count duplicates, not all mints. This consciously broadens permission from a particular site to the named thing: it buys readable review and survival across document movement. Reasons and diagnostic wording no longer identify permission.

For example, `{ finding = "unresolved_citation_blocked_import", label = "rule:transport:framing", target_owner = "TRANSPORT", maximum = 3 }` permits three emitted findings of that kind for that label in the declared owner-policy pair. Matching is exact, with no wildcards. Append generates this typed form at the observed count, and audit reports it. Shrinking and unused-capacity failures work on these subjects.

Retire fingerprint tolerance. Legacy rows remain readable for maintenance but become stale at upgrade. Audit reports stale legacy rows and observed typed subjects independently; check findings and the upgrade diff supply review evidence without digest association. Authors append typed rows on the one growth door and burn write removes stale rows. All adopters must re-derive their allowances once; subjectless failures must be repaired. No conversion operation or automatic permission transfer is introduced.

## Boundaries

These choices retain the verdict and ownership contracts under the revised maintenance and append protocol. Repository review remains responsible for changes across history and direct register edits. Maintenance takes no lock; callers manage concurrent runs. The decoder reports malformed row fields with owner, policy and row index.

Colliding derivations and duplicate claim mints remain tolerable during adoption: counted, visible debt that shrinks is not an exemption or a valid unique mint. Near misses remain advisory and receive no rows. Retiring requests removes choice within a pair: append admits every observed tolerable subject, using counts when it runs. Provenance lives in commit and review. There is no output receipt; stdout can be redirected. Unlocated evaluation failures make all pairs incomplete, so an unreadable source cannot look like repaired debt.
