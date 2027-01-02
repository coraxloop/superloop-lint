# Release checklist

## Before tagging

1. In a fresh clone of `superloop-tools-shared`, choose the newest signed release and read what it changes. Replace `TAG` with its tag and run `git verify-tag TAG` and `git verify-commit 'TAG^{commit}'`. Check both signing fingerprints against the [publisher’s fingerprint](../../README.md#build-and-install-a-release). Put the full result of `git rev-parse 'TAG^{commit}'` in all six `rev` entries in `Cargo.toml` and write the release version beside them.
2. Compare the [copied writer](../../packages/pulldown-cmark-to-cmark/README.md) with the newest upstream release. In the local writer’s README, list the changes we kept or left out and explain why.
3. Sign the release commit and run `ci/gate.sh` at that commit. Then run the [Windows check](../../README.md#build-and-install-a-release) in the same checkout. Stop on failure.
4. Finish the checks under [For maintainers](../../CONTRIBUTING.md#for-maintainers). If one of them changes a file, repeat step 3. Then sign the tag on that commit and publish both.

## For each build

Build separately for each destination with its own tools. Start with a clean checkout of the release. Verify the tag and commit as in the [build instructions](../../README.md#build-and-install-a-release). Check that the tag names `HEAD` and matches the workspace version. Keep the commit ID. (`[TOOLS-rule:deployment:host-builds-from-tags]`) (`[TOOLS-rule:deployment:tag-before-install]`) (`[TOOLS-verif:deployment:tag-provenance]`)

Run `SUPERLOOP_LINT_RELEASE_TAG=vX.Y.Z ci/gate.sh` with the verified tag. Stop on failure. Keep the first error and `Cargo.lock` if Cargo wrote one.

Optional: to check a public commit at build time, set `SUPERLOOP_LINT_PUBLIC_COMMIT` to its full commit ID. The build checks that claim against the checkout. The installed program reads the identity compiled into it.

If an advisory names a fix less than seven days old, copy the first `Cargo.lock` outside the checkout. Set `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE` to an age that admits the fix, run `cargo generate-lockfile` and copy the new `Cargo.lock` outside too. Compare the two copies. Review every other change and record it with the age and the reason. Rerun the command above with the same setting. It selects the versions again, so install the result only if its `Cargo.lock` matches the copy you reviewed.

Releases before 0.43.0 include the exact `Cargo.lock` they used. From 0.43.0 onward, if you have the `Cargo.lock` from the original build, start with that. Otherwise use a separate clean checkout to diagnose a failure. Run `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE="N days" cargo generate-lockfile`. Replace `N` with the whole days since release plus seven. This can bring back known faults and only approximates the original selection. Use the result for comparison only.

Read the built program’s `--version` JSON on standard error. Check the release state, tag, repository, version, commit and executable digest. Immediately before installation, check again that the tag names the built commit. Install the executable the gate built. Use the same bytes for `superloop-lint` and `superloop-lint-vX.Y.Z` and check both digests. Leave the installed version in place if any check fails. (`[TOOLS-spec:output:linter-build-identity]`) (`[TOOLS-rule:buildcontracts:installation]`)

Keep the 14-key build record with the tagged copy. Set `repository` to `superloop-lint`. Keep `Cargo.lock`, the advisory database revision, source and shared commits, compiler and tool versions, target, flags, test results, digest, execution environment and destination with that build’s record. For each installation, put its saved `Cargo.lock` in a separate checkout of the built commit. Check regularly for new advisories there with `cargo deny --locked --workspace check advisories`. (`[TOOLS-rule:buildcontracts:build-provenance]`)
