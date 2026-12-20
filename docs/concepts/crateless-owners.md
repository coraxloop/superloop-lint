# Crateless prose owners

Several crateless prose owners are supported. Each can own independently checked documents. The designated root is foundational: root prose cannot cite another local owner's heads, including crateless heads.

For example, designate CONCEPT as root; declare DESIGN to CONCEPT, GUIDES to CONCEPT/DESIGN/PLAN, and PLAN to CONCEPT/DESIGN/GUIDES. Self reach is implicit: do not write self rows. These are direct permissions, not transitive closure. The guide/plan cycle is a declared permission, not an inferred permission or evidence that either document's argument is sound. Activate the applicable label policies for each owner and give the owners disjoint partitions covering the tracked corpus, including the repository's remaining files.

## Source evidence

Paths below are relative to this repository. The cited files contain the implementation paths; line numbers move with edits.

- `packages/superloop-lint/src/plan.rs` attributes a surviving path only when one partition row matches; zero and multiple matches produce findings. It installs declared owners, and `adoption.rs` registers every declared owner without requiring a crate. There is no single-crateless-owner limit in these paths. The singular root remains a distinct role, not the set of all crateless owners.
- `packages/superloop-lint/src/layers.rs` supplies self reach, structural reach to a crate-bearing root, and direct manifest reach. It accepts an explicit declared edge whenever at least one endpoint is not crate-bearing. `snapshot.rs` refuses redundant self rows and rows to a crate-bearing root. A crateless root has no implicit incoming permission.
- `packages/superloop-lint/src/layers.rs` reconciles crate-bearing source and target owners with manifest-derived admissibility in both directions. A crateless source is not compared to a nonexistent manifest; a crateless target is excluded from that comparison. Its declared edge is authoritative, not independently validated by a build graph. Tests in the same file cover crateless target and source reach and retained bidirectional crate reconciliation.
- `packages/superloop-lint/src/engine.rs` searches other owners' registries using the same reach obstacle function. A missing same-owner citation becomes wanting-import when a reachable owner minted it, blocked-import when the candidate is forbidden, or ordinary unresolved when no candidate exists. Ownership separation therefore changes citation spelling as well as permission. `depend.rs` harvests actually cited registered local owners for policy prerequisites; permission alone does not demand activation of every potentially reachable target.
- `packages/superloop-lint/src/layers.rs` forbids root prose imports from all other local owners, regardless of whether the target has a crate. Imported external registries are exempt. Crateless reach diagnostics point to `may_cite`; crate-bearing reach diagnostics retain manifest guidance.

This preserves exclusive attribution, explicit applicability, registered resolution and nontransitive reach under (`[rule:lintcontracts:ownership]`) and (`[rule:lintcontracts:references]`). It does not provide independent architectural evidence for prose edges: authors declare that authority.

## Contract wording

Under (`[req:conformance:current-owner-prefixes]`), repository prose may be partitioned among several crateless owners with one designated root; their prefixes come from declarations rather than member manifests. Under (`[rule:lintcontracts:ownership]`), crate-bearing reach is reconciled with manifests in both directions, while an edge with a crateless endpoint is declared in `may_cite`. Every owner structurally reaches a crate-bearing root, while a crateless root requires a declared edge. Root prose cites no other local owner's heads.

## Empty partitions

`packages/superloop-lint/src/application.rs` emits NothingGoverned if every activation has zero attributed paths; otherwise it groups zero-attribution activations by owner into one advisory listing affected policies. It separately deduplicates empty policy-surface warnings by policy. Owner emptiness differs from a policy selecting no relevant files in a populated owner.

An owner declared ahead of its files has one missing partition share. The advisory groups that cause while per-pair counts remain in the structured report. Empty owners do not imply non-application: (`[rule:lintcontracts:declarations]`) makes applicability an authored decision.
