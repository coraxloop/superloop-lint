## Integration test matrix · `tab:superlooppublicationprofile:integration-test-matrix`

**Table (Integration test matrix)**

|Test|Area|Claim|
|----|----|-----|
|(`test:integration:public-register-paths-are-explicit-and-safe`)||Public register destinations are optional, explicit, relative and distinct from required inputs.|
|(`test:integration:scoped-public-set-isolates-the-source-tree`)||Scoped selection includes the declared package and relocation while excluding its selected private input; the whole-tree decoder rejects scoped syntax.|
|(`test:integration:scoped-public-set-refuses-incomplete-or-ambiguous-selection`)||A scoped declaration reports missing inputs, missing package manifests, unclassified files and ambiguous classification.|
|(`test:integration:scoped-public-set-refuses-unsafe-paths-and-relocation-collisions`)||Scoped paths and relocations are literal, unique and cannot replace selected entries.|
|(`test:integration:scoped-public-set-refuses-invalid-scope-and-relocations`)||Scoped declaration errors identify the field that cannot enter a publication.|
|(`test:integration:scoped-public-set-refuses-reserved-and-public-paths`)||Reserved generated paths, public paths, and relocation uniqueness are checked at decode.|
|(`test:integration:scoped-public-set-refuses-redundant-rows-and-missing-member-manifests`)||Scoped rows cannot claim named inputs, omit member manifests, or classify outsiders.|
|(`test:integration:scoped-public-set-refuses-file-directory-collisions`)||A relocation cannot turn a file into a directory or a directory into a file.|
