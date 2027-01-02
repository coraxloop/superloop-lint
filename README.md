# superloop-lint

[`superloop-lint`](https://github.com/coraxloop/superloop-lint) checks labels and references in a project and formats Markdown.

Did a check surprise you? Have an idea or a fix? [See what to include](CONTRIBUTING.md) or [open an issue](https://github.com/coraxloop/superloop-lint/issues).

Found a security fault? [Read this first](SECURITY.md).

The [packages](packages/) include the linter, its `superloop-publication-profile` library and the adopted `pulldown-cmark-to-cmark` writer.

Follow the [backlog](docs/backlog.md) for planned releases and decisions on requests.

## Build and install a release

Choose a [release](CHANGELOG.md) from 0.43.0 onward and replace `vX.Y.Z` with its tag. For older releases, use the README in that release.

You'll need Git, Rust with Cargo 1.100 or later and internet access. Use Bash, or Git Bash on Windows.

```sh
git clone --branch vX.Y.Z https://github.com/coraxloop/superloop-lint.git
cd superloop-lint
```

Git may say the tag “is not a commit” and that you are in “detached HEAD” state. Both messages are normal here.

With rustup, this checkout selects nightly Rust. To use stable Rust, use `cargo +stable` in place of `cargo` below.

The build downloads and runs code from about 120 packages. From this folder, Cargo selects the newest registry versions that meet the dependency constraints and are at least seven days old. Cargo may select a dependency that needs a newer Rust than 1.100. If the build says so, update Rust and try again. We haven’t tested the selection Cargo makes for you. We recommend two checks before you build.

1. Install GnuPG if `gpg` is missing. Save the [public key](https://github.com/coraxloop.gpg) outside this folder and run `gpg --import` followed by its path. Run `git verify-tag vX.Y.Z` and `git verify-commit HEAD`. Both must say “Good signature” and name the signing key `53DDCF52941F2C6C63257E72E26F67AAF838ACCD`. A warning that the key is uncertified is normal if you haven’t marked it as trusted. The primary fingerprint differs because we sign with a subkey.
2. Get `cargo-deny` from your distribution or run `cargo install --locked cargo-deny`. Run `cargo generate-lockfile` and then `cargo deny --locked --workspace check advisories sources`. Stop if either check fails.

```sh
SUPERLOOP_LINT_RELEASE_TAG=vX.Y.Z cargo build --release -p superloop-lint
```

Run `target/release/superloop-lint --version` and check the tag and commit printed on standard error. Copy the program to a folder on your `PATH`. On Windows its name ends in `.exe`.

Keep `Cargo.lock` from this folder with your build. For a fresh selection, repeat the second check. If Cargo refused to build, delete `Cargo.lock` before trying again. Avoid `cargo install --git` because it skips this checkout’s settings.

If an old release stops building, try the newest release. [Report the failure](CONTRIBUTING.md) with the command, its output and the `Cargo.lock` it wrote. For releases and installations for others, follow the [release checklist](docs/concepts/install-form.md).

You need Python 3 to check this checkout. Try [First check](packages/superloop-lint/README.md#first-check--secindexlinterfirst-check) to catch a broken reference and fix it.

See [For maintainers](CONTRIBUTING.md#for-maintainers) for the checks required for changes and releases.

Before each release and after changes to dependencies, platform code or file access, check that the linter library and binaries compile for Windows. Run this check after `ci/gate.sh` in the same checkout. With the target installed, run `cargo check --locked --target x86_64-pc-windows-msvc -p superloop-lint --lib --bins`. On Linux with nightly Rust and its matching `rust-src` component, you can instead run `cargo check --locked -Zbuild-std=std,panic_abort --target x86_64-pc-windows-msvc -p superloop-lint --lib --bins`. Record compilation separately from running the program on Windows.

See `EXTRACTION.md` for source provenance and transformations.

The linter's contracts and conformance documents are in `docs/spec/` under their original labels. The shared machine-output contract remains in [superloop-tools](https://github.com/coraxloop/superloop-tools/blob/main/docs/spec/output.md).
