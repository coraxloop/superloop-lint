# Changelog

## 0.24.1

- Markdown formatting preserves accepted inline spelling in list items beside an item that needs reflow, including bare tildes.

## 0.24.0

- Opt-in `labels.data-citations` checks declared TOML values and includes resolved sites in citation-sites export, public-cut input, and reverse lookup without minting graph edges.
- `report --cites` can now emit `from: null` for a TOML site; the public `CitationSite.from` type is `Option<Label>`. TOML locations add `key_path`, `entry`, `owner`, and `selecting_entries` fields to JSON output.

## 0.23.0

- First release from the `superloop-lint` repository. The program and its behaviour match the linter shipped in tools v0.22.0.
- Build identity names `superloop-lint` as the source repository.
- Dependencies use the published `superloop-tools-shared` v0.22.0 crates.
- The linter contracts and conformance documents live here under unchanged labels; the shared machine-output contract remains in the tools repository.
