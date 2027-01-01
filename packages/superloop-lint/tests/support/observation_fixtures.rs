// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Shared command observation fixtures.
#![allow(dead_code)]
use std::fs;
use std::path::Path;
use std::process::{Command, Stdio};

#[path = "git.rs"]
pub mod git_fixture;

/// Close the reader before spawn so the first write fails.
///
/// # Panics
/// Panics if the system cannot create a pipe.
pub fn failed_writer() -> Stdio {
    let (reader, writer) = std::io::pipe().expect("output pipe");
    drop(reader);
    writer.into()
}

pub fn write(root: &Path, relative: &str, text: &str) {
    let path = root.join(relative);
    fs::create_dir_all(path.parent().expect("parent")).expect("create");
    fs::write(path, text).expect("write");
}

/// The parts directory of the one adopted assembly, and the document it publishes.
pub const SPEC_PARTS: &str = "packages/project-b/docs/spec";

pub const SPEC_TARGET: &str = "packages/project-b/docs/spec.md";

/// The fictional kind registry shared by command-level corpus fixtures.
pub const FIXTURE_ENVIRONMENTS: &str = "reserved_kinds = [\"test\"]\n\
    reserved_extensions = [\"const\", \"legacy\", \"todo\"]\n\n\
    environments = [\n\
      { environment = \"Appendix\", kind = \"app\" },\n\
      { environment = \"Assertion\", kind = \"claim\" },\n\
      { environment = \"Convention\", kind = \"conv\" },\n\
      { environment = \"Document\", kind = \"doc\" },\n\
      { environment = \"Entry\", kind = \"entry\" },\n\
      { environment = \"Invariant\", kind = \"inv\" },\n\
      { environment = \"Meta-theorem\", kind = \"metathm\" },\n\
      { environment = \"Note\", kind = \"rem\" },\n\
      { environment = \"Part\", kind = \"part\" },\n\
      { environment = \"Section\", kind = \"sec\" },\n\
      { environment = \"Table\", kind = \"tab\" },\n\
      { environment = \"Theorem\", kind = \"thm\" },\n\
    ]\n\n\
    extensions = [\n\
      { environment = \"Constant\", kind = \"const\" },\n\
      { environment = \"To-do\", kind = \"todo\" },\n\
    ]\n";

/// One part of the fixture specification.
pub fn spec_part(name: &str, body: &str) -> String {
    format!(
        "## The {name} part · `sec:fixture:{name}`\n\n**Invariant ({name})** · `inv:fixture:{name}`\n\n{body}\n"
    )
}

/// The fixture manifest, given the rows it lists.
pub fn spec_manifest(rows: &str) -> String {
    format!(
        "# The specification manifest\n\n\
         **Convention (Assembly)** · `conv:fixture:assembly`\n\n\
         | Part |\n| --- |\n{rows}\n"
    )
}

/// Lay out a parts directory carrying two parts and listing both.
/// The owner file the assembly fixtures are partitioned by.
///
/// Wider than the starting owner file because these fixtures stand under the
/// package tree rather than under the record tree, and every tracked path must
/// be accounted for the partition to be total.
pub const SPEC_OWNERS: &str = "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\n\
    partitions = [{ name = \"package-trees\", owner = \"PROJECTA\", pattern = '%s\"packages\" [ \"/\" *VCHAR ]' }, \
    { name = \"declared-surface\", owner = \"PROJECTA\", pattern = '%s\".linter\" [ \"/\" *VCHAR ]' }]\n\
    may_cite = []\n";

/// Declare the publication the assembly fixtures assemble.
///
/// The parts and the target used to be compiled into the linter, so a fixture
/// carrying the tree was a fixture the tool already knew how to assemble. They
/// are the corpus's to state now, which is why an assembly fixture declares one:
/// a tree that has not said what it publishes has nothing to publish.
pub fn declare_spec_publication(root: &Path) {
    declare(
        root,
        SPEC_OWNERS,
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    write(
        root,
        ".linter/policy-assembly-publications.toml",
        &format!(
            "namespace = \"class.linter.policy.assembly-publications\"\nversion = [1, 0, 0]\n\n\
             [owners.PROJECTA]\nspec = {{ parts = \"{SPEC_PARTS}\", target = \"{SPEC_TARGET}\" }}\n"
        ),
    );
}

pub fn spec_fixture(root: &Path) {
    declare_spec_publication(root);

    write(
        root,
        &format!("{SPEC_PARTS}/assembly.md"),
        &spec_manifest("| ``alpha.md`` |\n| ``beta.md`` |"),
    );
    write(
        root,
        &format!("{SPEC_PARTS}/alpha.md"),
        &spec_part("alpha", "The first part."),
    );
    write(
        root,
        &format!("{SPEC_PARTS}/beta.md"),
        &spec_part("beta", "The second part."),
    );
}

/// Write the five declared files into a tree's declaration directory.
///
/// The four declarations are written under the envelope allocated for each
/// schema, because the loader requires one of every declared file before it
/// interprets a single declaration. What a caller passes is therefore the
/// declaration it is testing rather than the header every declared file repeats.
pub fn declare(root: &Path, owners: &str, environments: &str, policies: &str, lists: &str) {
    for (file, schema, text) in [
        ("owners", "owners", owners),
        ("environments", "environments", environments),
        ("policies", "policies", policies),
        ("lists", "lists", lists),
        (
            "shape",
            "shape",
            "universe = \"git-tracked\"\n\nignore = []\n",
        ),
    ] {
        write(
            root,
            &format!(".linter/{file}.toml"),
            &format!(
                "namespace = \"{}.{schema}\"\nversion = [1, 0, 0]\n\n{text}",
                if schema == "lists" || schema.starts_with("policy.") {
                    "class.linter"
                } else {
                    "org.example.linter"
                }
            ),
        );
    }
}

/// Make a fixture tree a repository whose tracked corpus is everything in it.
///
/// The partition's accounting universe is the tracked corpus rather than the
/// physical tree, so a fixture that means to be partitioned has to be a
/// repository. An untracked tree has an empty universe, against which every
/// inclusion row is vacuously total and no path can be unaccounted — the
/// opposite of what these fixtures exist to show.
///
/// The index is built directly so neither an external executable nor ambient
/// ignore configuration can decide what the fixture tracks.
pub fn track(root: &Path) {
    git_fixture::track_all(root);
}

/// The owner file a declared fixture starts from, accounting the whole tree.
pub const DECLARED_OWNERS: &str = "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\n\
    partitions = [{ name = \"decision-records\", owner = \"PROJECTA\", pattern = '%s\"adr\" [ \"/\" *VCHAR ]' }, \
    { name = \"declared-surface\", owner = \"PROJECTA\", pattern = '%s\".linter\" [ \"/\" *VCHAR ]' }]\n\
    may_cite = []\n";

/// The activation file a declared fixture starts from.
pub const DECLARED_POLICIES: &str = "policies = [{ owner = \"PROJECTA\", policy = \"labels.mints-well-formed\" }, { owner = \"PROJECTA\", policy = \"labels.mints-unique\" }]\nomitted_label_checks = [{ owners = [\"PROJECTA\"], policies = [\"labels.mints-kind-conform\", \"labels.citations-local-resolve\", \"labels.citations-import-form\", \"labels.citations-imported-resolve\", \"labels.citations-layer-conform\", \"labels.generated-regions-conform\"] }]\n";

/// The list file a declared fixture starts from.
pub const DECLARED_LISTS: &str = "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n[PROJECTA.\"labels.mints-unique\"]\nallowances = []\n";

pub fn build_mode_fixture(source: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary corpus");
    write(root.path(), "adr/001-one.md", source);
    declare(
        root.path(),
        DECLARED_OWNERS,
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    track(root.path());
    root
}

/// Run one command from inside its fixture so every reported root is `.`.
pub fn observable(root: &Path, arguments: &[&str]) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_superloop-lint"));
    command
        .env("RUST_LOG", "off")
        .current_dir(root)
        .args(arguments);
    if arguments.first() != Some(&"fmt") {
        command.args(["--root", "."]);
    }
    command.output().expect("run the characterized command")
}

/// Run one command with caller-supplied standard input from inside its fixture.
///
/// A child is entitled to exit without draining its stdin: only the controlled
/// maintenance modes read a request at all, and a rejected command line leaves the
/// binary before the read. A read end the child has closed therefore says nothing
/// about the characterization — the frozen bytes, the exit code, and the response
/// file are the verdict. Any other write failure is a fault of the harness itself
/// and must be seen.
pub fn observable_with_input(
    root: &Path,
    arguments: &[&str],
    input: &[u8],
) -> std::process::Output {
    use std::io::Write as _;

    let mut child = Command::new(env!("CARGO_BIN_EXE_superloop-lint"))
        .env("RUST_LOG", "off")
        .current_dir(root)
        .args(arguments)
        .args(["--root", "."])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the characterized command");

    let write = child
        .stdin
        .take()
        .expect("piped standard input")
        .write_all(input);
    if let Err(error) = write {
        assert_eq!(
            error.kind(),
            std::io::ErrorKind::BrokenPipe,
            "write the characterized request: {error}"
        );
    }

    child
        .wait_with_output()
        .expect("run the characterized command")
}

/// A projection fixture with one authored claim, one citing test, and an empty test folder.
pub fn characterization_projection_fixture() -> tempfile::TempDir {
    let acute = '\u{b4}';
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"packages/demo\"]\n",
    );
    write(
        root.path(),
        "packages/demo/Cargo.toml",
        "[package]\nname = \"example-demo\"\n",
    );
    write(
        root.path(),
        "packages/demo/src/tests/resonance.rs",
        &format!(
            "/// The widths are identical across the sweep.\n///\n\
             /// {acute}claim:resonance:crossover-widths{acute}\n\
             /// {acute}test:crate:widths-are-identical{acute}\n\
             #[test]\nfn widths_are_identical() {{}}\n\n\
             /// ({acute}claim:resonance:crossover-widths{acute})\n\
             /// {acute}test:crate:widths-survive-the-surface{acute}\n\
             #[test]\nfn widths_survive_the_surface() {{}}\n"
        ),
    );
    write(
        root.path(),
        "packages/demo/src/maths/norms.rs",
        "pub fn norm() {}\n",
    );
    declare(
        root.path(),
        "root_owner = \"DEMO\"\nowners = [\"DEMO\"]\n\
         partitions = [{ name = \"fixture\", owner = \"DEMO\", pattern = '*VCHAR' }]\n\
         may_cite = []\n",
        "environments = []\n",
        "policies = [\n\
         { owner = \"DEMO\", policy = \"labels.mints-well-formed\" },\n\
         { owner = \"DEMO\", policy = \"profile.tests-conform\" },\n\
         { owner = \"DEMO\", policy = \"profile.constants-conform\" },\n\
         { owner = \"DEMO\", policy = \"projection.test-indexes-current\" },\n\
         { owner = \"DEMO\", policy = \"projection.test-matrices-current\" },\n\
         { owner = \"DEMO\", policy = \"projection.constant-pins-current\" },\n\
         ]\n",
        "[DEMO.\"labels.mints-well-formed\"]\nallowances = []\n\n\
         [DEMO.\"profile.tests-conform\"]\nallowances = []\n\n\
         [DEMO.\"profile.constants-conform\"]\nallowances = []\n\n\
         [DEMO.\"projection.test-indexes-current\"]\nallowances = []\n\n\
         [DEMO.\"projection.test-matrices-current\"]\nallowances = []\n\n\
         [DEMO.\"projection.constant-pins-current\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/policy-owner-names.toml",
        "namespace = \"class.linter.policy.owner.names\"\n\
         version = [1, 0, 0]\n\n\
         [set.name-prefix-ignore]\n\
         example = \"example-\"\n",
    );
    track(root.path());
    root
}
