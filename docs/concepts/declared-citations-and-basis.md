# Declared citations and basis

An adopter needs authored data under the ownership discipline of prose without turning every string into documentation. Authors need to know which values are references and where duties explain their purpose. Workers repairing findings need the selected site, failed obligation and target. Maintainers moving a label's owner need stale endpoints to fail against supplied registries. Introduce declared TOML citations first, then an independently activated basis policy, while settling basis spelling now.

## Requirements, definition and scope

No new invariant is proposed or minted. The feature requirement is: “Every value at a selected site resolves as one whole citation or raises a finding; a selection that reaches no value raises a finding.” This extends (`[req:conformance:graph-no-dangling]`), alongside snapshot and verdict requirements (`[rule:lintcontracts:snapshot]`) and (`[rule:lintcontracts:verdicts]`). It does not promise detection of every deleted array element.

Extend (`[req:conformance:graph-resolution-space]`) to say: “Declared data citations resolve in the same registries and the same pass.” Carrier-independent reach would be inaccurate: root code and root prose differ. Choose prose reach for TOML because these are authored records, applying (`[rule:lintcontracts:references]`) and (`[rule:lintcontracts:ownership]`) rather than treating data as implementation code.

Basis is defined as an explicitly authored typed relation; ordinary citations do not contribute basis edges. Its policy requirement is: “The declaration alone decides which homes owe a basis; removing an annotation is reported as missing and never removes the obligation.” This uses explicit declaration and reference boundaries (`[rule:lintcontracts:declarations]`) and (`[rule:lintcontracts:references]`).

The basis policy's documented scope is structural assurance, not proof: success establishes required annotations, admitted targets and routes, never the truth of reasons or unseen external justification. Reports name local, imported-terminal or paper targets and identify consumer-declared classifications. The intent-versus-proof distinction follows (`[rule:lintcontracts:ownership]`). The text behind the imported registry entry named inv:labels:total-resolution was not located; the entry alone is not authority for this design.

## TOML values and declarations

A citation is the entire decoded string at a selected site, spelled OWNER::kind:area:slug. OWNER names a registered owner. An address naming the citing file's own owner maps to the same-owner citation form, avoiding self_qualified_import. Other addresses map to imported forms. All use ordinary registries, direct may_cite reach and prose restrictions: root-owned TOML cannot cite member-package policy downward merely because the manifest reaches it. No data value mints a label.

Select literal normalized repository-relative files within the existing universe and partitions. Absolute paths and parent traversal are invalid declarations; selection cannot revive ignored files or reattribute owners. Missing files, ignored selections and owner mismatches are findings naming the declaration and actual corpus state. An ignored-file finding identifies the exclusion; an absent-file finding identifies absence. Neither is successful empty coverage.

This worked proposed schema requires a catalogued policy and dedicated decoder; it is not accepted by an unchanged binary. Existing owners.toml attributes docs/inputs/deployment-edges.toml to PEERNETWORK. Put the instance in .linter/policy-data-citations.toml:

```toml
namespace = "class.linter.policy.labels.data-citations"
version = [1, 0, 0]

[set.toml-citation]
endpoints = { segments = [{ key = "edges" }, { each = true }, { key = "endpoint" }] }

[owners.PEERNETWORK.toml-citation]
include = [{ name = "deployment-endpoints", toml-citation = "endpoints", pattern = '%s"docs/inputs/deployment-edges.toml"' }]
```

Add `{ owner = "PEERNETWORK", policy = "labels.data-citations" }` to the existing policies array in .linter/policies.toml. Under the existing class.linter.lists envelope in .linter/lists.toml add:

```toml
[PEERNETWORK."labels.data-citations"]
allowances = []
```

The file pattern uses existing ABNF, constrained in the first slice to one literal normalized path. The segment array has a dedicated codec: each element contains exactly one of key (string), index (nonnegative integer), or each (boolean true). Unknown fields, multiple tags, false each and negative indices refuse configuration. Generic fields_of cannot decode this array; adoption requires a dedicated decoder. These illustrative identities are schema vocabulary, not minted labels.

Key segments name decoded TOML keys: a quoted key containing a dot remains one key. Indices are zero-based; each selects array elements only. Ordinary and inline tables have identical paths, as do array-of-table entries and arrays of inline tables. Nested arrays require explicit segments. Overlaps deduplicate physical values and retain declaration provenance. Whole-file mode is absent: mixed envelopes and metadata are not citation slots.

Every selected value must be one complete citation string; ordinary words, empty strings, mixed prose and non-string values raise findings. Unselected values and comments remain data. A required key missing from a surviving element raises a finding. Empty arrays and selections reaching no values raise findings. Deleting an entire element from a nonempty wildcard-selected array is not detected: expected-edge inventory checking would be a separate feature.

The policy requires the existing local and imported citation-resolution policies and owners.reach-conform, with their transitive mint well-formedness and uniqueness prerequisites and paired lists validated rather than activated implicitly. Its list codec is fingerprint allowances at the owner-policy pair. Allowances may explicitly tolerate stale endpoints; reports retain the finding and tolerated flag, so success under allowances is not a claim that every address is current. No allowance bypasses configuration refusal.

Malformed declarations, missing required lists or activations, and invalid imported registries refuse preflight with status 1 and no result. Missing selected files or keys, unreadable selected sources, malformed source TOML, invalid values and failed resolution produce findings. A completed judging command publishes them and returns 3 when failing findings remain; informational commands retain their existing semantics. This follows (`[rule:lintcontracts:verdicts]`).

Diagnostics carry the file, one-based line and character column at the value's opening token, concrete key path, selecting entry, citing owner and attempted target. Missing keys locate their containing element; missing files locate the declaration. Decoded escapes do not supply source offsets. Location currently stores only a start offset: retaining a full original byte span is additional work, not an available primitive or first-slice prerequisite. Unknown owner, missing label and forbidden reach remain distinct. When resolution identifies a moved label, the repair names its new owner and renders NEWOWNER::kind:area:slug, never Markdown or acute-delimited syntax.

## One carrier and visible results

Add one named entry point, proposed as CorpusPlan::data_citation_sites, selecting and decoding the data carrier into located occurrences. Every citation-harvesting path uses it: ordinary analysis and its check, report, coverage, shape and export consumers, harvest_citations_with_plan, and verify_write_guard. Projection and maintenance paths invoking these harvesters inherit the same input. Empty code surfaces in prose-only callers must not suppress data citations. Callers consume the same loaded snapshot and plan under (`[rule:lintcontracts:isolation]`); no command gets a second declaration interpreter.

Citation-sites export belongs in the first slice. Every resolved TOML site enters its existing 1.0.0 path-and-address shape, which has no coordinates; diagnostic key paths do not change that format. Public-cut tests cover included TOML citing an excluded definition and the necessary public.unpublished treatment. A carrier that checks references but omits them from public-cut input leaves the adopter's failure unresolved.

TOML sites have no containing mint. Preserve the graph contract: they resolve but create no graph edge, like pre-mint citations under (`[req:conformance:graph-no-dangling]`). A label cited only by TOML can remain a graph orphan, and hub counts measure minted-source edges, not all references. Document that distinction in reports. Extend reverse lookup to use the resolved-site collection and include TOML sites with file and key path, separately identified as having no source mint; do not fabricate nodes. This extends the incoming-site account in (`[verif:conformance:graph-report]`) while retaining graph arithmetic.

## Basis coverage and spelling

There is no implemented relies or realizes relation in this source. Ordinary citations check references; may_cite declares owner reach. Outline tracking compares declared Head and Document cells against document heads in both directions, with optional Entry cells. These forms already fit reference existence and document-content tracking, but none asserts that a duty serves a target or defines a basis route. Basis adds a typed relation, not another spelling for arbitrary graph reachability.

Select duty kinds within declared participating Markdown documents. Every matching labelled home owes a basis unless a named exemption supplies a nonempty reason; validate exemptions against selected homes and report stale names. This combines kind-based coverage with explicit descriptive exceptions, following the non_participating precedent without exempting whole owners. A new matching duty is checked automatically. Unlabelled duties and semantic misclassification remain review responsibilities; existing head-conformance policies help expose unlabelled environments. Roots may be declared by kind or identity, with reasons for accepting that foundation. Refuse overlapping root and duty classifications unless a named exemption removes the obligation.

Within declared documents, report basis annotations at homes outside duty selection, including exempt homes, or in front matter with no home. Otherwise authors could mistake prose for enforced justification. Outside those documents, annotations retain ordinary prose behavior. Reports expose selected documents, duty kinds, roots and exemptions so that the boundary is visible.

The spelling is basis{TARGET; REASON}. TARGET is either one ordinary parenthesized label citation or paper followed by one doubled-backtick exhibit identifier, under, and an ordinary parenthesized specification citation. Keep existing citation delimiters. Place one annotation in a prose paragraph within the duty's flat extent: from its head block to the next environment head, next heading of any level, or document end, whichever comes first, matching shape.rs. It cannot inherit from a parent or borrow from a child. Displayed examples and fences do not count.

The separator is the first unescaped semicolon after a complete target. The reason is nonempty text; subsequent semicolons are ordinary reason text. Outside citation and exhibit tokens, backslash escapes backslash and either brace; an unescaped closing brace ends the annotation, an unescaped opening brace or unknown escape is malformed, and nested annotations are forbidden. This rule operates on source spelling before Markdown escape reduction. Soft line breaks are allowed within the paragraph. Exactly one annotation is permitted per duty; duplicate, malformed and absent forms receive separate findings. Reasons are retained for review, not sentence-counted or judged true. Their ordinary citations resolve but add no basis edges.

Local targets must resolve and belong to permitted target kinds and either selected duties or accepted roots. Invariants, decisions and requirements are initial candidates; principles and goals require explicit admission. A root kind can terminate a route without individually listing every root label. Imported-terminal targets must resolve, pass may_cite and appear in a consumer-declared public-contract set. Import alone does not establish contract status. An imported kind used by a label refuses before resolution only when the registry and consumer both declare environment names for that kind but share none. A consumer can add a shared environment declaration or use a compatible registry when an ownership move changes the names.

A paper target pairs a resolved specification anchor with a displayed identifier present in a declared exhibit inventory carrying a stable bibliographic locator. A paper-like string alone is insufficient. Report the pair and its consumer-declared paper classification; checking whether the reason implements its predicate remains review. Imported-terminal and paper targets stop traversal without certifying external routes.

Circular means a directed cycle among local basis edges, including self-edges. Exclude ordinary citations, outline links and citations in reasons. Report each cyclic component with a deterministic witness route, edge locations and duties reaching it. Missing annotations, unresolved targets, disallowed classes and missing continuations have distinct findings. Only admitted roots, imported terminals and accepted paper pairs terminate successfully.

## Slices and evidence

Share plan selection, attribution, resolution and diagnostic provenance; keep TOML keys and labelled-home selection distinct. The first TOML slice includes literal files, the segment codec, graph limitations and reverse lookup, citation-sites export and public-cut behavior. Focused fixtures cover own-owner addresses, moved-owner repair spelling, root-to-member refusal, imported reach, malformed values beside untouched data, quoted dotted keys, inline tables, Unicode positions, ignored versus absent files, missing keys, empty arrays, wildcard deletion limits, allowances, reverse lookup and export/public-cut results.

The first basis slice includes kind-selected documents, named exemptions, kind-declared roots, the agreed spelling, local and imported targets and route checks. Fixtures cover a newly added duty without an explicit name entry, an annotation outside duty selection, exemption drift, flat placement boundaries, escapes, duplicates, wrong classes, disjoint used imported kind environments, self-cycles, longer cycles and harmless ordinary citation cycles. Without activation, existing annotations remain prose with ordinary citations checked. Paper enforcement follows with inventory membership tests; unsupported paper targets must not pass an activated policy silently. No authored reasons are automatically rewritten. Further syntax combinations and scale testing remain backlog.

The specification and source agree on the retired types key, shared snapshot, ownership and reference boundaries. One observed drift remains: (`[rule:lintcontracts:burn-families]`) describes tracking columns as head, document and entry, while the implementation makes Entry optional. This observation does not authorize changing either. Full source spans likewise remain explicitly additional work. These features extend the cited contracts rather than introduce new invariants.

## Questions and guidance for adopters

Please choose documents and duty kinds to cover, named descriptive exemptions with reasons, root kinds or identities, permitted local target kinds, and imported contracts you accept. If using paper targets, supply specification anchors, the exhibit inventory and stable publication locators. In particular, confirm whether principles and goals are permitted targets and roots. These classifications are yours; the checker will not infer them from prose.

Write basis{TARGET; REASON} once within each duty's flat extent, using an ordinary parenthesized citation for TARGET, or the paper identifier-under-specification form above. Use backslash escapes for literal braces and backslashes; semicolons after the separator belong to the reason. Existing prose can adopt this spelling now. Enforcement waits for a release supporting the policy and your explicit activation; ordinary citation checks continue in the meantime.
