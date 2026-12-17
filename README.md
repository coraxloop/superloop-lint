# superloop-lint

This is the `superloop-lint` repository at <https://github.com/coraxloop/superloop-lint>. It contains the linter, its `superloop-publication-profile` library, and the adopted `pulldown-cmark-to-cmark` writer. The linter checks labelled repositories and formats their Markdown. Package documentation is under `packages/`.

`Cargo.toml` pins six shared crates to the public `superloop-tools-shared` v0.22.0 release commit `8860cf0f7ade010b190e503c39cd76448f5ea1be`. This includes the dev-only `superloop-test-support` crate. The linter has no dependency on the tools source repository.

Run `ci/gate.sh` from the repository root. Release qualification also compares predecessor behaviour and verifies the tools pack's cut, replay and archive acceptance.

See `EXTRACTION.md` for source provenance and transformations.

The linter's contracts and conformance documents are in `docs/spec/` under their original labels. The shared machine-output contract remains in the tools repository.
