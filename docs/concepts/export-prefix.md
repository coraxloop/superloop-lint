# Export prefixes

## Readers and scope

An author partitions prose among short local owners such as CONCEPT, DESIGN and GUIDES. A consumer importing several repositories needs distinguishable citation names without forcing those long names into the producer's prose. The importer also needs authority to choose shorter names and repair collisions. A maintainer needs a refusal that identifies both declarations competing for a name.

Declare an optional repository export prefix in the owners declaration. Once adopted, every exported local owner, including the root, is named by joining that prefix and its local name with a hyphen. Local citations and partitions retain their names. Prefixes reduce accidental collisions; they are not globally registered identities and cannot guarantee uniqueness between repositories. Admission checks the resulting names in each importer.

This feature serves (`[rule:lintcontracts:ownership]`) and (`[rule:lintcontracts:references]`): ownership and reach remain declared, and encountering a label creates neither an owner nor a permission. These rules do not prescribe the proposed wire format. Snapshot validation and versioned declarations rest on (`[rule:lintcontracts:snapshot]`) and (`[rule:lintcontracts:declarations]`); deterministic export serves (`[rule:lintcontracts:projections]`). No new invariant is proposed.

## Publication and naming

One export carries all local owners in one version-two registry. Its source records the export prefix, commit and exported local owner names; each label row records its local owner beside the unchanged typed triple. One import row brings in the whole registry. This gives authors one publication and consumers one adoption declaration for a repository. Retain the single-owner export selector for existing scripts and producers publishing a deliberately narrower registry; import itself has no subset selector.

The import declaration can replace the prefix and can rename each exported local owner to a complete final name. An explicit rename wins over the prefix. A rename map is limited to the owners actually present in that file; unknown keys refuse rather than silently waiting for a future export. The consumer writes one direct permission for each imported owner it wants a local owner to cite.

Export no reach edges. The producer's permissions govern its own prose, not the consumer's authority. A registry supplies definitions, not an instruction to import everything their author could cite. Importing a registry containing DESIGN and CONCEPT registers both, but permission to cite DESIGN grants no permission to cite CONCEPT. Consumers declare the permissions they actually need.

## Adoption and limits

Existing unprefixed export and import operations retain version-one behavior. Repository-wide export requires a declared prefix. Existing single-owner export without a prefix remains version one; with a prefix it produces a one-owner version-two registry. An existing single owner SUPERLOOPLINT can stay unchanged indefinitely. Adopting prefix SL makes its published name SL-SUPERLOOPLINT; an importer can rename that owner back to SUPERLOOPLINT without changing its prose. There is no root exception or implicit shortening rule.

The orchestration-owned label calculus now admits segmented owner tokens (`[ORCHESTRATION-lang:labels:label-language]`) and defines the bracket boundary (`[ORCHESTRATION-gram:labels:well-formed]`). The linter accepts that grammar in both citation carriers. The owners declaration keeps its existing envelope with optional new fields; only the incompatible registry shape receives version two. Old binaries cannot consume the new declarations and registries; unchanged legacy inputs continue to work with the new implementation.
