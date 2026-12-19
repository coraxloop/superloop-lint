# Contributing

Use the reviewed source tree and run `ci/gate.sh` from the repository root. The gate runs format, clippy, documentation, tests, release build, and the linter's own check and formatting check. Record the source commit, lockfile, compiler, Python version, gate wall and resource samples.

Dependencies resolve from the public `superloop-tools-shared` v0.24.0 release commit (`592b746d`). Release qualification also requires the predecessor comparison and pack cut, replay and archive acceptance. Keep the two tools-owned declaration assertions in tools.
