# superloop-lint

This is the `superloop-lint` repository at <https://github.com/coraxloop/superloop-lint>. It contains the linter, its `superloop-publication-profile` library, and the adopted `pulldown-cmark-to-cmark` writer. The linter checks labelled repositories and formats their Markdown. Package documentation is under `packages/`.

`Cargo.toml` pins six shared crates to the public `superloop-tools-shared` v0.24.0 release commit `592b746db626348153f69a2501c2b1f3b3742ace`. This includes the dev-only `superloop-test-support` crate. The linter has no dependency on the tools source repository.

Follow the [backlog](docs/backlog.md) for planned releases and decisions on requests.

## Build and install a release

For either route, select `vX.Y.Z`, verify the tag and its commit signatures with the Corax Loop public signing subkey, and check that the tag names the package version and a clean `HEAD`; retain the resolved commit. (`[TOOLS-rule:deployment:tag-before-install]`) (`[TOOLS-verif:deployment:tag-provenance]`)

For a plain Cargo build, start in a clean checkout of that tag and run:

```sh
SUPERLOOP_LINT_RELEASE_TAG=vX.Y.Z cargo build -p superloop-lint --release --locked
```

`--release` selects optimization; `SUPERLOOP_LINT_RELEASE_TAG` makes the program report a release identity, while a build without it reports a development identity. Run the resulting program with `--version`, read its JSON on stderr, and stop if its release state, tag, repository or commit disagrees with the verified source. (`[TOOLS-spec:output:linter-build-identity]`)

The first build fetches the shared crates from the public `superloop-tools-shared` Git repository and registry crates; `--locked` does not mean offline. To use a cache, run `cargo fetch --locked` on a connected machine into the chosen Cargo home, retain its Git and registry inputs, then build with `CARGO_NET_OFFLINE=true` in that Cargo home.

For an estate installation today, an administrator builds the verified tag separately in each execution domain, checks the program's `--version` JSON as above, and records the binary digest, source commit, toolchain, domain and destination in the tools' 14-key build record with `repository` set to `superloop-lint`. The administrator checks the record's digest and source against the built program and verified tag, re-resolves the tag immediately before live installation, then installs the plain `superloop-lint` name and retains the tagged copy `superloop-lint-vX.Y.Z` with its record; installed callers read that record and tagged copy. Host and node builds use their own toolchains and destinations, such as `~/.local` and `/usr/local`. (`[TOOLS-rule:buildcontracts:build-provenance]`) (`[TOOLS-rule:deployment:host-builds-from-tags]`) (`[TOOLS-rule:buildcontracts:installation]`)

See [Standalone linter installation](docs/concepts/install-form.md) for the design and planned root build.

Run `ci/gate.sh` from the repository root. Release qualification also compares predecessor behaviour and verifies the tools pack's cut, replay and archive acceptance.

For the tracked-Markdown-only gate exception, see [Contributing](CONTRIBUTING.md). Every release runs `ci/gate.sh` at its release commit.

See `EXTRACTION.md` for source provenance and transformations.

The linter's contracts and conformance documents are in `docs/spec/` under their original labels. The shared machine-output contract remains in the tools repository.
