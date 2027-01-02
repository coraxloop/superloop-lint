# Release checklist

## Before tagging

1. Set the workspace version in `Cargo.toml` and rename the changelog’s `Unreleased` heading to that version. In a fresh clone of `superloop-tools-shared`, choose the newest signed release and read what it changes. Replace `TAG` with its tag and run `git verify-tag TAG` and `git verify-commit 'TAG^{commit}'`. Check both signing fingerprints against the [publisher’s fingerprint](../../README.md#build-and-install-a-release). Put the full result of `git rev-parse 'TAG^{commit}'` in all six `rev` entries in `Cargo.toml` and write the release version beside them.
2. Compare the [copied writer](../../packages/pulldown-cmark-to-cmark/README.md) with the newest upstream release. In the local writer’s README, list the changes we kept or left out and explain why.
3. [Review the dependencies](#review-dependencies) before compiling. Git ignores `Cargo.lock`, so leave it in place while you commit.
4. Finish the text review and backlog edits under [For maintainers](../../CONTRIBUTING.md#for-maintainers) and sign the release commit.
5. Run `ci/gate.sh --locked` at that commit, then the [Windows check](../../README.md#build-and-install-a-release) in the same checkout. Stop on failure. Finish the behavior comparison and pack checks. If tracked files change, sign the corrected commit and repeat this step. Repeat the dependency review whenever `Cargo.lock` changes.
6. Sign the tag on that commit and publish both commit and tag.

## Review dependencies

If you trust a reviewer’s file and age record for this commit, put their `Cargo.lock` in the checkout root and go to step 6 below. Otherwise save the previous build’s file, if available, as `../OLD-Cargo.lock` outside the checkout to keep the build clean. If that file is still in the checkout root, run `mv -f Cargo.lock ../OLD-Cargo.lock`. From the checkout root:

1. Run `cargo generate-lockfile`. Save its output to record the seven-day minimum for registry packages.
2. Run `cargo deny --locked --workspace check advisories sources`. If a package fails, try `cargo update NAME` to update just that package where possible. For an advisory fix under seven days old, use `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE="N days" cargo update NAME` with an age that admits the fix and record the age and reason. Repeat this step after any update.
3. Run `cargo fetch --locked` to download sources without compiling.
4. Run `git diff --no-index ../OLD-Cargo.lock Cargo.lock` to see which packages arrived, left or changed. Exit 1 means differences. Without a previous file, read the whole selection.
5. Run `diff -ru ~/.cargo/registry/src/*/NAME-OLD ~/.cargo/registry/src/*/NAME-NEW` for each changed registry package. Replace `NAME`, `OLD` and `NEW` with the package name and versions. Use your Cargo home in place of `~/.cargo` if you set `CARGO_HOME`. If the old folder is missing, put the previous build’s lockfile in a separate checkout of the commit used for that build as `Cargo.lock` and run `cargo fetch --locked` there. Read new packages in full and compare Git revisions with `git diff OLD NEW` in their repositories.
6. Run `chmod a-w Cargo.lock`. Plain `ci/gate.sh` selects versions afresh. Write protection stops it from replacing your selection unless you run as root. To change the selection later, run `chmod u+w Cargo.lock`, then `cargo update NAME` for one package or `cargo update --workspace` if only workspace versions moved. Continue from step 2.

`--locked` fixes versions, registry checksums and Git commits. It skips the age check and relies on your Cargo settings and toolchain. The Windows check with `-Zbuild-std` also compiles the standard library and its dependencies outside this lockfile.

## For each build

Build separately for each destination with its own tools. Start with a clean checkout of the release. Verify the tag and commit as in the [build instructions](../../README.md#build-and-install-a-release). Check that the tag names `HEAD` and matches the workspace version. Keep the commit ID. (`[TOOLS-rule:deployment:host-builds-from-tags]`) (`[TOOLS-rule:deployment:tag-before-install]`) (`[TOOLS-verif:deployment:tag-provenance]`)

[Review the dependencies](#review-dependencies) or reuse the file you reviewed before tagging. Run `SUPERLOOP_LINT_RELEASE_TAG=vX.Y.Z ci/gate.sh --locked` with the verified tag. Stop on failure. Keep the first error and `Cargo.lock`. Through 0.48.1, the script ignores `--locked` and selects versions afresh.

Optional: to check a public commit at build time, set `SUPERLOOP_LINT_PUBLIC_COMMIT` to its full commit ID. The build checks that claim against the checkout. The installed program reads the identity compiled into it.

Releases before 0.43.0 include the exact `Cargo.lock` they used. From 0.43.0 onward, if you have the `Cargo.lock` from the original build, start with that. Otherwise use a separate clean checkout to diagnose a failure. Run `CARGO_REGISTRY_GLOBAL_MIN_PUBLISH_AGE="N days" cargo generate-lockfile`. Replace `N` with the whole days since release plus seven. This can bring back known faults and only approximates the original selection. Use the result for comparison only.

Read the built program’s `--version` JSON on standard error. Check the release state, tag, repository, version, commit and executable digest. Immediately before installation, check again that the tag names the built commit. Install the executable the gate built. Use the same bytes for `superloop-lint` and `superloop-lint-vX.Y.Z` and check both digests. Leave the installed version in place if any check fails. (`[TOOLS-spec:output:linter-build-identity]`) (`[TOOLS-rule:buildcontracts:installation]`)

Keep the 14-key build record with the tagged copy. Set `repository` to `superloop-lint`. Keep `Cargo.lock` and its digest from the gate’s output, the advisory database revision, source and shared commits, compiler and tool versions, target, flags, test results, digest, execution environment and destination with that build’s record. For each installation, put its saved `Cargo.lock` in a separate checkout of the built commit. Check regularly for new advisories there with `cargo deny --locked --workspace check advisories`. (`[TOOLS-rule:buildcontracts:build-provenance]`)
