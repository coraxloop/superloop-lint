# Contributing

Use the reviewed source tree and run `ci/gate.sh` from the repository root. The gate runs format, clippy, documentation, tests, release build, and the linter's own check and formatting check. Record the source commit, lockfile, compiler, Python version, gate wall and resource samples.

For changes limited to tracked Markdown outside fixtures and generated regions that is not a test or build input, use the binary built from the last fully gated base commit for a complete-tree `check` and tracked-Markdown formatting check; record that source commit and binary identity. If the binary is unavailable, run the full gate. Contract changes also run affected behavioral tests. Package READMEs listed in `meson.build` are build inputs and are not exempt; neither are Rust doc comments, declarations, code, dependencies, other build inputs or generated artifacts. Every release runs `ci/gate.sh` at the release commit.

Dependencies resolve from the public `superloop-tools-shared` v0.24.0 release commit (`592b746d`). Release qualification also requires the predecessor comparison and pack cut, replay and archive acceptance. Keep the two tools-owned declaration assertions in tools.

Add each new request to a related item in the [backlog](docs/backlog.md) or create a dated item there. Remove an item in the release that delivers it.
