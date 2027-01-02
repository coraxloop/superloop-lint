## Integration test matrix · `tab:superlooplint:integration-test-matrix`

**Table (Integration test matrix)**

|Test|Area|Claim|
|----|----|-----|
|(`test:integration:runtime-fixture-executes-after-publication`)|identity|A published reader fixture executes through the production command.|
|(`test:integration:plain-burn-report-does-not-require-python`)||A plain burn report works without a capable Python reader because it never reads Python.|
|(`test:integration:export-refuses-a-one-time-census-reader-failure`)||An export refuses a failed census read even when the later citation read succeeds.|
|(`test:integration:failed-python-citation-read-refuses-publication`)||A Python citation read that fails after the readiness probe prevents a success stamp.|
|(`test:integration:non-utf8-python-file-has-a-finding`)||A non-UTF-8 Python file yields its ordinary file finding and exit 3.|
|(`test:integration:burn-keeps-allowances-after-python-reader-failure`)||Burn keeps an affected allowance list when the reader fails after its probe.|
|(`test:integration:failed-prose-read-preserves-the-list`)||Invalid prose cannot remove the accepted count or the reason beside it.|
|(`test:integration:a-read-error-cannot-inherit-a-citation-allowance`)||The same citation keeps its allowance beside a failed path read.|
|(`test:integration:a-path-reader-failure-is-local-to-the-partition`)||A partition compares its own files when another partition loses a source.|
|(`test:integration:a-missing-reference-source-skips-comparison`)||A carrier lost after selection skips the pair and names the cause once.|
|(`test:integration:foreign-definition-failure-blocks-append`)||A malformed dependency cannot create an allowance in the citing partition.|
|(`test:integration:selected-census-failure-preserves-inventory`)||A transient selected census failure cannot erase a recorded inventory discrepancy.|
|(`test:integration:python-runtime-is-evidence-beside-stable-build-identity`)|identity|Build reports retain the reader process's runtime and change only that member when the same reader protocol reports another implementation version.|
|(`test:integration:mixed-python-readers-refuse-before-publication`)|identity|An invocation observing different Python readers refuses rather than publishing a verdict that attributes both readings to one interpreter.|
|(`test:integration:unusable-python-readers-refuse-before-publication`)|identity|A reader missing a required capability or answering outside the protocol refuses before either build artifact is published.|
|(`test:integration:repository-programme-policy-is-deferred`)|cli|Explicit local ownership defers opaque rows and keeps their checker visible.|
|(`test:integration:unknown-policy-without-programme-still-refuses`)|cli|A bare unknown activation keeps the existing loader refusal.|
|(`test:integration:catalogued-policy-cannot-claim-programme`)|cli|A published policy cannot be claimed by a local checker.|
|(`test:integration:programme-package-must-be-tracked-directory`)|cli|A programme package must be a tracked repository directory.|
|(`test:integration:programme-binary-must-be-nonempty`)|cli|An empty or whitespace-only binary does not identify a checker.|
|(`test:integration:malformed-programme-refuses`)|cli|A programme is exactly a package and binary string table.|
|(`test:integration:deferred-list-requires-supported-shape`)|cli|Deferral admits opaque row tables but still checks their container shape.|
|(`test:integration:deferred-policy-does-not-hide-catalogued-failure`)|cli|A deferred policy does not clear failures found by a catalogued policy.|
|(`test:integration:inactive-prose-fails-the-check-command`)|cli|An inactive root's Markdown fails the command until prose activation is declared.|
|(`test:integration:macro-doc-attributes-share-the-test-standard-place`)|carrier|A property-test macro's source-written documentation mints the same claim through line comments, separate doc attributes and one multiline attribute. Each form resolves from Markdown through the production entry.|
|(`test:integration:invalid-macro-carriers-refuse-by-name`)|carrier|A marked macro body that cannot be read refuses by name, and a misplaced claim remains a placement failure instead of being rescued by its spelling.|
|(`test:integration:python-docstrings-participate-in-production-resolution`)|carrier|An owned Python unittest method mints a claim that a Markdown record can cite, and the active profiles count its docstring as a labelled test site.|
|(`test:integration:duplicate-python-claims-are-named`)|carrier|A second Python test minting the same claim is refused with the claim's name and both sites instead of disappearing from the label census.|
|(`test:integration:python-source-boundaries-are-explicit`)|carrier|Python syntax errors refuse by name, while ordinary strings and files outside the owned test-path convention never mint a claim.|
|(`test:integration:python-fix-repairs-only-safe-docstring-shapes`)|fix|A Python sweep writes only shapes with a reliable source map and preserves a correct docstring even when its spelling is outside the writer's subset.|
|(`test:integration:python-repair-table-respects-place-endings-and-owner-scope`)|fix|A repair sweep keeps mixed endings and refuses misplaced labels and same-owner collisions while it can repair the same name in separate owners.|
|(`test:integration:python-candidate-rejection-preserves-site-outcomes-and-continues`)|fix|Candidate rejection rolls back only the tentative site and leaves another file repairable in both preview and write mode.|
|(`test:integration:new-form-import-guards-refuse-conflicting-rows`)||New-form imports refuse the listed owner-role, partition, package, root, activation, and nested conflicts before planning.|
|(`test:integration:unknown-rename-key-with-nested-owner-has-one-diagnostic`)||An unknown rename key already refuses, so the nested row adds no containment error.|
|(`test:integration:retired-import-with-nested-owner-has-one-diagnostic`)||A retired import with a nested row reports only its spelling refusal.|
|(`test:integration:retired-import-row-refuses-and-converted-tree-checks`)||A retired import row names the checked repair fragments, and the converted tree passes the check.|
|(`test:integration:retired-fingerprint-row-refuses-check-and-maintenance`)||A fingerprint row refuses check and the audit, append, and write maintenance modes that read the list.|
|(`test:integration:replacing-a-register-keeps-its-permission-bits`)||Replacing a register keeps its permission bits.|
|(`test:integration:a-file-size-limit-keeps-the-original-bytes`)||A file size limit leaves the register intact and lets the formatter put back the original.|
|(`test:integration:an-export-round-trips-through-the-import-loader`)|cli|Export writes every fixture mint with its kind and head, and the import loader reads it back with the same relation.|
|(`test:integration:prefixed-export-publishes-all-and-selected-local-owners`)|cli|Bare prefixed export publishes the complete local roster, including owners with no labels, and selection writes a singleton version-two registry. A producer exports both local owners in one registry; selection retains a singleton.|
|(`test:integration:prefixed-registry-import-resolves-renamed-and-overridden-citations`)|cli|A consumer imports one registry with a prefix override and rename and resolves segmented bracketed and data citations with reach per effective owner. A consumer resolves both aliases from one registry with direct reach per alias.|
|(`test:integration:export-selection-and-import-alias-refusals-leave-no-partial-result`)|cli|Bare unprefixed export, imported or unknown selections, and an invalid rename refuse without an output or partial plan.|
|(`test:integration:an-exported-code-font-title-round-trips`)|cli|A code-formatted title exports its words and the published row is accepted by the same registry reader used by an importing corpus.|
|(`test:integration:export-refuses-a-head-with-no-words`)|cli|Export refuses a mint whose heading has no words and leaves its requested output absent, naming the label, file, and invalid field.|
|(`test:integration:two-exports-over-one-tree-are-byte-identical`)|cli|Two exports of one immutable tree have identical bytes, including the source header.|
|(`test:integration:an-export-refuses-an-unknown-owner`)|cli|An export whose owner is absent refuses as a command failure and writes no document.|
|(`test:integration:export-refuses-bad-configuration-and-output-path`)|cli|Export refuses a bad configuration before writing and reports an output failure by its path.|
|(`test:integration:export-build-mode-publishes-report-and-stamp`)|cli|Export build mode publishes its JSON report and touches its stamp after writing the registry.|
|(`test:integration:an-imported-citation-resolves-through-a-registry`)|check|A package's bracketed citation reaches a mint published by another repository when its may-cite row declares the edge.|
|(`test:integration:a-retired-imported-label-is-unresolved`)|check|Removing an imported label leaves its citation as the ordinary unresolved citation failure.|
|(`test:integration:an-import-with-different-kinds-is-refused`)|snapshot|A used kind with disjoint environment names refuses an imported registry.|
|(`test:integration:an-import-reports-all-disjoint-used-kinds`)||Each disjoint used kind has its own refusal so its importer can repair it.|
|(`test:integration:an-import-with-an-unrelated-reservation-resolves`)||An unrelated reservation difference leaves a valid imported citation available.|
|(`test:integration:one-sided-imported-kind-still-resolves`)||A kind declared on only one side does not prevent an otherwise valid imported citation.|
|(`test:integration:disjoint-extension-only-imported-kind-refuses`)||Extension-only names for a used kind still refuse when they share no local environment.|
|(`test:integration:imported-alias-cannot-hide-a-local-package-without-naming`)||An imported alias cannot claim a local package name with absent or empty-prefix naming.|
|(`test:integration:format-namespaces-refuse-foreign-identities-before-checking`)|snapshot|Format namespaces admit corpus-owned core envelopes, preserve the declared burn surface, and refuse foreign lists, policy instances and registries with both the offending namespace and the expected identity before checking.|
|(`test:integration:unknown-registry-namespace-and-major-are-refused`)|snapshot|The import loader names an unknown namespace and its expected identity, and distinguishes an unknown major version from a namespace refusal.|
|(`test:integration:a-malformed-imported-registry-is-refused`)|snapshot|A malformed published document refuses the importing snapshot by the registry's path.|
|(`test:integration:an-imported-owner-with-a-partition-is-refused`)|snapshot|An imported owner cannot also claim any partition of the importing tree.|
|(`test:integration:every-covered-asset-of-a-fixture-seeds-one-derived-mint`)|check|Every covered asset seeds exactly one derived mint, so the count of derived mints is the count of covered assets and neither an asset nor a mint is lost between the census and the analysis. The relation is one-to-one rather than merely bounded, so a collision that folded two assets into one label would show as a shortfall here.|
|(`test:integration:a-document-citing-a-live-test-resolves-and-a-dead-one-does-not`)|check|Against a census taken from an invented workspace, all four ways of naming a test behave as the calculus says: a citation of a live test resolves, a citation of a name nobody wrote fails, a document of another owner reaches it by importing with the owner's prefix, and writing the label bare mints nothing.|
|(`test:integration:a-cross-owner-citation-without-brackets-fails`)|check|A citation crossing an ownership boundary must say so: written bare it fails, and the failure names the owner that minted the label and spells out the imported form to write instead — delimiters included, since a rendering without them is the one form the grammar reads as nothing. Written that way it resolves. The reader is handed the repair rather than the rule.|
|(`test:integration:a-head-the-registry-denies-fails-the-check`)|head|cites (`claim:head:a-head-whose-kind-contradicts-its-name-is-a-failure`)|
|(`test:integration:head-checks-follow-owner-activation`)|head|Head validation follows each declared owner's activation independently.|
|(`test:integration:manifest-coverage-follows-local-rows`)|check|Coverage starts with a local row and skips parts without labelled heads.|
|(`test:integration:outline-allowances-select-their-own-subjects`)|check|The manifest owner accepts one missing path and one stale label independently.|
|(`test:integration:an-outline-and-its-document-track-both-ways`)|check|With outline checks on, a missing heading points to the row that claims it. A missing row points to the table and names the heading. With the policy off, the missing row passes.|
|(`test:integration:the-report-command-describes-the-graph-without-judging-it`)|cli|The report describes and never judges: an uncited mint and a dangling citation are both listed and the command still exits zero, while the check over the same tree fails that citation. A reverse lookup answers when asked, and a malformed question is a usage failure that prints nothing.|
|(`test:integration:a-small-declared-graph-reports-totals-orphans-dangles-and-hubs`)|graph|The report over a small declared graph is internally consistent: the totals are the mints and citations the sources carry, a citation of a name nobody minted is listed as dangling, the mints nobody cites are the orphans and not every mint is one, the hubs come back ranked by how often they are cited, and within every owner the mints cited and the mints uncited add up to the mints there are.|
|(`test:integration:an-assembled-publication-stales-when-a-part-changes`)|assembly|The assemble and check commands agree through the whole cycle: unpublished parts are stale and the check mode writes nothing, writing settles them in the manifest's order, editing a part stales the publication again, reassembly repairs it, and a further write finds nothing to do.|
|(`test:integration:the-assemble-command-reports-elapsed-micros`)|cli|The assemble command reports its wall time in the result object, matching the judging commands that decide a corpus verdict.|
|(`test:integration:an-unlisted-part-is-reported-rather-than-dropped`)|assembly|cites (`claim:assembly:a-part-no-row-names-is-reported-and-the-rest-still-assemble`)|
|(`test:integration:a-draft-assembly-forms-no-freshness-verdict-and-refuses-write`)|assembly|A draft assembly is checked for membership but not for freshness, and writing one is refused outright so a partial assembly cannot overwrite the standing publication. An unlisted part still fires while the manifest is a draft, and removing the marker restores the freshness verdict over the very same tree.|
|(`test:integration:the-shape-command-measures-without-judging`)|cli|The shape report measures and never judges: it counts environments, marks which are divisions, distributes the two kinds apart, and exits zero regardless. It compares the corpus with nothing, so an invented tree is reported exactly as the repository is.|
|(`test:integration:a-fixture-census-covers-and-derives-every-test-function`)|census|The census over an invented workspace classifies and derives a label for every test function it holds, with none left underivable, and the invented manifests populate every area the profile supports. What is asserted is completeness rather than magnitude: the classification reaches the whole census, and no area goes unexercised because the fixture forgot to write one.|
|(`test:integration:every-edge-of-a-fixture-reference-graph-lands-on-a-mint`)|graph|Every edge of a reference graph lands on a mint at both ends, and there are several edges to check rather than one: the analysis carries no edge whose endpoint is not a node of the graph it belongs to.|
|(`test:integration:a-fixture-corpus-resolves-across-files`)|check|cites (`claim:check:the-traversal-order-decides-nothing`)|
|(`test:integration:a-fixture-corpus-reports-every-rule-it-breaks`)|check|A corpus breaking every rule at once is told about every one of them, not merely the first: each defect is reported with its own code, and the findings arrive ordered by source and then by position, which is the order a reader would walk the tree in.|
|(`test:integration:displayed-material-never-participates`)|prose|cites (`claim:prose:a-non-participating-region-yields-neither-occurrence-nor-finding`)|
|(`test:integration:the-check-command-emits-json-and-exits-clean`)|cli|The check command emits exactly one JSON object on standard output, carrying the run's counts and stating no version of itself, and exits zero over a clean tree. A caller can parse the result without reading prose.|
|(`test:integration:the-check-command-reports-elapsed-micros`)|cli|The check command reports its wall time in the result object, matching the other judging commands that decide a corpus verdict.|
|(`test:integration:the-check-command-exits-nonzero-on-findings`)|cli|A tree with findings exits with the documented failure code and still emits its report, so a caller learns both that the run failed and precisely what failed from the same invocation.|
|(`test:integration:a-fixture-package-tree-checks-and-then-fixes-clean`)|cli|Check, sweep, and check again leaves a tree clean and settled: the first check counts what is missing, wrong and already right; the sweep inserts, repairs and leaves alone exactly those; the second check passes; the author's own line survives with the label indented to match; and a further sweep changes nothing.|
|(`test:integration:generated-allowance-cli-converges-after-repair`)|cli|Append admits current typed findings; repair exposes unused capacity; write removes it and a repeated write preserves bytes. A generated allowance covers current debt and lowers after its repair.|
|(`test:integration:burn-selector-refusals-exit-usage`)|cli|Selectors without a maintenance mode and unknown selected owners exit with usage status. Maintenance selectors require a mode and name an admitted pair.|
|(`test:integration:append-admits-spdx-path-without-remaining-failure`)|cli|An unrestricted append admits a newly found SPDX path and exits without a remaining failure.|
|(`test:integration:the-fix-command-writes-nothing-on-a-dry-run`)|fix|cites (`claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing`)|
|(`test:integration:the-fix-command-refuses-a-dirty-tree`)|cli|The sweep refuses to run over a tree carrying uncommitted changes and writes nothing, so its edits always arrive as a diff a reviewer can read against a clean baseline.|
|(`test:integration:a-fixture-notice-tree-checks-and-then-fixes-clean`)|cli|cites (`claim:cli:check-then-sweep-then-check-leaves-a-tree-clean-and-settled`)|
|(`test:integration:todo-ownership-survives-check-and-fix`)|todo|A notice's ownership citation remains resolvable through check and fix while neither its target nor its owner becomes part of the derived notice name.|
|(`test:integration:the-todo-sweep-writes-nothing-on-a-dry-run`)|fix|cites (`claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing`)|
|(`test:integration:a-burn-list-fails-on-growth-and-on-a-stale-row`)|burn|The ratchet binds in both directions: the census as found passes, one more reference fails as growth with the new occurrence named, and one fewer fails as a stale row until the list falls with it. A file losing its last reference leaves the list rather than standing at zero.|
|(`test:integration:structural-root-rows-are-refused`)|layers|Root rows are refused only when workspace ownership supplies structural reach, including a root-owned member under a virtual manifest.|
|(`test:integration:catalogued-burns-subtract-declared-patterns`)|burn|Catalogued burns subtract exact policy-local patterns from prose and code, including root censuses.|
|(`test:integration:the-burn-command-emits-json-and-writes-nothing-by-default`)|cli|The burn command reports and writes nothing unless asked: every adopted family is registered at its census, none is rewritten, and the trees excluded from each census are named in the report rather than left to be remembered.|
|(`test:integration:kept-and-owed-counts-sum-across-families`)|cli|A family with kept and unkept rows retains their full registered count while reporting the two parts, and the check report sums each part across two families.|
|(`test:integration:the-burn-write-lowers-nothing-from-an-empty-declaration-and-keeps-growth`)|cli|A lowering write over empty declared lists has no ceiling to lower: growth in two files remains a finding for each file, and only append may record it. The declaration and the rest of the tree retain their bytes.|
|(`test:integration:the-burn-command-reports-elapsed-micros`)|cli|The burn command reports its wall time in the result object, matching the judging commands that decide a corpus verdict.|
|(`test:integration:the-external-document-in-public-pack-mode-is-honored-and-its-path-reported`)|burn|Public-pack mode reads the outside-tree document when the declared local document is absent, reports the supplied path and external source kind, and uses its modes to find public occurrences with their file and line while preserving the policy-local exclusion.|
|(`test:integration:two-runs-over-the-same-tree-produce-payload-identical-reports`)|report|Two superloop-pack checks over the same immutable tree and verifier input emit identical JSON payloads after eliding the wall-time field, so neither filesystem order nor value matching introduces report drift.|
|(`test:integration:check-observation-covers-admission-and-publication`)|observation|A completed direct check records entry, work and publication.|
|(`test:integration:check-observation-survives-filters-and-configuration-refusal`)|observation|Tracing filters cannot hide the final observation on configuration refusal.|
|(`test:integration:a-clean-build-check-publishes-stable-report-bytes`)|cli|A clean build check publishes stable report bytes and an empty, refreshed stamp.|
|(`test:integration:a-failing-build-check-never-stamps-success`)|cli|A completed check with findings writes a report but never a success stamp.|
|(`test:integration:a-nonempty-build-stamp-is-preserved-and-refused`)|cli|A stamp carrying foreign bytes is preserved and refused.|
|(`test:integration:incomplete-and-writing-output-pairs-are-usage-errors`)|cli|An incomplete pair and a write paired with check outputs are usage errors.|
|(`test:integration:an-absent-declaration-refuses-without-running-the-command`)|cli|A tree with no declaration directory refuses before command dispatch with one addressed setup diagnostic and empty stdout.|
|(`test:integration:a-refused-snapshot-exits-one-with-an-empty-stdout`)|cli|A declaration that is not a snapshot refuses the command entire: the exit is the shared failure class rather than the findings class, and stdout is empty. A command that cannot read its own configuration has no standing to say anything about the corpus, so it says nothing rather than reporting a verdict it could not have formed.|
|(`test:integration:a-dependent-policy-without-label-prerequisites-refuses-loudly`)|cli|A profile activated without the label calculus it reads refuses every command before dispatch. The shared configuration-failure surface keeps stdout empty and names the missing same-owner label prerequisite on stderr, so an incomplete declaration cannot silently run a partial policy.|
|(`test:integration:a-parsed-snapshot-that-disagrees-is-judged-rather-than-refused`)|cli|A snapshot whose declaration is complete but whose partition disagrees with the tree is judged rather than refused: the run happens, the object is complete, and the exit is the findings class with the unaccounted path named in the report.|
|(`test:integration:a-writing-mode-refuses-a-declaration-that-disagrees-with-the-tree`)|cli|Every writing mode refuses to mutate under a declaration that disagrees with the tree. That is stricter than the exit codes alone require and deliberately so: a writer that proceeded would record a conclusion drawn from a question the corpus had not answered, so it exits the failure class with an empty stdout instead.|
|(`test:integration:a-title-minting-the-departed-document-kind-fails-at-the-catalogue`)|head|cites (`claim:head:a-title-validates-on-every-kind-the-relation-rows-its-environment`)|
|(`test:integration:frozen-oracles-exclude-runtime-evidence`)|identity|Frozen semantic bytes exclude runtime evidence as well as build identity.|
|(`test:integration:characterizes-no-surface-bytes`)|harness|Every command class refuses with the same empty data streams when the required shape document is absent from an invented root.|
|(`test:integration:characterizes-check-bytes`)|harness|A check over this deliberately undeclared fixture refuses before findings can be ordered.|
|(`test:integration:the-check-reports-a-corpus-finding-once`)|cli|A corpus finding is reported once because reporting it twice doubles a failure count a reader acts on and names the same repair twice.|
|(`test:integration:the-check-reports-a-missing-tracked-path-once`)|cli|A missing tracked Markdown path draws one corpus finding and no reader failure, so one absent file names one repair; restoring its bytes clears it.|
|(`test:integration:exclusive-checkout-ignores-pipes-but-reports-replaced-files`)||A pipe in an exclusive checkout is ignored, while a pipe replacing a tracked file is reported missing.|
|(`test:integration:the-activation-reach-counts-a-missing-tracked-path`)|cli|A declared census surface counts both tracked paths before and after one leaves the checkout, while check reports the absent file once without calling the surface vacuous.|
|(`test:integration:characterizes-informational-bytes`)|harness|Each informational command refuses before dispatch over this deliberately undeclared fixture.|
|(`test:integration:characterizes-burn-bytes`)|harness|The burn report fixes its census rows and every surrounding report byte.|
|(`test:integration:characterizes-control-bytes`)|harness|The control response file and stdout are one frozen byte sequence.|
|(`test:integration:an-unreadable-readme-preserves-authored-bytes`)||A malformed byte outside a matrix leaves both prose and generated rows intact.|
|(`test:integration:a-dangling-readme-cannot-bootstrap`)||A dangling folder link cannot authorize the creation of a different file.|
|(`test:integration:python-repairs-need-a-complete-owner-census`)||A failed owner census cannot certify a unique Python name.|
|(`test:integration:a-matrix-needs-each-source-in-its-folder`)||A failed source census cannot turn a populated matrix into an empty one.|
|(`test:integration:a-complete-file-keeps-its-growth-verdict`)||Growth remains visible when another selected source fails.|
|(`test:integration:a-stale-allowance-is-independent-of-a-path-read`)||A stale allowance remains comparable after a separate carrier read fails.|
|(`test:integration:a-carrier-kind-precedes-a-file-read`)||A binary carrier stays opaque and a missing text file holds its pair.|
|(`test:integration:a-policy-read-does-not-guard-a-projection`)||A path reader cannot refuse an independent matrix.|
|(`test:integration:a-workspace-error-holds-python-edits`)||A missing member cannot certify a unique Python name.|
|(`test:integration:a-dangling-parts-directory-is-active`)||A declared directory with a broken link cannot go dormant.|
|(`test:integration:a-malformed-row-blocks-publication`)||A malformed manifest row cannot shorten the publication.|
|(`test:integration:pins-wait-for-the-package-implementations`)||A broken implementation file cannot erase the trait pins.|
|(`test:integration:two-sparse-sources-keep-their-matrix`)||Two sparse sources keep their matrix and get one finding each.|
|(`test:integration:a-skipped-matrix-has-no-stale-verdict`)||A partial census permits no stale matrix verdict.|
|(`test:integration:a-failed-python-census-keeps-the-folder-rows`)||An unreadable Python sibling leaves the mixed matrix intact.|
|(`test:integration:an-unreadable-publication-is-not-absent`)||A failed publication comparison preserves the existing publication.|
|(`test:integration:assembly-requires-a-readable-directory-inventory`)||Dangling Markdown links leave both the part inventory and the target unresolved.|
|(`test:integration:characterizes-projection-bytes`)|harness|Projection fixes the report and every file the writer owns.|
|(`test:integration:the-project-command-reports-elapsed-micros`)|cli|The project command reports its wall time in the result object, matching the judging commands that decide a corpus verdict.|
|(`test:integration:characterizes-assembly-bytes`)|harness|Assembly fixes both its report and the generated publication.|
|(`test:integration:characterizes-fix-bytes`)|harness|Both fix profiles refuse before writing over deliberately undeclared fixtures, freezing the refusal and the untouched sources.|
|(`test:integration:citation-sites-preserve-resolved-addresses`)|cli|The executable protocol preserves citations before the first mint and exposes no document text.|
|(`test:integration:non-participating-owner-keeps-upstream-bytes`)|cli|An explicit upstream owner preserves malformed upstream prose and census coverage through the CLI.|
|(`test:integration:nested-root-containment-uses-tracked-paths`)|cli|Nested roots require tracked ownership metadata and refuse foreign ownership or failed enumeration.|
|(`test:integration:nested-retired-import-refuses-parent`)||A parent refuses a retired child import with its nested path.|
|(`test:integration:two-level-nested-import-rewrite-keeps-registry-path`)||Two nested roots preserve their outside-in declaration path and the authored registry value.|
|(`test:integration:two-broken-list-families-have-two-records`)||Two malformed families produce two addressed command records.|
|(`test:integration:two-broken-deferred-lists-have-two-records`)||Two deferred policy tables with bad shapes are reported independently.|
|(`test:integration:deferred-list-rewrite-preserves-bytes-and-order`)|cli|Rewriting lists removes deactivated tables and preserves deferred content and position.|
|(`test:integration:deferred-family-replacements-are-disjoint`)|control|Active family containers survive beside deferred bytes, while stale siblings leave without overlapping the active family's replacement.|
|(`test:integration:invalid-rendered-lists-are-refused-unchanged`)|control|An active dotted singleton beside a deferred table is refused before the writer can replace the source with duplicate TOML tables.|
|(`test:integration:nondeferred-inline-owner-rewrite-is-valid`)|control|The shared envelope boundary rewrites inline owners without duplicating keys even without deferred policies, and malformed source is refused unchanged.|
|(`test:integration:programme-outside-checkout-names-tracked-directory-requirement`)|cli|A programme outside Git names its row and its tracked-directory requirement.|
|(`test:integration:comments-reach-builds-examples-and-unlisted-packages`)||A clean check outside a source tree would hide five independent defects.|
|(`test:integration:a-declared-test-needs-no-rust-suffix`)||A target path can omit the suffix. Losing the probe would silently certify both its tests and their claims.|
|(`test:integration:excluded-definitions-keep-their-labels`)||A valid definition in an excluded package needs a membership repair. Advice to erase it would break the package's own check.|
|(`test:integration:citation-sites-and-formatter-repairs-reach-the-terminal`)|checkeroutput|Citation sites and formatter edits reach a terminal as JSON followed by the outcome. A control byte in a name stays escaped.|
|(`test:integration:export-reports-success-at-the-terminal`)|checkeroutput|Export publishes the register and reports the outcome at a terminal.|
|(`test:integration:construct-fixtures-have-stable-bytes`)|fmt|Public Markdown constructs retain their expected bytes and are idempotent.|
|(`test:integration:build-identity-survives-versions-results-and-refusals`)|identity|Both version spellings, findings, clean reports and startup refusals identify the same executable bytes without consulting a sidecar.|
|(`test:integration:execute-only-linter-keeps-judging-with-named-digest-absence`)|identity|Execute-only installs retain version and formatter access while naming the unreadable image instead of taking either command away from their reader.|
|(`test:integration:code-span-pipes-preserve-every-cell`)|fmt|Code-span pipes are cell text, so formatting retains all four columns and both literal pipe spellings without rewriting their code spans.|
|(`test:integration:quoted-tables-keep-their-cells`)||A quoted two-column table keeps its outer and code-span pipes across two formatting passes.|
|(`test:integration:table-refusals-name-a-location-and-recovery`)|fmt|Ambiguous table refusals identify their category, source range and recovery action; an ambiguous table row names its line and retains the refused source.|
|(`test:integration:refusal-locations-cross-overlay-slots`)|fmt|Refusals after one or more overlay slots retain original lines and byte offsets, including CRLF padding and a multibyte prefix, in both modes.|
|(`test:integration:check-reports-an-unformatted-file-without-writing-it`)|fmt|Formatter check mode reports every path that would change, exits with the linter's findings status, and leaves the named file byte-for-byte alone.|
|(`test:integration:check-continues-after-a-guard-rejection`)|fmt|Formatter check mode records a guard rejection for one file and still reports a later file that would reflow, so one unsafe source does not hide the rest of the requested paths.|
|(`test:integration:records-every-non-guard-failure-in-check-and-write-modes`)|fmt|Both formatter modes record an unreadable file and invalid UTF-8 independently while retaining a good file's result; write mode formats that good file over the same tree.|
|(`test:integration:traversal-failure-allows-other-files-to-be-formatted`)|fmt|Both modes report an unreadable directory and the change to a readable file. On uid 0 the test returns early because mode bits cannot make the directory unreadable.|
|(`test:integration:leaves-block-quotes-byte-identical-in-check-and-write-modes`)|fmt|Formatter check mode reports no changes or rejections for ordinary, multi-paragraph, and list-item block quotes, and write mode leaves the fixture byte-identical.|
|(`test:integration:leaves-reference-links-and-loose-lists-byte-identical-in-check-and-write-modes`)|fmt|Formatter check mode reports no changes or rejections for shortcut, collapsed, full-reference and image references beside loose, nested and quoted lists, and write mode leaves the fixture byte-identical.|
|(`test:integration:reflowing-one-list-item-keeps-accepted-neighbors-unchanged`)|fmt|Reflowing one item leaves accepted neighboring items byte-identical and a second write changes nothing.|
|(`test:integration:write-mode-records-a-rejection-and-formats-the-remaining-file`)|fmt|Formatter write mode records a guard rejection for one file of a directory, formats the other, and reports both in one object with the findings status, so one unsafe source no longer costs the tree its formatting.|
|(`test:integration:the-graph-census-accepts-an-equal-declaration`)|cli|Equal declared and tracked sets pass the audit.|
|(`test:integration:the-graph-census-refuses-an-omitted-tracked-path`)|cli|A tracked path omitted from Meson's lists is a missing graph path.|
|(`test:integration:the-graph-census-refuses-stale-list-paths`)|cli|Stale declarations and exclusions are each rejected.|
|(`test:integration:the-graph-census-refuses-duplicate-and-patterned-declarations`)|cli|Duplicate declarations and pattern overlaps refuse the same list.|
|(`test:integration:the-graph-census-refuses-an-untracked-checkout-path`)|cli|The tracked-exclusive reader exposes a checkout path omitted by Git.|
|(`test:integration:the-graph-census-refuses-a-tracked-symlink`)|cli|A tracked symlink carries a forbidden index mode.|
|(`test:integration:the-graph-census-accepts-required-contract-rows`)|cli|A required contract accepts tracked plain files, a matching pattern and a populated directory while ignoring optional rows.|
|(`test:integration:the-graph-census-refuses-missing-required-contract-paths`)|cli|Missing required plain files and directories receive the contract path in a refusal.|
|(`test:integration:the-graph-census-refuses-unmatched-required-contract-patterns`)|cli|A required pattern without a tracked regular match is refused at its contract path.|
|(`test:integration:the-graph-census-refuses-invalid-required-contract-patterns`)|cli|Stars outside the last component and multiple stars in one pattern are refused.|
|(`test:integration:the-graph-census-refuses-invalid-required-contracts`)|cli|Malformed TOML, missing row fields and unknown contract keys are refused.|
|(`test:integration:verify-and-write-keep-the-same-publication`)|observation|Assembly verify and write retain bytes.|
|(`test:integration:one-failed-write-keeps-the-other-publication`)|observation|One assembly write failure preserves the other.|
|(`test:integration:verification-has-completed-work-without-lowering`)|observation|Burn verification does not lower lists.|
|(`test:integration:write-and-refused-maintenance-preserve-effects`)|observation|Burn write and refusal retain effects.|
|(`test:integration:failed-maintenance-publication-discloses-possible-write`)|observation|A failed JSON publication warns that its list write may have succeeded. A lost stdout result says that the list may already have moved.|
|(`test:integration:append-reports-incomplete-observation-without-changing-lists`)|observation|Incomplete append reports evaluation failure and preserves list bytes. A malformed participating source leaves its allowance list untouched.|
|(`test:integration:census-library-result-and-visit-count-are-observed`)|observation|Library census retains its result and explicit visit count.|
|(`test:integration:census-cli-publishes-one-record-and-marks-missing-list`)|observation|Census CLI records one result and a missing-list refusal.|
|(`test:integration:prepared-check-keeps-observation-out-of-results`)|integration|Capturing a prepared check preserves its complete library report and the CLI publishes a separate observation. Capturing a prepared check preserves its complete library report and the CLI still publishes a separate observation. A prepared check has the same result with and without observation capture.|
|(`test:integration:every-admitted-selector-emits-one-root`)|integration|Every admitted selector freezes one schema-2 root, including refusals.|
|(`test:integration:reader-counts-each-acquisition`)|observation|Repeated acquisitions count separately. Two distinct source acquisitions contribute twice to the logical read count.|
|(`test:integration:reader-counts-invalid-utf8-read-failure`)|observation|A failed read counts once. A tracked Markdown file with invalid UTF-8 is one failed logical acquisition.|
|(`test:integration:reader-probe-reaches-selected-python`)|observation|Python readiness enters the probe stage; shared Rust facts produce one actual parse attempt or failure per source. A selected Python source runs the readiness probe before the command. Shared Rust facts parse the current source once, including a failed parse.|
|(`test:integration:destination-publication-preserves-changes-and-counts`)|observation|Publication keeps effects and successful destination counts. Compare unchanged, changed and mode-only publication with the original primitive.|
|(`test:integration:destination-write-prefix-and-error-preserve-primitive-behavior`)|observation|A write prefix and later error keep primitive effects. A failed write retains its error while earlier successful calls remain counted.|
|(`test:integration:destination-publication-error-preserves-primitive-error`)|observation|Publication errors keep primitive identity and effects.|
|(`test:integration:export-library-result-and-refusal-are-observed`)|observation|Library export retains its result and refusal stage.|
|(`test:integration:export-cli-publishes-one-record-and-marks-unknown-owner`)|observation|Export CLI records one result and an unknown-owner refusal.|
|(`test:integration:fix-preview-observes-reads-and-writes-nothing`)|observation|Fix preview reads without mutation.|
|(`test:integration:fix-mutation-preserves-unobserved-bytes`)|observation|Observed fix mutation matches the plain sweep. An observed command writes exactly the bytes of a direct library sweep.|
|(`test:integration:fix-dirty-admission-refuses-before-publication`)|observation|Dirty fix admission refuses before publication.|
|(`test:integration:fix-partial-failure-keeps-earlier-write`)|observation|A later fix failure leaves an earlier successful write. A successful earlier write remains when a later tracked source is a directory.|
|(`test:integration:formatter-build-report-is-stable`)|fmt|Formatter build bytes omit nested timing and preserve stamp eligibility. Repeated build reports have identical complete bytes and omit nested timers.|
|(`test:integration:formatter-direct-and-refusal-observation`)|fmt|Direct formatting and refusals keep their results and observation classes. Direct timers remain, and a traversal refusal is classified. Direct formatter output retains timers and traversal failure is observed.|
|(`test:integration:formatter-write-and-file-findings`)|fmt|Formatter writes and per-file findings retain counters and effects. Write work and per-file findings have the expected stages and outcomes. A write run records its write stage while per-file findings complete.|
|(`test:integration:formatter-command-refusal-classes`)|fmt|Argument, mutation and publication failures carry their own classes. Formatter command refusals name their causes. Command-stopping formatter failures retain their origin class.|
|(`test:integration:inspect-library-calls-keep-results-and-enter-their-stage`)|observation|Inspection library calls keep results and enter their stages.|
|(`test:integration:inspect-cli-variants-publish-one-record-and-their-stage`)|observation|Inspection CLI variants each publish one record.|
|(`test:integration:project-preview-write-and-convergence`)|integration|Project preview, write and convergence retain their effects. Project observation records its own stages and reads while generated bytes converge.|
|(`test:integration:project-refusal-retains-one-observation`)|integration|Configuration refusal before project work has one classified root and no project stages. Project refusal publishes one record before project work.|
|(`test:integration:project-publication-failure-is-classified-once`)|integration|A failed project stdout write retains its exit and one publication refusal. Project publication failure keeps one root refusal. A failed stdout publication keeps the selected exit and one publication refusal.|
|(`test:integration:publication-classification-is-optional-and-complete`)|integration|A missing manifest is inert; a declared set judges unknown files and dead rows.|
|(`test:integration:refused-patterns-end-to-end`)|refused|Check reports a selected word, append records one counted allowance, and check then passes with the finding tolerated. Check and maintenance preserve typed refusal counts through the command surface.|
