# Extraction record

This is a historical provenance record, not current dependency or build guidance. See `Cargo.toml` and `CONTRIBUTING.md` for current inputs and gates.

Source: `superloop-tools` v0.22.0 release merge `d9019fc18f314b312827057cbd48a62511eda829`. The linter's earlier history remains in the tools repository. This repository starts a new history from the reviewed source closure.

Copied package paths:

- `packages/superloop-lint/`
- `packages/pulldown-cmark-to-cmark/`
- `packages/superloop-publication-profile/`

The writer is adopted from Byron's `pulldown-cmark-to-cmark` v23.0.1, upstream commit `8e153a295d2d5c1fc7e092c1129b72e8e0f305bc`, under Apache-2.0. Its local provenance and licence remain in its package.

Transformations:

1. Constructed a three-package workspace with the source workspace's Rust edition, toolchain floor, dependency features and lint levels.
2. Pin six dependencies to public `https://github.com/coraxloop/superloop-tools-shared` at v0.22.0 release commit `8860cf0f7ade010b190e503c39cd76448f5ea1be`. They include the dev-only `superloop-test-support` crate used by `tests/corpus.rs`. No dependency resolves from the tools source repository.
3. Changed the build script's public-commit and release-tag input variable names from tools to linter and reapplied the upstream source-identity API change: `watch_paths`, `OverlayPolicy` and `observe` now come from `superloop-source-identity`. The script observes this repository's root. Its policy is `OverlayPolicy::new(&[], &[])`: `Cargo.lock` is committed in the public tree, `public-set.toml` is absent, and the gate adds or modifies no root files beside the public commit. Ignored `target/` and `tmp/` are local build outputs, not a committed overlay. A future private build overlay would need an explicit policy and release-qualification decision.
4. Copied `ci/test_docstring_carrier.py`, the portable Python test fixture, and the source toolchain file and code/document licences.
5. Omitted `declared_surface.rs` and `owner_reconciliation.rs`, which assert tools' `.linter` declarations; omitted the tools-manifest assertion in `public_set.rs` and the shared-publication manifest assertion in the publication-profile test. Their portable fixture contracts remain.
6. Added this repository's own declarations, contributing guide, changelog, README and gate. Tools' declarations and `public-set.toml` stay with tools. The own declarations retain imported label registries for citations into tools and orchestration. The tools registry was exported from the frozen tools checkout; the orchestration registry was copied from its committed import snapshot. The shared kind relation was copied from the frozen tools declaration with this repository's namespace.
7. Exported the `SUPERLOOPBYTEMATCH` label registry from the frozen tools checkout for a retained citation, and removed the three stale generated test-index rows for the tools-owned assertions.
8. Retained the source-identity API used in the tools v0.22.0 release. The upstream `tests/declared_surface.rs` and `tests/owner_reconciliation.rs` stay in tools because they pin its declarations. Moved `docs/spec/linter-contracts.md` and `docs/spec/linter-conformance.md` here with unchanged labels. The tools repository retains `docs/spec/output.md`, including the shared machine-output contract.
9. Compared the copied package paths at tools development commit `322cadca1bdb75fa55bc7880e03ba2f67c7abd84` and release merge `d9019fc18f314b312827057cbd48a62511eda829`; the diff was empty.

The dependency resolution, compiler and Python runtime used at each gate are recorded in its output and lockfile. No tools history was rewritten.
