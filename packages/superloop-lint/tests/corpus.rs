// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! # Label-calculus corpus integration tests
//!
//! Every test here runs against a corpus the test itself builds: an invented
//! workspace under a temporary root, or sources named in the test and handed
//! straight to the analysis. None of them locates the checkout they are running
//! in, and the counts they assert are the fixture's own and therefore exact.
//!
//! Whole-tree conformance is not asserted here at all. It is one invocation of
//! the shipped `check` command in the root pipeline, which judges the
//! repository's real declarations; a package that judged them too would be
//! asserting a property of a corpus it is not entitled to know exists
//! (´rule:lintcontracts:isolation´).
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`runtime_fixture_executes_after_publication`] | identity | A published reader fixture executes through the production command. |
//! | [`plain_burn_report_does_not_require_python`] |  | A plain burn report works without a capable Python reader because it never reads Python. |
//! | [`export_refuses_a_one_time_census_reader_failure`] |  | An export refuses a failed census read even when the later citation read succeeds. |
//! | [`failed_python_citation_read_refuses_publication`] |  | A Python citation read that fails after the readiness probe prevents a success stamp. |
//! | [`non_utf8_python_file_has_a_finding`] |  | A non-UTF-8 Python file yields its ordinary file finding and exit 3. |
//! | [`burn_keeps_allowances_after_python_reader_failure`] |  | Burn keeps an affected allowance list when the reader fails after its probe. |
//! | [`failed_prose_read_preserves_the_list`] |  | Invalid prose cannot remove the accepted count or the reason beside it. |
//! | [`a_read_error_cannot_inherit_a_citation_allowance`] |  | The same citation keeps its allowance beside a failed path read. |
//! | [`a_path_reader_failure_is_local_to_the_partition`] |  | A partition compares its own files when another partition loses a source. |
//! | [`a_missing_reference_source_skips_comparison`] |  | A carrier lost after selection skips the pair and names the cause once. |
//! | [`foreign_definition_failure_blocks_append`] |  | A malformed dependency cannot create an allowance in the citing partition. |
//! | [`selected_census_failure_preserves_inventory`] |  | A transient selected census failure cannot erase a recorded inventory discrepancy. |
//! | [`python_runtime_is_evidence_beside_stable_build_identity`] | identity | Build reports retain the reader process's runtime and change only that member when the same reader protocol reports another implementation version. |
//! | [`mixed_python_readers_refuse_before_publication`] | identity | An invocation observing different Python readers refuses rather than publishing a verdict that attributes both readings to one interpreter. |
//! | [`unusable_python_readers_refuse_before_publication`] | identity | A reader missing a required capability or answering outside the protocol refuses before either build artifact is published. |
//! | [`repository_programme_policy_is_deferred`] | cli | Explicit local ownership defers opaque rows and keeps their checker visible. |
//! | [`unknown_policy_without_programme_still_refuses`] | cli | A bare unknown activation keeps the existing loader refusal. |
//! | [`catalogued_policy_cannot_claim_programme`] | cli | A published policy cannot be claimed by a local checker. |
//! | [`programme_package_must_be_tracked_directory`] | cli | A programme package must be a tracked repository directory. |
//! | [`programme_binary_must_be_nonempty`] | cli | An empty or whitespace-only binary does not identify a checker. |
//! | [`malformed_programme_refuses`] | cli | A programme is exactly a package and binary string table. |
//! | [`deferred_list_requires_supported_shape`] | cli | Deferral admits opaque row tables but still checks their container shape. |
//! | [`deferred_policy_does_not_hide_catalogued_failure`] | cli | A deferred policy does not clear failures found by a catalogued policy. |
//! | [`inactive_prose_fails_the_check_command`] | cli | An inactive root's Markdown fails the command until prose activation is declared. |
//! | [`macro_doc_attributes_share_the_test_standard_place`] | carrier | A property-test macro's source-written documentation mints the same claim through line comments, separate doc attributes and one multiline attribute. Each form resolves from Markdown through the production entry. |
//! | [`invalid_macro_carriers_refuse_by_name`] | carrier | A marked macro body that cannot be read refuses by name, and a misplaced claim remains a placement failure instead of being rescued by its spelling. |
//! | [`python_docstrings_participate_in_production_resolution`] | carrier | An owned Python unittest method mints a claim that a Markdown record can cite, and the active profiles count its docstring as a labelled test site. |
//! | [`duplicate_python_claims_are_named`] | carrier | A second Python test minting the same claim is refused with the claim's name and both sites instead of disappearing from the label census. |
//! | [`python_source_boundaries_are_explicit`] | carrier | Python syntax errors refuse by name, while ordinary strings and files outside the owned test-path convention never mint a claim. |
//! | [`python_fix_repairs_only_safe_docstring_shapes`] | fix | A Python sweep writes only shapes with a reliable source map and preserves a correct docstring even when its spelling is outside the writer's subset. |
//! | [`python_repair_table_respects_place_endings_and_owner_scope`] | fix | A repair sweep keeps mixed endings and refuses misplaced labels and same-owner collisions while it can repair the same name in separate owners. |
//! | [`python_candidate_rejection_preserves_site_outcomes_and_continues`] | fix | Candidate rejection rolls back only the tentative site and leaves another file repairable in both preview and write mode. |
//! | [`new_form_import_guards_refuse_conflicting_rows`] |  | New-form imports refuse the listed owner-role, partition, package, root, activation, and nested conflicts before planning. |
//! | [`unknown_rename_key_with_nested_owner_has_one_diagnostic`] |  | An unknown rename key already refuses, so the nested row adds no containment error. |
//! | [`retired_import_with_nested_owner_has_one_diagnostic`] |  | A retired import with a nested row reports only its spelling refusal. |
//! | [`retired_import_row_refuses_and_converted_tree_checks`] |  | A retired import row names the checked repair fragments, and the converted tree passes the check. |
//! | [`retired_fingerprint_row_refuses_check_and_maintenance`] |  | A fingerprint row refuses check and the audit, append, and write maintenance modes that read the list. |
//! | [`replacing_a_register_keeps_its_permission_bits`] |  | Replacing a register keeps its permission bits. |
//! | [`a_file_size_limit_keeps_the_original_bytes`] |  | A file size limit leaves the register intact and lets the formatter put back the original. |
//! | [`an_export_round_trips_through_the_import_loader`] | cli | Export writes every fixture mint with its kind and head, and the import loader reads it back with the same relation. |
//! | [`prefixed_export_publishes_all_and_selected_local_owners`] | cli | Bare prefixed export publishes the complete local roster, including owners with no labels, and selection writes a singleton version-two registry. A producer exports both local owners in one registry; selection retains a singleton. |
//! | [`prefixed_registry_import_resolves_renamed_and_overridden_citations`] | cli | A consumer imports one registry with a prefix override and rename and resolves segmented bracketed and data citations with reach per effective owner. A consumer resolves both aliases from one registry with direct reach per alias. |
//! | [`export_selection_and_import_alias_refusals_leave_no_partial_result`] | cli | Bare unprefixed export, imported or unknown selections, and an invalid rename refuse without an output or partial plan. |
//! | [`an_exported_code_font_title_round_trips`] | cli | A code-formatted title exports its words and the published row is accepted by the same registry reader used by an importing corpus. |
//! | [`export_refuses_a_head_with_no_words`] | cli | Export refuses a mint whose heading has no words and leaves its requested output absent, naming the label, file, and invalid field. |
//! | [`two_exports_over_one_tree_are_byte_identical`] | cli | Two exports of one immutable tree have identical bytes, including the source header. |
//! | [`an_export_refuses_an_unknown_owner`] | cli | An export whose owner is absent refuses as a command failure and writes no document. |
//! | [`export_refuses_bad_configuration_and_output_path`] | cli | Export refuses a bad configuration before writing and reports an output failure by its path. |
//! | [`export_build_mode_publishes_report_and_stamp`] | cli | Export build mode publishes its JSON report and touches its stamp after writing the registry. |
//! | [`an_imported_citation_resolves_through_a_registry`] | check | A package's bracketed citation reaches a mint published by another repository when its may-cite row declares the edge. |
//! | [`a_retired_imported_label_is_unresolved`] | check | Removing an imported label leaves its citation as the ordinary unresolved citation failure. |
//! | [`an_import_with_different_kinds_is_refused`] | snapshot | A used kind with disjoint environment names refuses an imported registry. |
//! | [`an_import_reports_all_disjoint_used_kinds`] |  | Each disjoint used kind has its own refusal so its importer can repair it. |
//! | [`an_import_with_an_unrelated_reservation_resolves`] |  | An unrelated reservation difference leaves a valid imported citation available. |
//! | [`one_sided_imported_kind_still_resolves`] |  | A kind declared on only one side does not prevent an otherwise valid imported citation. |
//! | [`disjoint_extension_only_imported_kind_refuses`] |  | Extension-only names for a used kind still refuse when they share no local environment. |
//! | [`imported_alias_cannot_hide_a_local_package_without_naming`] |  | An imported alias cannot claim a local package name with absent or empty-prefix naming. |
//! | [`format_namespaces_refuse_foreign_identities_before_checking`] | snapshot | Format namespaces admit corpus-owned core envelopes, preserve the declared burn surface, and refuse foreign lists, policy instances and registries with both the offending namespace and the expected identity before checking. |
//! | [`unknown_registry_namespace_and_major_are_refused`] | snapshot | The import loader names an unknown namespace and its expected identity, and distinguishes an unknown major version from a namespace refusal. |
//! | [`a_malformed_imported_registry_is_refused`] | snapshot | A malformed published document refuses the importing snapshot by the registry's path. |
//! | [`an_imported_owner_with_a_partition_is_refused`] | snapshot | An imported owner cannot also claim any partition of the importing tree. |
//! | [`every_covered_asset_of_a_fixture_seeds_one_derived_mint`] | check | Every covered asset seeds exactly one derived mint, so the count of derived mints is the count of covered assets and neither an asset nor a mint is lost between the census and the analysis. The relation is one-to-one rather than merely bounded, so a collision that folded two assets into one label would show as a shortfall here. |
//! | [`a_document_citing_a_live_test_resolves_and_a_dead_one_does_not`] | check | Against a census taken from an invented workspace, all four ways of naming a test behave as the calculus says: a citation of a live test resolves, a citation of a name nobody wrote fails, a document of another owner reaches it by importing with the owner's prefix, and writing the label bare mints nothing. |
//! | [`a_cross_owner_citation_without_brackets_fails`] | check | A citation crossing an ownership boundary must say so: written bare it fails, and the failure names the owner that minted the label and spells out the imported form to write instead — delimiters included, since a rendering without them is the one form the grammar reads as nothing. Written that way it resolves. The reader is handed the repair rather than the rule. |
//! | [`a_head_the_registry_denies_fails_the_check`] | head | cites (´claim:head:a-head-whose-kind-contradicts-its-name-is-a-failure´) |
//! | [`head_checks_follow_owner_activation`] | head | Head validation follows each declared owner's activation independently. |
//! | [`manifest_coverage_follows_local_rows`] | check | Coverage starts with a local row and skips parts without labelled heads. |
//! | [`outline_allowances_select_their_own_subjects`] | check | The manifest owner accepts one missing path and one stale label independently. |
//! | [`an_outline_and_its_document_track_both_ways`] | check | With outline checks on, a missing heading points to the row that claims it. A missing row points to the table and names the heading. With the policy off, the missing row passes. |
//! | [`the_report_command_describes_the_graph_without_judging_it`] | cli | The report describes and never judges: an uncited mint and a dangling citation are both listed and the command still exits zero, while the check over the same tree fails that citation. A reverse lookup answers when asked, and a malformed question is a usage failure that prints nothing. |
//! | [`a_small_declared_graph_reports_totals_orphans_dangles_and_hubs`] | graph | The report over a small declared graph is internally consistent: the totals are the mints and citations the sources carry, a citation of a name nobody minted is listed as dangling, the mints nobody cites are the orphans and not every mint is one, the hubs come back ranked by how often they are cited, and within every owner the mints cited and the mints uncited add up to the mints there are. |
//! | [`an_assembled_publication_stales_when_a_part_changes`] | assembly | The assemble and check commands agree through the whole cycle: unpublished parts are stale and the check mode writes nothing, writing settles them in the manifest's order, editing a part stales the publication again, reassembly repairs it, and a further write finds nothing to do. |
//! | [`the_assemble_command_reports_elapsed_micros`] | cli | The assemble command reports its wall time in the result object, matching the judging commands that decide a corpus verdict. |
//! | [`an_unlisted_part_is_reported_rather_than_dropped`] | assembly | cites (´claim:assembly:a-part-no-row-names-is-reported-and-the-rest-still-assemble´) |
//! | [`a_draft_assembly_forms_no_freshness_verdict_and_refuses_write`] | assembly | A draft assembly is checked for membership but not for freshness, and writing one is refused outright so a partial assembly cannot overwrite the standing publication. An unlisted part still fires while the manifest is a draft, and removing the marker restores the freshness verdict over the very same tree. |
//! | [`the_shape_command_measures_without_judging`] | cli | The shape report measures and never judges: it counts environments, marks which are divisions, distributes the two kinds apart, and exits zero regardless. It compares the corpus with nothing, so an invented tree is reported exactly as the repository is. |
//! | [`a_fixture_census_covers_and_derives_every_test_function`] | census | The census over an invented workspace classifies and derives a label for every test function it holds, with none left underivable, and the invented manifests populate every area the profile supports. What is asserted is completeness rather than magnitude: the classification reaches the whole census, and no area goes unexercised because the fixture forgot to write one. |
//! | [`every_edge_of_a_fixture_reference_graph_lands_on_a_mint`] | graph | Every edge of a reference graph lands on a mint at both ends, and there are several edges to check rather than one: the analysis carries no edge whose endpoint is not a node of the graph it belongs to. |
//! | [`a_fixture_corpus_resolves_across_files`] | check | cites (´claim:check:the-traversal-order-decides-nothing´) |
//! | [`a_fixture_corpus_reports_every_rule_it_breaks`] | check | A corpus breaking every rule at once is told about every one of them, not merely the first: each defect is reported with its own code, and the findings arrive ordered by source and then by position, which is the order a reader would walk the tree in. |
//! | [`displayed_material_never_participates`] | prose | cites (´claim:prose:a-non-participating-region-yields-neither-occurrence-nor-finding´) |
//! | [`the_check_command_emits_json_and_exits_clean`] | cli | The check command emits exactly one JSON object on standard output, carrying the run's counts and stating no version of itself, and exits zero over a clean tree. A caller can parse the result without reading prose. |
//! | [`the_check_command_reports_elapsed_micros`] | cli | The check command reports its wall time in the result object, matching the other judging commands that decide a corpus verdict. |
//! | [`the_check_command_exits_nonzero_on_findings`] | cli | A tree with findings exits with the documented failure code and still emits its report, so a caller learns both that the run failed and precisely what failed from the same invocation. |
//! | [`a_fixture_package_tree_checks_and_then_fixes_clean`] | cli | Check, sweep, and check again leaves a tree clean and settled: the first check counts what is missing, wrong and already right; the sweep inserts, repairs and leaves alone exactly those; the second check passes; the author's own line survives with the label indented to match; and a further sweep changes nothing. |
//! | [`generated_allowance_cli_converges_after_repair`] | cli | Append admits current typed findings; repair exposes unused capacity; write removes it and a repeated write preserves bytes. A generated allowance covers current debt and lowers after its repair. |
//! | [`burn_selector_refusals_exit_usage`] | cli | Selectors without a maintenance mode and unknown selected owners exit with usage status. Maintenance selectors require a mode and name an admitted pair. |
//! | [`append_admits_spdx_path_without_remaining_failure`] | cli | An unrestricted append admits a newly found SPDX path and exits without a remaining failure. |
//! | [`the_fix_command_writes_nothing_on_a_dry_run`] | fix | cites (´claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing´) |
//! | [`the_fix_command_refuses_a_dirty_tree`] | cli | The sweep refuses to run over a tree carrying uncommitted changes and writes nothing, so its edits always arrive as a diff a reviewer can read against a clean baseline. |
//! | [`a_fixture_notice_tree_checks_and_then_fixes_clean`] | cli | cites (´claim:cli:check-then-sweep-then-check-leaves-a-tree-clean-and-settled´) |
//! | [`todo_ownership_survives_check_and_fix`] | todo | A notice's ownership citation remains resolvable through check and fix while neither its target nor its owner becomes part of the derived notice name. |
//! | [`the_todo_sweep_writes_nothing_on_a_dry_run`] | fix | cites (´claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing´) |
//! | [`a_burn_list_fails_on_growth_and_on_a_stale_row`] | burn | The ratchet binds in both directions: the census as found passes, one more reference fails as growth with the new occurrence named, and one fewer fails as a stale row until the list falls with it. A file losing its last reference leaves the list rather than standing at zero. |
//! | [`structural_root_rows_are_refused`] | layers | Root rows are refused only when workspace ownership supplies structural reach, including a root-owned member under a virtual manifest. |
//! | [`catalogued_burns_subtract_declared_patterns`] | burn | Catalogued burns subtract exact policy-local patterns from prose and code, including root censuses. |
//! | [`the_burn_command_emits_json_and_writes_nothing_by_default`] | cli | The burn command reports and writes nothing unless asked: every adopted family is registered at its census, none is rewritten, and the trees excluded from each census are named in the report rather than left to be remembered. |
//! | [`kept_and_owed_counts_sum_across_families`] | cli | A family with kept and unkept rows retains their full registered count while reporting the two parts, and the check report sums each part across two families. |
//! | [`the_burn_write_lowers_nothing_from_an_empty_declaration_and_keeps_growth`] | cli | A lowering write over empty declared lists has no ceiling to lower: growth in two files remains a finding for each file, and only append may record it. The declaration and the rest of the tree retain their bytes. |
//! | [`the_burn_command_reports_elapsed_micros`] | cli | The burn command reports its wall time in the result object, matching the judging commands that decide a corpus verdict. |
//! | [`the_external_document_in_public_pack_mode_is_honored_and_its_path_reported`] | burn | Public-pack mode reads the outside-tree document when the declared local document is absent, reports the supplied path and external source kind, and uses its modes to find public occurrences with their file and line while preserving the policy-local exclusion. |
//! | [`two_runs_over_the_same_tree_produce_payload_identical_reports`] | report | Two superloop-pack checks over the same immutable tree and verifier input emit identical JSON payloads after eliding the wall-time field, so neither filesystem order nor value matching introduces report drift. |
//! | [`check_observation_covers_admission_and_publication`] | observation | A completed direct check records entry, work and publication. |
//! | [`check_observation_survives_filters_and_configuration_refusal`] | observation | Tracing filters cannot hide the final observation on configuration refusal. |
//! | [`a_clean_build_check_publishes_stable_report_bytes`] | cli | A clean build check publishes stable report bytes and an empty, refreshed stamp. |
//! | [`a_failing_build_check_never_stamps_success`] | cli | A completed check with findings writes a report but never a success stamp. |
//! | [`a_nonempty_build_stamp_is_preserved_and_refused`] | cli | A stamp carrying foreign bytes is preserved and refused. |
//! | [`incomplete_and_writing_output_pairs_are_usage_errors`] | cli | An incomplete pair and a write paired with check outputs are usage errors. |
//! | [`an_absent_declaration_refuses_without_running_the_command`] | cli | A tree with no declaration directory refuses before command dispatch with one addressed setup diagnostic and empty stdout. |
//! | [`a_refused_snapshot_exits_one_with_an_empty_stdout`] | cli | A declaration that is not a snapshot refuses the command entire: the exit is the shared failure class rather than the findings class, and stdout is empty. A command that cannot read its own configuration has no standing to say anything about the corpus, so it says nothing rather than reporting a verdict it could not have formed. |
//! | [`a_dependent_policy_without_label_prerequisites_refuses_loudly`] | cli | A profile activated without the label calculus it reads refuses every command before dispatch. The shared configuration-failure surface keeps stdout empty and names the missing same-owner label prerequisite on stderr, so an incomplete declaration cannot silently run a partial policy. |
//! | [`a_parsed_snapshot_that_disagrees_is_judged_rather_than_refused`] | cli | A snapshot whose declaration is complete but whose partition disagrees with the tree is judged rather than refused: the run happens, the object is complete, and the exit is the findings class with the unaccounted path named in the report. |
//! | [`a_writing_mode_refuses_a_declaration_that_disagrees_with_the_tree`] | cli | Every writing mode refuses to mutate under a declaration that disagrees with the tree. That is stricter than the exit codes alone require and deliberately so: a writer that proceeded would record a conclusion drawn from a question the corpus had not answered, so it exits the failure class with an empty stdout instead. |
//! | [`a_title_minting_the_departed_document_kind_fails_at_the_catalogue`] | head | cites (´claim:head:a-title-validates-on-every-kind-the-relation-rows-its-environment´) |
//! | [`frozen_oracles_exclude_runtime_evidence`] | identity | Frozen semantic bytes exclude runtime evidence as well as build identity. |
//! | [`characterizes_no_surface_bytes`] | harness | Every command class refuses with the same empty data streams when the required shape document is absent from an invented root. |
//! | [`characterizes_check_bytes`] | harness | A check over this deliberately undeclared fixture refuses before findings can be ordered. |
//! | [`the_check_reports_a_corpus_finding_once`] | cli | A corpus finding is reported once because reporting it twice doubles a failure count a reader acts on and names the same repair twice. |
//! | [`the_check_reports_a_missing_tracked_path_once`] | cli | A missing tracked Markdown path draws one corpus finding and no reader failure, so one absent file names one repair; restoring its bytes clears it. |
//! | [`exclusive_checkout_ignores_pipes_but_reports_replaced_files`] |  | A pipe in an exclusive checkout is ignored, while a pipe replacing a tracked file is reported missing. |
//! | [`the_activation_reach_counts_a_missing_tracked_path`] | cli | A declared census surface counts both tracked paths before and after one leaves the checkout, while check reports the absent file once without calling the surface vacuous. |
//! | [`characterizes_informational_bytes`] | harness | Each informational command refuses before dispatch over this deliberately undeclared fixture. |
//! | [`characterizes_burn_bytes`] | harness | The burn report fixes its census rows and every surrounding report byte. |
//! | [`characterizes_control_bytes`] | harness | The control response file and stdout are one frozen byte sequence. |
//! | [`an_unreadable_readme_preserves_authored_bytes`] |  | A malformed byte outside a matrix leaves both prose and generated rows intact. |
//! | [`a_dangling_readme_cannot_bootstrap`] |  | A dangling folder link cannot authorize the creation of a different file. |
//! | [`python_repairs_need_a_complete_owner_census`] |  | A failed owner census cannot certify a unique Python name. |
//! | [`a_matrix_needs_each_source_in_its_folder`] |  | A failed source census cannot turn a populated matrix into an empty one. |
//! | [`a_complete_file_keeps_its_growth_verdict`] |  | Growth remains visible when another selected source fails. |
//! | [`a_stale_allowance_is_independent_of_a_path_read`] |  | A stale allowance remains comparable after a separate carrier read fails. |
//! | [`a_carrier_kind_precedes_a_file_read`] |  | A binary carrier stays opaque and a missing text file holds its pair. |
//! | [`a_policy_read_does_not_guard_a_projection`] |  | A path reader cannot refuse an independent matrix. |
//! | [`a_workspace_error_holds_python_edits`] |  | A missing member cannot certify a unique Python name. |
//! | [`a_dangling_parts_directory_is_active`] |  | A declared directory with a broken link cannot go dormant. |
//! | [`a_malformed_row_blocks_publication`] |  | A malformed manifest row cannot shorten the publication. |
//! | [`pins_wait_for_the_package_implementations`] |  | A broken implementation file cannot erase the trait pins. |
//! | [`two_sparse_sources_keep_their_matrix`] |  | Two sparse sources keep their matrix and get one finding each. |
//! | [`a_skipped_matrix_has_no_stale_verdict`] |  | A partial census permits no stale matrix verdict. |
//! | [`a_failed_python_census_keeps_the_folder_rows`] |  | An unreadable Python sibling leaves the mixed matrix intact. |
//! | [`an_unreadable_publication_is_not_absent`] |  | A failed publication comparison preserves the existing publication. |
//! | [`assembly_requires_a_readable_directory_inventory`] |  | Dangling Markdown links leave both the part inventory and the target unresolved. |
//! | [`characterizes_projection_bytes`] | harness | Projection fixes the report and every file the writer owns. |
//! | [`the_project_command_reports_elapsed_micros`] | cli | The project command reports its wall time in the result object, matching the judging commands that decide a corpus verdict. |
//! | [`characterizes_assembly_bytes`] | harness | Assembly fixes both its report and the generated publication. |
//! | [`characterizes_fix_bytes`] | harness | Both fix profiles refuse before writing over deliberately undeclared fixtures, freezing the refusal and the untouched sources. |
//! | [`citation_sites_preserve_resolved_addresses`] | cli | The executable protocol preserves citations before the first mint and exposes no document text. |
//! | [`non_participating_owner_keeps_upstream_bytes`] | cli | An explicit upstream owner preserves malformed upstream prose and census coverage through the CLI. |
//! | [`nested_root_containment_uses_tracked_paths`] | cli | Nested roots require tracked ownership metadata and refuse foreign ownership or failed enumeration. |
//! | [`nested_retired_import_refuses_parent`] |  | A parent refuses a retired child import with its nested path. |
//! | [`two_level_nested_import_rewrite_keeps_registry_path`] |  | Two nested roots preserve their outside-in declaration path and the authored registry value. |
//! | [`two_broken_list_families_have_two_records`] |  | Two malformed families produce two addressed command records. |
//! | [`two_broken_deferred_lists_have_two_records`] |  | Two deferred policy tables with bad shapes are reported independently. |
//! | [`deferred_list_rewrite_preserves_bytes_and_order`] | cli | Rewriting lists removes deactivated tables and preserves deferred content and position. |
//! | [`deferred_family_replacements_are_disjoint`] | control | Active family containers survive beside deferred bytes, while stale siblings leave without overlapping the active family's replacement. |
//! | [`invalid_rendered_lists_are_refused_unchanged`] | control | An active dotted singleton beside a deferred table is refused before the writer can replace the source with duplicate TOML tables. |
//! | [`nondeferred_inline_owner_rewrite_is_valid`] | control | The shared envelope boundary rewrites inline owners without duplicating keys even without deferred policies, and malformed source is refused unchanged. |
//! | [`programme_outside_checkout_names_tracked_directory_requirement`] | cli | A programme outside Git names its row and its tracked-directory requirement. |
//! | [`comments_reach_builds_examples_and_unlisted_packages`] |  | A clean check outside a source tree would hide five independent defects. |
//! | [`a_declared_test_needs_no_rust_suffix`] |  | A target path can omit the suffix. Losing the probe would silently certify both its tests and their claims. |
//! | [`excluded_definitions_keep_their_labels`] |  | A valid definition in an excluded package needs a membership repair. Advice to erase it would break the package's own check. |

#[path = "support/cli.rs"]
mod cli;
#[path = "support/identity.rs"]
mod identity;
#[path = "support/labels.rs"]
mod labels;
#[path = "support/observation_fixtures.rs"]
mod observation_fixtures;
use identity::byte_digest;
use observation_fixtures::*;
#[path = "support/observation.rs"]
mod observation_support;

use std::borrow::Cow;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use superloop_lint::{
    Adoption, Assembly, BurnList, CodeSurface, ExecutionPlan, Finding, LegacyRule, Location,
    OwnerNames, Package, RegisterRow, RegistryDocument, Shape, Source, VersionedRegistryDocument,
    analyze, analyze_profile, census, configuration, fixture_kind_registry,
    index_adoption as build_index_adoption, take_census, verify, verify_layers,
};

fn exported_fixture() -> RegistryDocument {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/fixture.md",
        "## One · `sec:fixture:one`\n\n## Two · `sec:fixture:two`\n",
    );
    ensure_fixture_surface(root.path());
    track(root.path());
    let out = root.path().join("registry.toml");
    let output = cli::linter()
        .args(["export", "--owner", "PROJECTA", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&out)
        .output()
        .expect("export fixture");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    RegistryDocument::parse(&fs::read_to_string(out).expect("read registry"))
        .expect("parse registry")
}

fn carrier_fixture() -> tempfile::TempDir {
    carrier_with(&[])
}

fn carrier_with(extra: &[&str]) -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary corpus");
    let policies = [
        "labels.mints-well-formed",
        "labels.mints-unique",
        "labels.citations-local-resolve",
        "profile.tests-conform",
        "profile.claims-conform",
    ];
    let mut activations = String::from("policies = [\n");
    let mut lists = String::new();
    for policy in policies.iter().chain(extra) {
        writeln!(
            activations,
            "{{ owner = \"PROJECTA\", policy = \"{policy}\" }},"
        )
        .expect("string");
        writeln!(lists, "[PROJECTA.\"{policy}\"]\nallowances = []").expect("string");
    }
    activations.push_str("]\n");
    activations.push_str(r#"omitted_label_checks = [{ owners = ["PROJECTA"], policies = ["labels.mints-kind-conform", "labels.citations-import-form", "labels.citations-imported-resolve", "labels.citations-layer-conform", "labels.generated-regions-conform"] }]"#);
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\npartitions = [{ name = \"python-tests\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &activations,
        &lists,
    );
    root
}

fn python_fixture() -> tempfile::TempDir {
    let root = carrier_fixture();
    write(
        root.path(),
        "ci/test_docstring_carrier.py",
        include_str!("../../../ci/test_docstring_carrier.py"),
    );
    write(
        root.path(),
        "docs/python.md",
        "## Python · `sec:carrier:python`\n\nThe method establishes (`claim:carrier:python-method-documentation-is-citable`).\n",
    );
    track(root.path());
    root
}

fn runtime_reader() -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("reader fixture");
    let python = std::env::split_paths(&std::env::var_os("PATH").expect("PATH"))
        .map(|path| path.join("python3"))
        .find(|path| path.is_file())
        .expect("Python reader");
    let program = format!("#!{}\n", python.display())
        + r"
import json, os, pathlib, subprocess, sys
result = subprocess.run([sys.executable, *sys.argv[1:]], input=sys.stdin.buffer.read(), capture_output=True)
if result.returncode:
    sys.stderr.buffer.write(result.stderr)
    sys.exit(result.returncode)
if os.environ.get('FIXTURE_PYTHON_FAIL_AT') or os.environ.get('FIXTURE_PYTHON_FAIL_ONLY_AT'):
    counter = pathlib.Path(os.environ['FIXTURE_PYTHON_COUNTER'])
    number = int(counter.read_text()) if counter.exists() else 0
    counter.write_text(str(number + 1))
    if (os.environ.get('FIXTURE_PYTHON_FAIL_AT') and number + 1 >= int(os.environ['FIXTURE_PYTHON_FAIL_AT'])) or (os.environ.get('FIXTURE_PYTHON_FAIL_ONLY_AT') and number + 1 == int(os.environ['FIXTURE_PYTHON_FAIL_ONLY_AT'])):
        sys.stderr.write('fixture second read failed')
        sys.exit(2)
record = json.loads(result.stdout)
if os.environ.get('FIXTURE_PYTHON_MALFORMED'):
    print('outside reader protocol')
    sys.exit(0)
if os.environ.get('FIXTURE_PYTHON_OLD') and 'ok' in record:
    record['ok'] = False
version = os.environ['FIXTURE_PYTHON_VERSION']
if os.environ.get('FIXTURE_PYTHON_MIXED') and 'ok' not in record:
    counter = pathlib.Path(os.environ['FIXTURE_PYTHON_COUNTER'])
    number = int(counter.read_text()) if counter.exists() else 0
    counter.write_text(str(number + 1))
    switch_at = int(os.environ.get('FIXTURE_PYTHON_SWITCH_AT', '2'))
    version = '9.8.7-final0' if number + 1 < switch_at else '9.8.8-final0'
record['runtime'] = dict(implementation='fixture', version=version)
print(json.dumps(record))
";
    let path = directory.path().join("python3");
    superloop_test_support::publish_new(&path, program.as_bytes(), 0o755)
        .expect("publish reader fixture");
    directory
}

fn rejecting_candidate_reader() -> tempfile::TempDir {
    let directory = tempfile::tempdir().expect("candidate reader fixture");
    let python = std::env::split_paths(&std::env::var_os("PATH").expect("PATH"))
        .map(|path| path.join("python3"))
        .find(|path| path.is_file())
        .expect("Python reader");
    let program = format!("#!{}\n", python.display())
        + r"
import json, subprocess, sys
source = sys.stdin.buffer.read()
result = subprocess.run([sys.executable, *sys.argv[1:]], input=source, capture_output=True)
if result.returncode:
    sys.stderr.buffer.write(result.stderr)
    sys.exit(result.returncode)
record = json.loads(result.stdout)
if sys.argv[-1] == 'repair' and b'test:integration:test-repairable' in source:
    record['code_signature'] = 'candidate verification fixture'
print(json.dumps(record))
";
    superloop_test_support::publish_new(
        &directory.path().join("python3"),
        program.as_bytes(),
        0o755,
    )
    .expect("publish candidate reader");
    directory
}

/// A published reader fixture executes through the production command.
///
/// # Panics
/// Panics only if fixture creation or the reader command fails.
///
/// ´claim:identity:runtime-fixture-executes-after-publication´
/// ´test:integration:runtime-fixture-executes-after-publication´
#[test]
fn runtime_fixture_executes_after_publication() {
    let root = python_fixture();
    let reader = runtime_reader();
    let output = runtime_command(root.path(), reader.path(), "9.8.7-final0")
        .output()
        .expect("published reader");
    assert!(output.status.success(), "{output:?}");
    let chosen = reader.path().join("chosen interpreter");
    fs::rename(reader.path().join("python3"), &chosen).expect("executable with spaces");
    let explicit = runtime_command(root.path(), reader.path(), "9.8.7-final0")
        .env("SUPERLOOP_LINT_PYTHON", &chosen)
        .output()
        .expect("explicit reader");
    assert!(explicit.status.success(), "{explicit:?}");
    assert!(String::from_utf8_lossy(&explicit.stdout).contains("9.8.7-final0"));

    fs::rename(&chosen, reader.path().join("python")).expect("fallback name");
    let broken = runtime_command(root.path(), reader.path(), "9.8.7-final0")
        .env("SUPERLOOP_LINT_PYTHON", &chosen)
        .output()
        .expect("broken reader");
    assert_eq!(broken.status.code(), Some(1), "{broken:?}");
    assert_eq!(broken.stdout, b"");
    assert!(String::from_utf8_lossy(&broken.stderr).contains("SUPERLOOP_LINT_PYTHON"));

    let empty = runtime_command(root.path(), reader.path(), "9.8.7-final0")
        .env("SUPERLOOP_LINT_PYTHON", "")
        .output()
        .expect("empty reader");
    assert_eq!(empty.status.code(), Some(1), "{empty:?}");
    assert_eq!(empty.stdout, b"");
}

/// A plain burn report works without a capable Python reader because it never reads Python.
///
/// # Panics
/// Panics only if the temporary fixture or command cannot run.
/// ´test:integration:plain-burn-report-does-not-require-python´
#[test]
fn plain_burn_report_does_not_require_python() {
    let root = python_fixture();
    let reader = runtime_reader();
    let output = reader_command(reader.path())
        .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
        .env("FIXTURE_PYTHON_OLD", "1")
        .args(["burn", "--root"])
        .arg(root.path())
        .output()
        .expect("plain burn report");
    assert!(matches!(output.status.code(), Some(0 | 3)), "{output:?}");
    assert!(!output.stdout.is_empty(), "{output:?}");
}

/// An export refuses a failed census read even when the later citation read succeeds.
///
/// # Panics
/// Panics only if the temporary fixture or command cannot run.
/// ´test:integration:export-refuses-a-one-time-census-reader-failure´
#[test]
fn export_refuses_a_one_time_census_reader_failure() {
    use superloop_lint as lint;
    fn accepts_error<T: std::error::Error>() {}
    let empty = tempfile::tempdir().expect("unconfigured root");
    assert!(matches!(
        lint::harvest_citations(empty.path()),
        Err(lint::ReadError::Plan(_))
    ));
    accepts_error::<lint::ReadError>();
    accepts_error::<lint::ExportError>();
    let prose = comparison_fixture();
    let plan =
        lint::ExecutionPlan::compile(prose.path(), configuration(prose.path())).expect("plan");
    assert!(lint::harvest_citations_with_plan(&plan).is_ok());
    fs::remove_file(prose.path().join("README.md")).expect("interrupt carrier");
    for reads in [
        lint::shape_with_plan(&plan).err(),
        lint::harvest_citations_with_plan(&plan).err(),
        lint::report_with_plan(&plan, None, 2).err(),
        lint::coverage_with_plan(&plan, 2).err(),
        lint::citation_sites_with_plan(&plan).err(),
        lint::citation_targets(&plan).err(),
    ] {
        let failures = reads.expect("missing carrier");
        assert!(
            matches!(failures.as_slice(), [lint::Finding::TraversalFailure { path, message }]
            if path == "README.md" && !message.is_empty()),
            "{failures:?}"
        );
    }
    write(prose.path(), "README.md", "An unmatched `run.\n");
    assert!(lint::shape_with_plan(&plan).is_ok());
    let (exit, partial) = run(&["report"], prose.path());
    assert_eq!(
        exit,
        Some(1),
        "syntax failures must refuse before publication"
    );
    assert!(partial.is_null(), "{partial}");
    assert!(matches!(
        lint::report_with_plan(&plan, None, 2).err().as_deref(),
        Some([lint::Finding::UnpairedBacktick { .. }])
    ));
    assert!(matches!(
        lint::export_with_plan(&plan, "UNKNOWN"),
        Err(lint::ExportError::Selection(_))
    ));
    assert!(matches!(
        lint::export_with_plan(&plan, "EXAMPLE"),
        Err(lint::ExportError::Reads(_))
    ));

    let root = python_fixture();
    let reader = runtime_reader();
    let out = reader.path().join("export.toml");
    let output = reader_command(reader.path())
        .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
        .env("FIXTURE_PYTHON_FAIL_ONLY_AT", "3")
        .env("FIXTURE_PYTHON_COUNTER", reader.path().join("counter"))
        .args(["export", "--owner", "PROJECTA", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&out)
        .output()
        .expect("export after census failure");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(!out.exists(), "{output:?}");
    assert!(String::from_utf8_lossy(&output.stderr).contains("fixture second read failed"));

    let python = comparison_fixture();
    write(
        python.path(),
        "tests/test_lost.py",
        "def test_lost(): pass\n",
    );
    track(python.path());
    fs::remove_file(python.path().join("tests/test_lost.py")).expect("omit tracked Python test");
    for command in ["report", "coverage", "citation-sites", "export"] {
        failed_answer(python.path(), command, None);
    }
    let missing = comparison_fixture();
    fs::remove_file(missing.path().join("README.md")).expect("remove tracked prose");
    let broken = comparison_fixture();
    fs::write(broken.path().join(".git/index"), b"broken index").expect("damage index");
    verify_inventories(broken.path());
    for corpus in [&broken, &missing] {
        for command in ["shape", "report", "coverage", "citation-sites", "export"] {
            failed_answer(corpus.path(), command, None);
        }
    }
    for command in ["report", "coverage", "citation-sites", "export"] {
        failed_answer(root.path(), command, Some("fixture second read failed"));
    }
}

fn verify_inventories(broken: &Path) {
    let empty = comparison_fixture();
    fs::remove_file(empty.path().join(".git/index")).expect("omit index");
    let (exit, report) = run(&["check"], empty.path());
    assert_eq!(exit, Some(3), "{report}");
    assert!(
        report
            .to_string()
            .contains("Git lists no tracked file here"),
        "{report}"
    );
    for command in ["shape", "report", "coverage", "citation-sites", "export"] {
        failed_answer(empty.path(), command, None);
    }
    for args in [
        &["project"][..],
        &["fix", "--profile", "test"],
        &["fix", "--profile", "todo"],
        &["burn"],
        &["assemble"],
    ] {
        assert_ne!(run(args, empty.path()).0, Some(0), "{args:?}");
        let (exit, report) = run(args, broken);
        assert_ne!(exit, Some(0), "{args:?} {report}");
        assert!(report.to_string().contains("ls-files"), "{report}");
    }
}

fn failed_answer(root: &Path, command: &str, reason: Option<&str>) {
    // Interrupt the first census after the runtime probe, with subsequent reads available.
    let reader = runtime_reader();
    let mut invocation = reader_command(reader.path());
    if reason.is_some() {
        invocation
            .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
            .env("FIXTURE_PYTHON_FAIL_ONLY_AT", "3")
            .env("FIXTURE_PYTHON_COUNTER", reader.path().join("counter"));
    }
    invocation.args([command, "--root"]).arg(root);
    let registry = reader.path().join("saved.toml");
    let report = reader.path().join("report.json");
    let stamp = reader.path().join("stamp");
    for saved in [&registry, &report, &stamp] {
        fs::write(saved, "previous").expect("old result");
    }
    if command == "export" {
        invocation
            .args([
                "--owner",
                if reason.is_some() {
                    "PROJECTA"
                } else {
                    "EXAMPLE"
                },
                "--out",
            ])
            .arg(&registry);
    }
    if command == "export" {
        invocation
            .arg("--write-report")
            .arg(&report)
            .arg("--write-stamp")
            .arg(&stamp);
    }
    let failed = invocation.output().expect("one-time failure");
    assert_eq!(failed.status.code(), Some(1), "{command}: {failed:?}");
    assert_eq!(failed.stdout, b"");
    if let Some(reason) = reason {
        assert!(
            String::from_utf8_lossy(&failed.stderr).contains(reason),
            "{failed:?}"
        );
    }
    for saved in [&registry, &report, &stamp] {
        assert_eq!(fs::read_to_string(saved).expect("old result"), "previous");
    }
}

/// A Python citation read that fails after the readiness probe prevents a success stamp.
///
/// # Panics
/// Panics only if the temporary fixture or reader command cannot run.
/// ´test:integration:failed-python-citation-read-refuses-publication´
#[test]
fn failed_python_citation_read_refuses_publication() {
    let root = python_fixture();
    let reader = runtime_reader();
    let report = reader.path().join("report.json");
    let stamp = reader.path().join("stamp");
    let output = runtime_command(root.path(), reader.path(), "9.8.7-final0")
        .env("FIXTURE_PYTHON_FAIL_AT", "3")
        .env("FIXTURE_PYTHON_COUNTER", reader.path().join("counter"))
        .arg("--write-report")
        .arg(&report)
        .arg("--write-stamp")
        .arg(&stamp)
        .output()
        .expect("reader command");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(!stamp.exists());
    assert!(!report.exists());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("fixture second read failed"),
        "{output:?}"
    );
}

/// A non-UTF-8 Python file yields its ordinary file finding and exit 3.
///
/// # Panics
/// Panics only if the temporary fixture or check command fails.
/// ´test:integration:non-utf8-python-file-has-a-finding´
#[test]
fn non_utf8_python_file_has_a_finding() {
    let root = python_fixture();
    fs::write(
        root.path().join("ci/test_docstring_carrier.py"),
        b"# coding: latin-1\n\xff\n",
    )
    .expect("non-UTF-8 source");
    let output = cli::linter()
        .args(["check", "--root"])
        .arg(root.path())
        .output()
        .expect("check source");
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("traversal_failure"),
        "{output:?}"
    );
}

/// Burn keeps an affected allowance list when the reader fails after its probe.
///
/// # Panics
/// Panics only if the fixture, reader, or maintenance command fails.
/// ´test:integration:burn-keeps-allowances-after-python-reader-failure´
#[test]
fn burn_keeps_allowances_after_python_reader_failure() {
    let root = python_fixture();
    let reader = runtime_reader();
    let source = root.path().join("ci/test_docstring_carrier.py");
    let text = fs::read_to_string(&source).expect("Python source");
    fs::write(
        &source,
        text.replacen(
            "The carrier cites",
            "The carrier cites (´claim:carrier:absent´) and",
            1,
        ),
    )
    .expect("unresolved citation");
    let lists = root.path().join(".linter/lists.toml");
    let appended = reader_command(reader.path())
        .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
        .args([
            "burn",
            "--append",
            "--owner",
            "PROJECTA",
            "--policy",
            "labels.citations-local-resolve",
            "--root",
        ])
        .arg(root.path())
        .output()
        .expect("append observed allowance");
    assert!(
        appended
            .status
            .code()
            .is_some_and(|code| code == 0 || code == 3),
        "{appended:?}"
    );
    let before = fs::read(&lists).expect("lists before burn");
    assert!(
        String::from_utf8_lossy(&before).contains("absent"),
        "{appended:?}"
    );
    let output = reader_command(reader.path())
        .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
        .env("FIXTURE_PYTHON_FAIL_AT", "5")
        .env("FIXTURE_PYTHON_COUNTER", reader.path().join("counter"))
        .args(["burn", "--write", "--root"])
        .arg(root.path())
        .output()
        .expect("burn write");
    assert_eq!(
        fs::read(&lists).expect("lists after burn"),
        before,
        "{output:?}"
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("burn report");
    assert!(
        report["targets"]
            .as_array()
            .is_some_and(|targets| targets.iter().any(|target| {
                target["reasons"].as_array().is_some_and(|reasons| {
                    reasons.iter().any(|reason| {
                        reason.as_str().is_some_and(|text| {
                            text.contains("fixture second read failed")
                                && text.contains("ci/test_docstring_carrier.py")
                        })
                    })
                })
            })),
        "{report}"
    );
}

fn reader_command(reader: &Path) -> Command {
    let mut paths = vec![reader.to_path_buf()];
    paths.extend(std::env::split_paths(
        &std::env::var_os("PATH").expect("PATH"),
    ));
    let mut command = cli::linter();
    command.env("PATH", std::env::join_paths(paths).expect("reader PATH"));
    command
}

fn runtime_command(root: &Path, reader: &Path, version: &str) -> Command {
    let mut command = reader_command(reader);
    command
        .env("FIXTURE_PYTHON_VERSION", version)
        .args(["check", "--root"])
        .arg(root);
    command
}

/// A missing input makes the pair incomplete and leaves the stored rows intact.
///
/// # Panics
/// Panics if the fixture cannot be edited or the command publishes a partial count.
fn assert_missing_input(tree: &Path, owner: &str, policy: &str, selected: &str) {
    let path = tree.join(selected);
    let source = fs::read(&path).expect("selected source");
    let register = tree.join(".linter/lists.toml");
    let held = fs::read_to_string(&register).expect("registered rows");
    assert!(held.contains(selected), "{selected}: {held}");
    fs::remove_file(&path).expect("omit tracked source");
    let (status, report) = run(
        &["burn", "--write", "--owner", owner, "--policy", policy],
        tree,
    );
    assert_eq!(status, Some(3), "{report}");
    assert_eq!(
        report["targets"][0]["coverage"], "evaluation_failed",
        "{report}"
    );
    assert_eq!(
        fs::read_to_string(&register).expect("kept rows and reasons"),
        held
    );
    fs::write(path, source).expect("restore input");
}

fn compare_archive_counts(root: &Path) {
    let shape = root.join(".linter/shape.toml");
    let indexed = fs::read(&shape).expect("fixture shape");
    let lists = root.join(".linter/lists.toml");
    let original = fs::read(&lists).expect("kept count");
    let policy = "legacy.section-references";
    write(
        root,
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\nversion = [1, 0, 0]\nuniverse = \"as-written\"\nignore = [{name=\"git\",pattern='%s\".git/\" *PATHCHAR'}]\n",
    );
    let raised = String::from_utf8(original.clone())
        .expect("text")
        .replace("maximum = 1", "maximum = 2");
    fs::write(&lists, raised).expect("spare capacity");
    let reduced = maintain_pair(root, "--write", "EXAMPLE", policy);
    assert!(
        !reduced["targets"][0]["lowered"]
            .as_array()
            .expect("reduced")
            .is_empty(),
        "{reduced}"
    );
    assert_eq!(fs::read(&lists).expect("positive counts"), original);
    write(root, "docs/note.md", "Clear.\n");
    for flag in ["--audit", "--write"] {
        let held = maintain_pair(root, flag, "EXAMPLE", policy);
        assert_eq!(held["targets"][0]["removed"], serde_json::json!([]));
        assert_eq!(held["targets"][0]["stale"][0]["observed"], 0);
        assert_eq!(fs::read(&lists).expect("archive rows"), original);
    }
    let declaration = root.join(".linter/policy-legacy-section-references.toml");
    let active = fs::read_to_string(&declaration).expect("surface");
    fs::write(
        &declaration,
        active.replace("docs/note.md", "docs/other.md"),
    )
    .expect("narrow");
    let skipped = maintain_pair(root, "--audit", "EXAMPLE", policy);
    assert!(
        skipped
            .to_string()
            .contains("no longer selected in this archive"),
        "{skipped}"
    );
    fs::write(declaration, active).expect("restore surface");
    fs::remove_file(root.join("docs/note.md")).expect("omit archive source");
    for flag in ["--audit", "--append", "--write"] {
        let held = maintain_pair(root, flag, "EXAMPLE", policy);
        assert!(held["failures"].as_u64().expect("failures") > 0, "{held}");
        assert!(
            held.to_string().contains("absent from this archive"),
            "{held}"
        );
        assert_eq!(fs::read(&lists).expect("held"), original);
    }
    fs::write(shape, indexed).expect("return to index");
    write(root, "docs/note.md", "See § 12.3 for details.\n");
}

fn compare_sibling_family(
    root: &Path,
    lists: &Path,
    maintain: impl Fn(&str) -> std::process::Output,
) {
    let policies = root.join(".linter/policies.toml");
    let active = fs::read_to_string(&policies).expect("policies");
    fs::write(
        &policies,
        active.replacen(
            "policies = [",
            r#"policies = [{owner="EXAMPLE", policy="legacy.todos"},"#,
            1,
        ),
    )
    .expect("activate sibling");
    write(
        root,
        ".linter/policy-legacy-todos.toml",
        r#"namespace = "class.linter.policy.legacy.todos"
version = [1,0,0]
[owners.EXAMPLE]
prose = '%s"docs/note.md"'
code = '%s"docs/other.rs"'
"#,
    );
    write(root, "docs/other.rs", "// plain\n");
    track(root);
    let saved = fs::read_to_string(lists).expect("current lists");
    fs::write(
        lists,
        format!("{saved}\n[EXAMPLE.\"legacy.todos\"]\npath_counts = []\n"),
    )
    .expect("sibling list");
    fs::remove_file(root.join("docs/other.rs")).expect("omit sibling input");
    let sibling = maintain("--write");
    assert_eq!(
        sibling.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&sibling.stderr)
    );
    fs::write(lists, saved).expect("restore lists");
    write(root, "docs/other.rs", "// plain\n");
    fs::write(&policies, active).expect("restore policies");
}

fn compare_value_selection() {
    let (pack, _verifier, input) = public_pack_fixture();
    write(
        pack.path(),
        "local/linter/example-burn.toml",
        &fs::read_to_string(input).expect("values"),
    );
    fs::rename(
        pack.path().join("docs/guide.md"),
        pack.path().join("docs/guide.txt"),
    )
    .expect("plain value source");
    track(pack.path());
    let policy = "public-pack.values-absent";
    let recorded = maintain_pair(pack.path(), "--append", "PROJECTA", policy);
    assert_eq!(recorded["targets"][0]["coverage"], "complete", "{recorded}");
    assert_missing_input(pack.path(), "PROJECTA", policy, "docs/guide.txt");
}

fn compare_prose_selection(root: &Path) {
    compare_archive_counts(root);
    let policy = "legacy.section-references";
    let declaration = root.join(".linter/policy-legacy-section-references.toml");
    let source = fs::read_to_string(&declaration).expect("declared surfaces");
    let lists = root.join(".linter/lists.toml");
    let original = fs::read(&lists).expect("reason");
    fs::write(&declaration, source.replace("docs/note.md", "docs/typo.md")).expect("empty prose");
    let held = maintain_pair(root, "--write", "EXAMPLE", policy);
    assert_eq!(
        held["targets"][0]["coverage"], "evaluation_failed",
        "{held}"
    );
    assert_eq!(fs::read(&lists).expect("held"), original);

    for cmd in ["check", "burn"] {
        let (_, report) = run(&[cmd], root);
        let text = report.to_string();
        assert!(text.contains("no longer selected"), "{report}");
        assert!(!text.contains("--write"), "{report}");
    }

    write(root, "docs/other.md", "Clear.\n");
    track(root);
    fs::write(
        &declaration,
        source.replace("docs/note.md", "docs/other.md"),
    )
    .expect("narrow prose");
    let audit = maintain_pair(root, "--audit", "EXAMPLE", policy);
    let change = &audit["targets"][0]["removed"][0];
    assert_eq!(change["cause"], "not_selected", "{audit}");
    assert!(change["observed"].is_null());
    assert_eq!(change["kept"], "printed manual");
    assert_eq!(fs::read(&lists).expect("audit"), original);

    let blocked = cli::linter()
        .args([
            "burn", "--write", "--owner", "EXAMPLE", "--policy", policy, "--root",
        ])
        .arg(root)
        .stderr(observation_fixtures::failed_writer())
        .output()
        .expect("reject failed notice");
    assert_eq!(blocked.status.code(), Some(1));
    assert_eq!(fs::read(&lists).expect("notice before write"), original);
    let written = maintain_pair(root, "--write", "EXAMPLE", policy);
    assert_eq!(
        written["targets"][0]["removed"][0]["kept"],
        "printed manual"
    );
    assert!(
        !fs::read_to_string(&lists)
            .expect("removed")
            .contains("docs/note.md")
    );
    fs::write(lists, original).expect("restore register");
    fs::write(declaration, source).expect("restore surface");
}

/// Invalid prose cannot remove the accepted count or the reason beside it.
///
/// # Panics
/// Panics if the fixture fails or maintenance publishes a partial comparison.
/// ´test:integration:failed-prose-read-preserves-the-list´
#[test]
fn failed_prose_read_preserves_the_list() {
    let root = tempfile::tempdir().expect("corpus");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"EXAMPLE\"]\npartitions = [{ name = \"notes\", owner = \"EXAMPLE\", pattern = '%s\"docs/\" *PATHCHAR' }, { name = \"rest\", owner = \"PROJECTA\", pattern = '(\".\" / \"a\" / \"t\" / \"p\" / \"C\" / \"s\") *PATHCHAR'  }]\nmay_cite = []\n",
        "environments = []\n",
        "policies = [{ owner = \"EXAMPLE\", policy = \"legacy.section-references\" }, { owner = \"EXAMPLE\", policy = \"labels.mints-well-formed\" }]\n",
        "[EXAMPLE.\"legacy.section-references\"]\npath_counts = []\n[EXAMPLE.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/policy-legacy-section-references.toml",
        "namespace = \"class.linter.policy.legacy.section-references\"\nversion = [1, 0, 0]\n\n[owners.EXAMPLE]\nprose = '%s\"docs/note.md\"'\ncode = '%s\"docs/note.rs\"'\n",
    );
    write(root.path(), "docs/note.md", "See § 12.3 for details.\n");
    write(root.path(), "docs/note.rs", "//! See § 2.3.\n");
    track(root.path());
    let lists = root.path().join(".linter/lists.toml");
    let policy = "legacy.section-references";
    let maintain = |mode: &str| {
        cli::linter()
            .args([
                "burn", mode, "--owner", "EXAMPLE", "--policy", policy, "--root",
            ])
            .arg(root.path())
            .output()
            .expect("write")
    };
    let baseline = maintain("--append");
    let recorded = fs::read_to_string(&lists).expect("rows");
    fs::write(
        &lists,
        recorded.replace("maximum = 1", "maximum = 1, kept = \"printed manual\""),
    )
    .expect("retain reason");
    assert!(
        fs::read_to_string(&lists)
            .expect("rows")
            .contains("printed manual")
    );
    let before = fs::read(&lists).expect("lists");
    assert!(
        String::from_utf8_lossy(&before).contains("docs/note.md"),
        "{baseline:?}"
    );
    let clean = maintain("--write");
    assert_eq!(clean.status.code(), Some(0), "{clean:?}");
    assert_eq!(fs::read(&lists).expect("baseline"), before);
    for path in ["docs/note.md", "docs/note.rs"] {
        assert_missing_input(root.path(), "EXAMPLE", policy, path);
    }
    verify_missing_label_source(root.path());
    compare_sibling_family(root.path(), &lists, maintain);
    compare_prose_selection(root.path());
    compare_value_selection();
    fs::write(root.path().join("docs/note.md"), [255]).expect("invalid prose");
    let failed = maintain("--write");
    assert_eq!(fs::read(&lists).expect("preserved"), before, "{failed:?}");
    assert_eq!(failed.status.code(), Some(3), "{failed:?}");
    assert!(String::from_utf8_lossy(&failed.stdout).contains("docs/note.md"));
    write(root.path(), "docs/note.md", "See § 12.3 for details.\n");
    assert_eq!(maintain("--write").status.code(), Some(0));

    fs::remove_file(
        root.path()
            .join(".linter/policy-legacy-section-references.toml"),
    )
    .expect("withdraw the surface");
    for mode in ["--audit", "--append", "--write"] {
        let result = maintain(mode);
        assert_eq!(result.status.code(), Some(3), "{result:?}");
        let report: serde_json::Value = serde_json::from_slice(&result.stdout).expect("report");
        assert_eq!(
            report["targets"][0]["coverage"], "evaluation_failed",
            "{report}"
        );
        assert!(report.to_string().contains("legacy.section-references"));
        assert_eq!(fs::read(&lists).expect("preserved"), before);
    }
    let independent = maintain_pair(
        root.path(),
        "--audit",
        "EXAMPLE",
        "labels.mints-well-formed",
    );
    assert_eq!(
        independent["targets"][0]["coverage"], "complete",
        "{independent}"
    );
}

fn comparison_fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("corpus");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"EXAMPLE\"]\npartitions = [{ name = \"notes\", owner = \"EXAMPLE\", pattern = '(\"note.toml\" / \"README.md\")' }, { name = \"rest\", owner = \"PROJECTA\", pattern = '(\".\" / \"a\" / \"t\" / \"p\" / \"C\" / \"s\") *PATHCHAR' }]\nmay_cite = []\n",
        "environments = []\n",
        "policies = [{ owner = \"PROJECTA\", policy = \"references.file-paths-absent\" }, { owner = \"EXAMPLE\", policy = \"references.file-paths-absent\" }, { owner = \"EXAMPLE\", policy = \"labels.mints-well-formed\" }, { owner = \"EXAMPLE\", policy = \"labels.mints-unique\" }, { owner = \"EXAMPLE\", policy = \"labels.citations-local-resolve\" }]\n",
        "[PROJECTA.\"references.file-paths-absent\"]\npath_counts = []\n[EXAMPLE.\"references.file-paths-absent\"]\npath_counts = []\n[EXAMPLE.\"labels.mints-well-formed\"]\nallowances = []\n[EXAMPLE.\"labels.mints-unique\"]\nallowances = []\n[EXAMPLE.\"labels.citations-local-resolve\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/policy-references.toml",
        "namespace = \"class.linter.policy.references.path-linking\"\nversion = [1, 0, 0]\n\n[owners.EXAMPLE.path-references]\nexclude = []\n[owners.PROJECTA.path-references]\nexclude = []\n",
    );
    write(root.path(), "note.toml", "# See tests/test_one.py\n");
    write(root.path(), "tests/test_one.py", "pass\n");
    write(root.path(), "README.md", "See (`sec:fixture:missing`).\n");
    track(root.path());
    root
}

fn verify_missing_label_source(root: &Path) {
    let shape = root.join(".linter/shape.toml");
    let tracked = fs::read_to_string(&shape).expect("shape");
    fs::write(&shape, tracked.replace("git-tracked", "tracked-exclusive")).expect("exclusive");
    fs::remove_file(root.join("docs/note.md")).expect("omit label source");
    let held = maintain_pair(root, "--audit", "EXAMPLE", "labels.mints-well-formed");
    assert_eq!(
        held["targets"][0]["coverage"], "evaluation_failed",
        "{held}"
    );
    write(root, "docs/note.md", "See § 12.3 for details.\n");
    omit_sparse(root, "docs/note.md");
    let sparse = maintain_pair(root, "--audit", "EXAMPLE", "labels.mints-well-formed");
    assert_eq!(
        sparse["targets"][0]["coverage"], "evaluation_failed",
        "{sparse}"
    );
    write(root, "docs/note.md", "See § 12.3 for details.\n");
    fs::write(shape, tracked).expect("restore universe");
}

fn verify_other_owner() {
    let dir = comparison_fixture();
    let root = dir.path();
    let shape = root.join(".linter/shape.toml");
    let tracked = fs::read_to_string(&shape).expect("shape");
    fs::write(shape, tracked.replace("git-tracked", "tracked-exclusive")).expect("exclusive");
    fs::remove_file(root.join("README.md")).expect("omit sibling input");
    let other = maintain_pair(root, "--audit", "PROJECTA", "references.file-paths-absent");
    assert_eq!(other["targets"][0]["coverage"], "complete", "{other}");
}

fn maintain_pair(root: &Path, mode: &str, owner: &str, policy: &str) -> serde_json::Value {
    let (_, report) = run(&["burn", mode, "--owner", owner, "--policy", policy], root);
    report
}

/// The same citation keeps its allowance beside a failed path read.
///
/// # Panics
/// Panics if the fixture fails or tolerance shifts to a different finding.
/// ´test:integration:a-read-error-cannot-inherit-a-citation-allowance´
#[test]
fn a_read_error_cannot_inherit_a_citation_allowance() {
    verify_other_owner();
    let root = comparison_fixture();
    let policy = "labels.citations-local-resolve";
    let recorded = maintain_pair(root.path(), "--append", "EXAMPLE", policy);
    let lists = root.path().join(".linter/lists.toml");
    assert!(
        fs::read_to_string(&lists)
            .expect("lists")
            .contains("unresolved_citation"),
        "{recorded}"
    );
    fs::write(root.path().join("note.toml"), [255]).expect("invalid text");
    let (_, report) = run(&["check"], root.path());
    let findings = report["findings"].as_array().expect("report");
    let counts = &report["configuration"];
    let attributed: u64 = counts["activations"]
        .as_array()
        .expect("activations")
        .iter()
        .map(|pair| pair["findings"].as_u64().expect("count"))
        .sum();
    assert_eq!(
        attributed
            + counts["unattributed_findings"]
                .as_u64()
                .expect("unattributed"),
        findings.len() as u64,
        "{report}"
    );
    let accepted = |code: &str| {
        findings
            .iter()
            .find(|row| row["code"] == code)
            .expect("finding")["tolerated"]
            == true
    };
    assert!(!accepted("traversal_failure"), "{report}");
    assert!(accepted("unresolved_citation"), "{report}");
    write(root.path(), "README.md", "Resolved.\n");
    let lowered = maintain_pair(root.path(), "--write", "EXAMPLE", policy);
    assert_eq!(lowered["targets"][0]["coverage"], "complete", "{lowered}");
}

/// A partition compares its own files when another partition loses a source.
///
/// # Panics
/// Panics if a foreign failure blocks the second partition.
/// ´test:integration:a-path-reader-failure-is-local-to-the-partition´
#[test]
fn a_path_reader_failure_is_local_to_the_partition() {
    let root = comparison_fixture();
    fs::write(root.path().join("note.toml"), [255]).expect("invalid text");
    let report = maintain_pair(
        root.path(),
        "--audit",
        "PROJECTA",
        "references.file-paths-absent",
    );
    assert_eq!(report["targets"][0]["coverage"], "complete", "{report}");

    let root = comparison_fixture();
    let policy = "references.file-paths-absent";
    let _baseline = maintain_pair(root.path(), "--append", "EXAMPLE", policy);
    let lists = root.path().join(".linter/lists.toml");
    let original = fs::read_to_string(&lists).expect("recorded path");
    assert!(original.contains("note.toml"));
    let held = original.replace("maximum = 1", "maximum = 1, kept = \"manual\"");
    fs::write(&lists, &held).expect("reason");
    assert!(
        Command::new("git")
            .current_dir(root.path())
            .args(["update-index", "--skip-worktree", "note.toml"])
            .status()
            .expect("mark sparse")
            .success()
    );
    let available = maintain_pair(root.path(), "--audit", "EXAMPLE", policy);
    assert_eq!(available["targets"][0]["coverage"], "complete");
    fs::remove_file(root.path().join("note.toml")).expect("omit");
    for mode in ["--audit", "--append", "--write"] {
        let report = maintain_pair(root.path(), mode, "EXAMPLE", policy);
        assert_eq!(
            report["targets"][0]["coverage"], "evaluation_failed",
            "{report}"
        );
        assert!(report.to_string().contains("git sparse-checkout disable"));
        assert!(
            report
                .to_string()
                .contains("git update-index --no-skip-worktree")
        );
        assert_eq!(fs::read_to_string(&lists).expect("rows"), held);
    }
    let independent = maintain_pair(root.path(), "--audit", "PROJECTA", policy);
    assert_eq!(independent["targets"][0]["coverage"], "complete");
    assert!(
        Command::new("git")
            .current_dir(root.path())
            .args(["update-index", "--no-skip-worktree", "note.toml"])
            .status()
            .expect("clear sparse mark")
            .success()
    );
    let absent = maintain_pair(root.path(), "--write", "EXAMPLE", policy);
    assert_eq!(absent["targets"][0]["coverage"], "evaluation_failed");
    assert_eq!(fs::read_to_string(&lists).expect("held reason"), held);
    assert!(
        Command::new("git")
            .current_dir(root.path())
            .args(["rm", "--", "note.toml"])
            .status()
            .expect("stage deletion")
            .success()
    );
    let deleted = maintain_pair(root.path(), "--write", "EXAMPLE", policy);
    assert_eq!(deleted["targets"][0]["coverage"], "complete");
    let removed = &deleted["targets"][0]["removed"][0];
    assert_eq!(removed["observed"], serde_json::Value::Null);
    assert_eq!(removed["cause"], "not_selected");
    assert_eq!(removed["kept"], "manual");
    assert!(!fs::read_to_string(lists).expect("rows").contains("manual"));
}

/// A carrier lost after selection skips the pair and names the cause once.
///
/// # Panics
/// Panics if the fixture fails or a file error is treated as clean.
/// ´test:integration:a-missing-reference-source-skips-comparison´
#[test]
fn a_missing_reference_source_skips_comparison() {
    use superloop_lint::{Control, ExecutionPlan, MaintenanceMode, maintain_generated_with_plan};
    let root = tempfile::tempdir().expect("corpus");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"EXAMPLE\"]\npartitions = [{ name = \"notes\", owner = \"EXAMPLE\", pattern = '(\"note.toml\" / \"README.md\")' }, { name = \"rest\", owner = \"PROJECTA\", pattern = '(\".\" / \"a\" / \"t\" / \"p\" / \"C\" / \"s\") *PATHCHAR' }]\nmay_cite = []\n",
        "environments = []\n",
        "policies = [{ owner = \"EXAMPLE\", policy = \"references.file-paths-absent\" }, { owner = \"EXAMPLE\", policy = \"labels.mints-well-formed\" }]\n",
        "[EXAMPLE.\"references.file-paths-absent\"]\npath_counts = []\n[EXAMPLE.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/policy-references.toml",
        "namespace = \"class.linter.policy.references.path-linking\"\nversion = [1, 0, 0]\n\n[owners.EXAMPLE.path-references]\nexclude = []\n",
    );
    write(root.path(), "note.toml", "# See tests/test_one.py\n");
    write(root.path(), "tests/test_one.py", "pass\n");
    track(root.path());
    let lists = root.path().join(".linter/lists.toml");
    let _baseline = maintain_pair(
        root.path(),
        "--append",
        "EXAMPLE",
        "references.file-paths-absent",
    );
    assert!(
        fs::read_to_string(&lists)
            .expect("rows")
            .contains("note.toml")
    );
    let before = fs::read(&lists).expect("lists");
    let plan = ExecutionPlan::compile(root.path(), configuration(root.path())).expect("plan");
    fs::write(root.path().join("note.toml"), [255]).expect("interrupt read");
    let check = superloop_lint::check_with_plan(&plan);
    assert_eq!(
        check
            .findings
            .iter()
            .filter(|item| item.message.contains("note.toml")
                && item.finding.code() == "traversal_failure")
            .count(),
        1
    );
    let result = maintain_generated_with_plan(
        plan.control_write(),
        MaintenanceMode::Write,
        &["EXAMPLE".into()],
        &["references.file-paths-absent".into()],
    );
    let Control::Completed { bytes, failures } = result else {
        panic!("{result:?}")
    };
    assert!(failures > 0);
    let response: serde_json::Value = serde_json::from_slice(&bytes).expect("result");
    assert_eq!(
        response["targets"][0]["coverage"], "evaluation_failed",
        "{response}"
    );
    assert_eq!(
        response["targets"][0]["reasons"]
            .as_array()
            .expect("reasons")
            .len(),
        1
    );
    assert_eq!(fs::read(lists).expect("lists"), before);
}

/// A malformed dependency cannot create an allowance in the citing partition.
///
/// # Panics
/// Panics if the fixture fails or an incomplete graph changes the list.
/// ´test:integration:foreign-definition-failure-blocks-append´
#[test]
fn foreign_definition_failure_blocks_append() {
    let root = tempfile::tempdir().expect("corpus");
    let policy = "labels.citations-imported-resolve";
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"DEMO\"]\npartitions = [{ name = \"author\", owner = \"DEMO\", pattern = '\"README.md\"' }, { name = \"rest\", owner = \"PROJECTA\", pattern = '(\"d\" / \".\" / \"a\" / \"t\" / \"p\" / \"C\" / \"s\") *PATHCHAR'  }]\nmay_cite = [{ owner = \"DEMO\", target = \"PROJECTA\" }]\n",
        FIXTURE_ENVIRONMENTS,
        "policies = [{ owner = \"PROJECTA\", policy = \"labels.mints-well-formed\" }, { owner = \"PROJECTA\", policy = \"labels.mints-unique\" }, { owner = \"DEMO\", policy = \"labels.mints-well-formed\" }, { owner = \"DEMO\", policy = \"labels.citations-import-form\" }, { owner = \"DEMO\", policy = \"labels.citations-imported-resolve\" }]\n",
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n[PROJECTA.\"labels.mints-unique\"]\nallowances = []\n[DEMO.\"labels.mints-well-formed\"]\nallowances = []\n[DEMO.\"labels.citations-import-form\"]\nallowances = []\n[DEMO.\"labels.citations-imported-resolve\"]\nallowances = []\n",
    );
    write(
        root.path(),
        "README.md",
        "See (`[PROJECTA-sec:fixture:one]`).\n",
    );
    write(root.path(), "docs/one.md", "## One · `sec:fixture:one`\n");
    track(root.path());
    let run = || {
        cli::linter()
            .args([
                "burn", "--append", "--owner", "DEMO", "--policy", policy, "--root",
            ])
            .arg(root.path())
            .output()
            .expect("append")
    };
    let lists = root.path().join(".linter/lists.toml");
    let before = fs::read(&lists).expect("lists");
    let clean = run();
    assert_eq!(clean.status.code(), Some(0), "{clean:?}");
    write(
        root.path(),
        "docs/one.md",
        "## One · `sec:fixture:one` and `\n",
    );
    let failed = run();
    assert_eq!(failed.status.code(), Some(3), "{failed:?}");
    assert_eq!(fs::read(lists).expect("lists"), before, "{failed:?}");
    assert!(String::from_utf8_lossy(&failed.stdout).contains("evaluation_failed"));
}

/// A transient selected census failure cannot erase a recorded inventory discrepancy.
///
/// # Panics
/// Panics if maintenance loses evidence or the fixture cannot be prepared.
/// ´test:integration:selected-census-failure-preserves-inventory´
#[test]
fn selected_census_failure_preserves_inventory() {
    let root = python_fixture();
    let reader = runtime_reader();
    let lists = root.path().join(".linter/lists.toml");
    let run = |mode: &str, fail: &str| {
        reader_command(reader.path())
            .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
            .env("FIXTURE_PYTHON_FAIL_ONLY_AT", fail)
            .env(
                "FIXTURE_PYTHON_COUNTER",
                reader.path().join(mode).with_extension(fail),
            )
            .args([
                "burn",
                mode,
                "--owner",
                "PROJECTA",
                "--policy",
                "profile.tests-conform",
                "--root",
            ])
            .arg(root.path())
            .output()
            .expect("maintenance")
    };
    write(
        root.path(),
        "ci/test_docstring_carrier.py",
        "def test_one():\n    \"\"\"One.\n\n    ´test:integration:wrong´\n    \"\"\"\n    assert True\n",
    );
    let baseline = run("--append", "99");
    let before = fs::read(&lists).expect("baseline");
    assert!(
        String::from_utf8_lossy(&before).contains("wrong"),
        "{baseline:?}"
    );
    let failed = run("--write", "3");
    assert_eq!(fs::read(&lists).expect("preserved"), before, "{failed:?}");
    assert_eq!(failed.status.code(), Some(3), "{failed:?}");
    assert!(String::from_utf8_lossy(&failed.stdout).contains("fixture second read failed"));
    assert_eq!(run("--write", "100").status.code(), Some(0));
}

/// Build reports retain the reader process's runtime and change only that
/// member when the same reader protocol reports another implementation version.
///
/// # Panics
/// Panics only if fixture IO fails or the runtime publication contract changes.
///
/// ´claim:identity:python-runtime-is-evidence-beside-stable-build-identity´
/// ´test:integration:python-runtime-is-evidence-beside-stable-build-identity´
#[test]
fn python_runtime_is_evidence_beside_stable_build_identity() {
    let root = python_fixture();
    let reader = runtime_reader();
    let report = reader.path().join("report.json");
    let stamp = reader.path().join("stamp");
    let mut reports = Vec::new();
    for version in ["9.8.7-final0", "9.8.7-final0", "9.8.8-final0"] {
        let output = runtime_command(root.path(), reader.path(), version)
            .arg("--write-report")
            .arg(&report)
            .arg("--write-stamp")
            .arg(&stamp)
            .output()
            .expect("identified reader");
        assert!(output.status.success(), "{output:?}");
        let bytes = fs::read(&report).expect("report bytes");
        let value: serde_json::Value = serde_json::from_slice(&bytes).expect("report");
        assert_eq!(value["runtime"]["python"]["implementation"], "fixture");
        assert_eq!(value["runtime"]["python"]["version"], version);
        assert!(value.get("elapsed_micros").is_none());
        reports.push(bytes);
    }
    assert_eq!(reports[0], reports[1]);
    let mut before: serde_json::Value = serde_json::from_slice(&reports[0]).expect("before");
    let mut after: serde_json::Value = serde_json::from_slice(&reports[2]).expect("after");
    assert_ne!(before["runtime"], after["runtime"]);
    before.as_object_mut().expect("object").remove("runtime");
    after.as_object_mut().expect("object").remove("runtime");
    assert_eq!(before, after);
    fs::write(
        root.path().join("ci/test_docstring_carrier.py"),
        "def broken(:\n",
    )
    .expect("invalid Python");
    let output = runtime_command(root.path(), reader.path(), "9.8.7-final0")
        .output()
        .expect("parse finding");
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let value: serde_json::Value = serde_json::from_slice(&output.stdout).expect("finding");
    assert_eq!(value["runtime"]["python"]["version"], "9.8.7-final0");
}

/// An invocation observing different Python readers refuses rather than
/// publishing a verdict that attributes both readings to one interpreter.
///
/// # Panics
/// Panics only if fixture IO fails or mixed readers publish a verdict.
///
/// ´claim:identity:mixed-python-readers-refuse-before-publication´
/// ´test:integration:mixed-python-readers-refuse-before-publication´
#[test]
fn mixed_python_readers_refuse_before_publication() {
    let root = python_fixture();
    write(
        root.path(),
        "ci/test_second.py",
        "\"\"\"Another source.\"\"\"\n",
    );
    track(root.path());
    let reader = runtime_reader();
    let report = reader.path().join("report.json");
    let stamp = reader.path().join("stamp");
    let output = runtime_command(root.path(), reader.path(), "9.8.7-final0")
        .env("FIXTURE_PYTHON_MIXED", "1")
        .env("FIXTURE_PYTHON_COUNTER", reader.path().join("counter"))
        .arg("--write-report")
        .arg(&report)
        .arg("--write-stamp")
        .arg(&stamp)
        .output()
        .expect("mixed readers");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(output.stdout, b"");
    assert!(!report.exists());
    assert!(!stamp.exists());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("mixed Python reader runtimes"),
        "{output:?}"
    );
    // The report command reads Python again after preflight. Its second
    // reader must be recorded before either observer's error is returned.
    let mut command = reader_command(reader.path());
    let report_output = command
        .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
        .env("FIXTURE_PYTHON_MIXED", "1")
        .env("FIXTURE_PYTHON_SWITCH_AT", "3")
        .env(
            "FIXTURE_PYTHON_COUNTER",
            reader.path().join("report-counter"),
        )
        .args(["report", "--root"])
        .arg(root.path())
        .output()
        .expect("mixed report readers");
    assert_eq!(report_output.status.code(), Some(1), "{report_output:?}");
    assert!(report_output.stdout.is_empty(), "{report_output:?}");
    assert!(
        String::from_utf8_lossy(&report_output.stderr).contains("mixed Python reader runtimes"),
        "{report_output:?}"
    );

    // File-writing commands must refuse the same mixed observation before
    // creating an export or changing any tracked projection file.
    let out = reader.path().join("export.toml");
    let export = reader_command(reader.path())
        .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
        .env("FIXTURE_PYTHON_MIXED", "1")
        .env(
            "FIXTURE_PYTHON_COUNTER",
            reader.path().join("export-counter"),
        )
        .args(["export", "--owner", "PROJECTA", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&out)
        .output()
        .expect("mixed export readers");
    assert_eq!(export.status.code(), Some(1), "{export:?}");
    assert!(!out.exists());
    assert!(
        String::from_utf8_lossy(&export.stderr).contains("mixed Python reader runtimes"),
        "{export:?}"
    );

    let before = Command::new("git")
        .arg("-C")
        .arg(root.path())
        .args(["status", "--porcelain", "--untracked-files=all"])
        .output()
        .expect("status before project");
    let project = reader_command(reader.path())
        .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
        .env("FIXTURE_PYTHON_MIXED", "1")
        .env(
            "FIXTURE_PYTHON_COUNTER",
            reader.path().join("project-counter"),
        )
        .args(["project", "--write", "--root"])
        .arg(root.path())
        .output()
        .expect("mixed project readers");
    assert_eq!(project.status.code(), Some(1), "{project:?}");
    assert!(project.stdout.is_empty(), "{project:?}");
    assert!(
        String::from_utf8_lossy(&project.stderr).contains("mixed Python reader runtimes"),
        "{project:?}"
    );
    let after = Command::new("git")
        .arg("-C")
        .arg(root.path())
        .args(["status", "--porcelain", "--untracked-files=all"])
        .output()
        .expect("status after project");
    assert_eq!(before.stdout, after.stdout);
}

/// A reader missing a required capability or answering outside the protocol
/// refuses before either build artifact is published.
///
/// # Panics
/// Panics only if the fixture cannot be built or a refusal publishes a result.
///
/// ´claim:identity:unusable-python-readers-refuse-before-publication´
/// ´test:integration:unusable-python-readers-refuse-before-publication´
#[test]
fn unusable_python_readers_refuse_before_publication() {
    let root = python_fixture();
    let reader = runtime_reader();
    for (variable, expected) in [
        ("FIXTURE_PYTHON_OLD", "lacks isolated mode"),
        ("FIXTURE_PYTHON_MALFORMED", "outside its protocol"),
    ] {
        let report = reader.path().join("report.json");
        let stamp = reader.path().join("stamp");
        let paths = std::iter::once(reader.path().to_path_buf())
            .chain(std::env::split_paths(
                &std::env::var_os("PATH").expect("PATH"),
            ))
            .collect::<Vec<_>>();
        let output = cli::linter()
            .env("PATH", std::env::join_paths(paths).expect("reader PATH"))
            .env("FIXTURE_PYTHON_VERSION", "9.8.7-final0")
            .env(variable, "1")
            .args(["check", "--root"])
            .arg(root.path())
            .arg("--write-report")
            .arg(&report)
            .arg("--write-stamp")
            .arg(&stamp)
            .output()
            .expect("reader refusal");
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        assert!(output.stdout.is_empty(), "{output:?}");
        assert!(!report.exists());
        assert!(!stamp.exists());
        assert!(
            String::from_utf8_lossy(&output.stderr).contains(expected),
            "{output:?}"
        );
    }
}

fn check_carrier(root: &Path) -> (std::process::Output, serde_json::Value) {
    let output = cli::linter()
        .args(["check", "--root"])
        .arg(root)
        .output()
        .expect("production entry");
    let report = serde_json::from_slice(&output.stdout).expect("check report");
    (output, report)
}

/// Extend a syntax fixture with the citation checks that its example needs.
fn activate_citations(root: &Path, owner: &str, checks: &[&str], prerequisites: &[(&str, &str)]) {
    let path = root.join(".linter/policies.toml");
    let active = fs::read_to_string(&path).expect("policies");
    let (rows, _) = active
        .split_once("omitted_label_checks =")
        .expect("syntax omissions");
    let mut rows = rows
        .trim_end()
        .strip_suffix(']')
        .expect("activation array")
        .to_owned();
    let lists = root.join(".linter/lists.toml");
    let mut tables = fs::read_to_string(&lists).expect("lists");
    for (name, policy) in checks
        .iter()
        .map(|&policy| (owner, policy))
        .chain(prerequisites.iter().copied())
    {
        write!(rows, ", {{ owner = {name:?}, policy = {policy:?} }}").expect("activation");
        writeln!(tables, "\n[{name}.{policy:?}]\nallowances = []").expect("table");
    }
    rows.push_str("]\n");
    rows.push_str(&labels::omissions(&[owner], checks));
    fs::write(path, rows).expect("citation policies");
    fs::write(lists, tables).expect("citation lists");
}

const LOCAL_POLICY: &str = "profile.notice-dispositions-conform";
const LOCAL_PROGRAMME: &str = "{ package = \"packages/local-lint\", binary = \"local-lint\" }";

fn programme_fixture(policy: &str, programme: Option<&str>, list: &str) -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary corpus");
    write(
        root.path(),
        "packages/local-lint/checker.txt",
        "repository checker\n",
    );
    write(root.path(), "adr/one.md", "## One · `sec:fixture:one`\n");
    let mut activation = format!("{{ owner = \"PROJECTA\", policy = \"{policy}\"");
    if let Some(programme) = programme {
        write!(activation, ", programme = {programme}").expect("string");
    }
    activation.push_str(" }");
    let (policies, lists) = if policy == "labels.mints-well-formed" {
        (
            format!(
                "policies = [{activation}]\n{}",
                labels::omissions(&["PROJECTA"], &[])
            ),
            format!("[PROJECTA.\"{policy}\"]\n{list}\n"),
        )
    } else {
        (
            labels::syntax_only(&["PROJECTA"], &activation),
            format!(
                "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"{policy}\"]\n{list}\n"
            ),
        )
    };
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\npartitions = [{ name = \"fixture\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &policies,
        &lists,
    );
    track(root.path());
    root
}

fn assert_programme_refusal(root: &Path, message: &str) {
    let output = programme_command(root, &["check"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, [] as [u8; 0]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains(message), "{stderr}");
}

/// Explicit local ownership defers opaque rows and keeps their checker visible.
///
/// # Panics
/// Panics only if fixture IO fails or the binary violates the deferral contract.
///
/// ´claim:cli:repository-programme-policy-is-deferred´
/// ´test:integration:repository-programme-policy-is-deferred´
#[test]
fn repository_programme_policy_is_deferred() {
    for field in ["allowances", "path_counts"] {
        let list = format!("{field} = [{{ local_identity = \"opaque\", decision = \"kept\" }}]");
        let root = programme_fixture(LOCAL_POLICY, Some(LOCAL_PROGRAMME), &list);
        let output = programme_command(root.path(), &["check"]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("report");
        assert_eq!(report["clean"], true);
        assert_eq!(report["deferred"], 1);
        assert_eq!(
            report["deferred_policies"],
            serde_json::json!([{
                "owner": "PROJECTA", "policy": LOCAL_POLICY,
                "package": "packages/local-lint", "binary": "local-lint"
            }])
        );
        assert_eq!(
            String::from_utf8_lossy(&output.stderr)
                .matches("deferred to the repository's own programme: 1 rows")
                .count(),
            1
        );
        let output = programme_command(root.path(), &["burn", "--write"]);
        assert_eq!(
            output.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let lists: toml::Table = toml::from_str(
            &fs::read_to_string(root.path().join(".linter/lists.toml")).expect("lists"),
        )
        .expect("table");
        assert_eq!(
            lists["PROJECTA"][LOCAL_POLICY][field][0]["local_identity"].as_str(),
            Some("opaque")
        );
        assert_eq!(
            programme_command(root.path(), &["check"]).status.code(),
            Some(0)
        );
    }
}

/// A bare unknown activation keeps the existing loader refusal.
///
/// # Panics
/// Panics only if fixture IO fails or the refusal changes.
///
/// ´claim:cli:unknown-policy-without-programme-still-refuses´
/// ´test:integration:unknown-policy-without-programme-still-refuses´
#[test]
fn unknown_policy_without_programme_still_refuses() {
    let root = programme_fixture(LOCAL_POLICY, None, "allowances = []");
    assert_programme_refusal(
        root.path(),
        &format!(".linter/policies.toml: {LOCAL_POLICY}: this binary catalogues no such policy"),
    );
}

/// A published policy cannot be claimed by a local checker.
///
/// # Panics
/// Panics only if fixture IO fails or a published policy can be deferred.
///
/// ´claim:cli:catalogued-policy-cannot-claim-programme´
/// ´test:integration:catalogued-policy-cannot-claim-programme´
#[test]
fn catalogued_policy_cannot_claim_programme() {
    let root = programme_fixture(
        "labels.mints-well-formed",
        Some(LOCAL_PROGRAMME),
        "allowances = []",
    );
    assert_programme_refusal(
        root.path(),
        "programme cannot claim a policy this binary catalogues",
    );
}

/// A programme package must be a tracked repository directory.
///
/// # Panics
/// Panics only if fixture IO fails or an invalid package is admitted.
///
/// ´claim:cli:programme-package-must-be-tracked-directory´
/// ´test:integration:programme-package-must-be-tracked-directory´
#[test]
fn programme_package_must_be_tracked_directory() {
    for package in [
        "",
        "packages/absent",
        "packages/untracked",
        "packages/local-lint/checker.txt",
        "../outside",
        "/",
        "packages/../packages/local-lint",
    ] {
        let programme = format!("{{ package = {package:?}, binary = \"local-lint\" }}");
        let root = programme_fixture(LOCAL_POLICY, Some(&programme), "allowances = []");
        write(
            root.path(),
            "packages/untracked/checker.txt",
            "not tracked\n",
        );
        assert_programme_refusal(root.path(), "is not a tracked directory of the repository");
    }
}

/// An empty or whitespace-only binary does not identify a checker.
///
/// # Panics
/// Panics only if fixture IO fails or an empty binary is admitted.
///
/// ´claim:cli:programme-binary-must-be-nonempty´
/// ´test:integration:programme-binary-must-be-nonempty´
#[test]
fn programme_binary_must_be_nonempty() {
    for binary in ["", "   "] {
        let programme = format!("{{ package = \"packages/local-lint\", binary = {binary:?} }}");
        let root = programme_fixture(LOCAL_POLICY, Some(&programme), "allowances = []");
        assert_programme_refusal(root.path(), "programme binary must not be empty");
    }
}

/// A programme is exactly a package and binary string table.
///
/// # Panics
/// Panics only if fixture IO fails or a malformed declaration is admitted.
///
/// ´claim:cli:malformed-programme-refuses´
/// ´test:integration:malformed-programme-refuses´
#[test]
fn malformed_programme_refuses() {
    for programme in [
        "\"local-lint\"",
        "[]",
        "{}",
        "{ package = 3, binary = \"local-lint\" }",
        "{ package = \"packages/local-lint\", binary = \"local-lint\", extra = true }",
    ] {
        let root = programme_fixture(LOCAL_POLICY, Some(programme), "allowances = []");
        assert_programme_refusal(root.path(), "malformed programme; expected");
    }
}

/// Deferral admits opaque row tables but still checks their container shape.
///
/// # Panics
/// Panics only if fixture IO fails or an invalid list shape is admitted.
///
/// ´claim:cli:deferred-list-requires-supported-shape´
/// ´test:integration:deferred-list-requires-supported-shape´
#[test]
fn deferred_list_requires_supported_shape() {
    for list in [
        "",
        "paths = []",
        "allowances = 1",
        "allowances = [1]",
        "allowances = []\npath_counts = []",
        "allowances = []\nextra = []",
    ] {
        let root = programme_fixture(LOCAL_POLICY, Some(LOCAL_PROGRAMME), list);
        assert_programme_refusal(
            root.path(),
            "deferred list must be a table with path_counts or allowances rows",
        );
    }
}

/// A deferred policy does not clear failures found by a catalogued policy.
///
/// # Panics
/// Panics only if fixture IO fails or deferral conceals a failure.
///
/// ´claim:cli:deferred-policy-does-not-hide-catalogued-failure´
/// ´test:integration:deferred-policy-does-not-hide-catalogued-failure´
#[test]
fn deferred_policy_does_not_hide_catalogued_failure() {
    let root = programme_fixture(LOCAL_POLICY, Some(LOCAL_PROGRAMME), "allowances = []");
    // Reading syntax alone cannot judge the missing target in this example.
    // The missing target must exercise resolution, even beside a deferred policy.
    activate_citations(
        root.path(),
        "PROJECTA",
        &["labels.mints-unique", "labels.citations-local-resolve"],
        &[],
    );
    write(
        root.path(),
        "adr/one.md",
        "Cites (`sec:fixture:missing`).\n",
    );
    let output = programme_command(root.path(), &["check"]);
    assert_eq!(output.status.code(), Some(3));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("report");
    assert_eq!(report["clean"], false);
    assert_eq!(report["deferred"], 1);
    assert!(report["failures"].as_u64().expect("failures") > 0);
}

/// An inactive root's Markdown fails the command until prose activation is declared.
///
/// # Panics
/// Panics only if fixture IO or command execution fails, or the verdict differs.
///
/// ´claim:cli:inactive-prose-is-a-failing-configuration-finding´
/// ´test:integration:inactive-prose-fails-the-check-command´
#[test]
fn inactive_prose_fails_the_check_command() {
    let root = tempfile::tempdir().expect("temporary root");
    write(root.path(), "adr/prose.md", "A document.\n");
    for active in [false, true] {
        declare(
            root.path(),
            DECLARED_OWNERS,
            FIXTURE_ENVIRONMENTS,
            if active {
                DECLARED_POLICIES
            } else {
                "policies = []\n"
            },
            if active { DECLARED_LISTS } else { "" },
        );
        track(root.path());
        let (output, report) = check_carrier(root.path());
        assert_eq!(
            output.status.code(),
            Some(if active { 0 } else { 3 }),
            "{report}"
        );
        let findings = report["findings"].as_array().expect("findings");
        let inactive = findings
            .iter()
            .find(|finding| finding["code"] == "inactive_prose_owner");
        if active {
            assert!(inactive.is_none(), "{report}");
            assert_eq!(report["failures"], 0);
        } else {
            let finding = inactive.expect("inactive prose finding");
            assert_eq!(finding["severity"], "failure");
            assert_eq!(finding["owner"], "PROJECTA");
            assert_eq!(finding["sources"], 1);
            assert_eq!(
                finding["message"],
                "owner PROJECTA has 1 Markdown sources but activates no labels.mints-well-formed row; activate labels.mints-well-formed to harvest and check its prose"
            );
        }
    }
}

fn macro_fixture(documentation: &str) -> tempfile::TempDir {
    let root = carrier_fixture();
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\".\"]\n[package]\nname = \"macro-fixture\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    );
    write(
        root.path(),
        "src/lib.rs",
        &format!(
            "mod properties {{ proptest::proptest! {{\n#![proptest_config(Config::default())]\n{documentation}\n#[test]\nfn property(value in any::<u8>()) {{ prop_assert_eq!(value, value); }}\n}} }}\n"
        ),
    );
    write(
        root.path(),
        "docs/property.md",
        "## Property · `sec:carrier:property`\n\nThe property establishes (`claim:carrier:macro-property-is-citable`).\n",
    );
    track(root.path());
    root
}

/// A property-test macro's source-written documentation mints the same claim
/// through line comments, separate doc attributes and one multiline attribute.
/// Each form resolves from Markdown through the production entry.
///
/// # Panics
/// Panics only if fixture IO fails or the production check loses a macro carrier.
///
/// ´claim:carrier:macro-doc-attributes-share-the-test-standard-place´
/// ´test:integration:macro-doc-attributes-share-the-test-standard-place´
#[test]
fn macro_doc_attributes_share_the_test_standard_place() {
    for documentation in [
        "/// A property holds.\n///\n/// ´claim:carrier:macro-property-is-citable´\n/// ´test:unit:property´",
        "#[doc = \"A property holds.\"]\n#[doc = \"\"]\n#[doc = \"´claim:carrier:macro-property-is-citable´\"]\n#[doc = \"´test:unit:property´\"]",
        "#[doc = \"A property holds.\\n\\n´claim:carrier:macro-property-is-citable´\\n´test:unit:property´\"]",
    ] {
        let root = macro_fixture(documentation);
        let (output, report) = check_carrier(root.path());
        assert!(output.status.success(), "{report}\n{output:?}");
        assert_eq!(report["profile"]["covered"], 1, "{report}");
        assert_eq!(report["profile"]["labelled"], 1, "{report}");
        assert_eq!(report["claim"]["mints"], 1, "{report}");
        assert_eq!(report["citations_resolved"], 1, "{report}");
        let body = fs::read_to_string(root.path().join("src/lib.rs")).expect("macro source");
        for (target, status, resolved) in [
            ("macro-property-is-citable", 0, 3),
            ("missing-top-level-doc", 3, 1),
        ] {
            write(
                root.path(),
                "src/lib.rs",
                &format!(
                    "#![doc = \"(´claim:carrier:{target}´)\"]\n#[doc = \"(´claim:carrier:{target}´)\"]\npub fn explanation() {{}}\n{body}"
                ),
            );
            let (output, report) = check_carrier(root.path());
            assert_eq!(output.status.code(), Some(status), "{report}");
            assert_eq!(report["citations_resolved"], resolved, "{report}");
            if status != 0 {
                let text = report.to_string();
                assert!(text.contains("unresolved_citation"), "{report}");
                assert!(
                    text.contains("claim:carrier:missing-top-level-doc"),
                    "{report}"
                );
            }
        }
    }
}

/// A marked macro body that cannot be read refuses by name, and a misplaced
/// claim remains a placement failure instead of being rescued by its spelling.
///
/// # Panics
/// Panics only if fixture IO fails or the check accepts an invalid macro carrier.
///
/// ´claim:carrier:invalid-macro-carriers-refuse-by-name´
/// ´test:integration:invalid-macro-carriers-refuse-by-name´
#[test]
fn invalid_macro_carriers_refuse_by_name() {
    let root = macro_fixture(
        "#[doc = \"A property holds.\"]\n#[doc = \"´test:unit:property´\"]\n#[doc = \"´claim:carrier:macro-property-is-citable´\"]",
    );
    let (output, report) = check_carrier(root.path());
    assert_eq!(output.status.code(), Some(3), "{report}");
    assert_eq!(report["claim"]["defective"], 1, "{report}");
    write(
        root.path(),
        "src/lib.rs",
        "proptest! { #[test] fn property(value in any::<u8>()) ??? }\n",
    );
    let (output, report) = check_carrier(root.path());
    assert_eq!(output.status.code(), Some(3), "{report}");
    assert!(report.to_string().contains("macro-doc-carrier"), "{report}");
    let record: serde_json::Value = serde_json::from_slice(
        output
            .stderr
            .rsplit(|byte| *byte == b'\n')
            .find(|line| !line.is_empty())
            .expect("observation record"),
    )
    .expect("JSON observation");
    let failures: u64 = record["fields"]["observation"]["stages"]
        .as_array()
        .expect("stage rows")
        .iter()
        .filter(|row| row["name"] == "reader.rust")
        .map(|row| row["counts"]["parse_rust_failures"].as_u64().unwrap_or(0))
        .sum();
    assert!(failures > 0, "{record}");
}

/// An owned Python unittest method mints a claim that a Markdown record can
/// cite, and the active profiles count its docstring as a labelled test site.
///
/// # Panics
/// Panics only if fixture IO fails or the production check violates the contract.
///
/// ´claim:carrier:python-docstrings-participate-in-production-resolution´
/// ´test:integration:python-docstrings-participate-in-production-resolution´
#[test]
fn python_docstrings_participate_in_production_resolution() {
    let root = python_fixture();
    write(
        root.path(),
        "ci/test_joined.py",
        "(\n    \"\"\"An ordinary module docstring.\"\"\"\n        \"\"\" Joined at eight.\"\"\"\n      \"\"\" Then stepped back to six.\"\"\"\n)\n",
    );
    track(root.path());
    let (output, report) = check_carrier(root.path());
    assert!(output.status.success(), "{report}\n{output:?}");
    assert_eq!(report["profile"]["covered"], 1, "{report}");
    assert_eq!(report["profile"]["labelled"], 1, "{report}");
    assert_eq!(report["citations_resolved"], 3, "{report}");
    for ending in ["\n", "\r\n", "\r"] {
        let source = format!(
            "# separators: \u{0085}\u{2028}\u{2029}\n\u{000c}# form feed\n{}",
            include_str!("../../../ci/test_docstring_carrier.py")
        )
        .replace('\n', ending);
        write(root.path(), "ci/test_docstring_carrier.py", &source);
        let tests = superloop_lint::scan_source(
            "PROJECTA",
            Path::new("ci/test_docstring_carrier.py"),
            &source,
        )
        .expect("Python AST");
        assert_eq!(tests.len(), 1);
        assert_eq!(
            tests[0].location().offset(),
            source.find("def test_").expect("test offset")
        );
        let output = cli::linter()
            .env("LC_ALL", "C")
            .args(["check", "--root"])
            .arg(root.path())
            .output()
            .expect("locale-independent production check");
        let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("report");
        assert!(output.status.success(), "{report}");
        assert_eq!(report["profile"]["labelled"], 1, "{report}");
    }
}

/// A second Python test minting the same claim is refused with the claim's
/// name and both sites instead of disappearing from the label census.
///
/// # Panics
/// Panics only if fixture IO fails or the production check loses the duplicate.
///
/// ´claim:carrier:duplicate-python-claims-are-named´
/// ´test:integration:duplicate-python-claims-are-named´
#[test]
fn duplicate_python_claims_are_named() {
    let root = python_fixture();
    let other = include_str!("../../../ci/test_docstring_carrier.py")
        .replace("test_python_claim_is_carried", "test_second_python_claim")
        .replace("test-python-claim-is-carried", "test-second-python-claim");
    write(root.path(), "ci/test_duplicate.py", &other);
    track(root.path());
    let (output, report) = check_carrier(root.path());
    assert_eq!(output.status.code(), Some(3), "{report}");
    let text = report.to_string();
    assert!(text.contains("duplicate_claim_mint"), "{report}");
    assert!(
        text.contains("claim:carrier:python-method-documentation-is-citable"),
        "{report}"
    );
    assert!(text.contains("ci/test_duplicate.py"), "{report}");

    // Crate identity must not split one partition owner's registry.
    fs::remove_file(root.path().join("ci/test_duplicate.py")).expect("remove duplicate");
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"packages/demo\"]\n",
    );
    write(
        root.path(),
        "packages/demo/Cargo.toml",
        "[package]\nname = \"different-crate-name\"\nversion = \"0.1.0\"\n",
    );
    let rust = "/// A shared claim.\n/// ´claim:carrier:python-method-documentation-is-citable´\n/// ´test:integration:rust-claim´\n#[test]\nfn rust_claim() {}\n";
    write(root.path(), "packages/demo/tests/carrier.rs", rust);
    track(root.path());
    let (output, report) = check_carrier(root.path());
    assert_eq!(output.status.code(), Some(3), "{report}");
    let text = report.to_string();
    assert!(text.contains("duplicate_claim_mint"), "{report}");
    assert!(
        text.contains("ci/test_docstring_carrier.py")
            && text.contains("packages/demo/tests/carrier.rs"),
        "{report}"
    );

    let python = include_str!("../../../ci/test_docstring_carrier.py").replace(
        "        ´claim:carrier:python-method-documentation-is-citable´",
        "        (´claim:carrier:python-method-documentation-is-citable´)",
    );
    write(root.path(), "ci/test_docstring_carrier.py", &python);
    let (output, report) = check_carrier(root.path());
    assert!(output.status.success(), "{report}");
    assert_eq!(report["claim"]["citations"], 1, "{report}");
    assert_eq!(report["claim"]["unresolved"], 0, "{report}");

    write(
        root.path(),
        "packages/demo/tests/carrier.rs",
        &rust
            .replace("rust_claim", "test_python_claim_is_carried")
            .replace(
                "test:integration:rust-claim",
                "test:integration:test-python-claim-is-carried",
            ),
    );
    let (output, report) = check_carrier(root.path());
    assert_eq!(output.status.code(), Some(3), "{report}");
    assert!(
        report.to_string().contains("colliding_derivation"),
        "{report}"
    );
}

/// Python syntax errors refuse by name, while ordinary strings and files
/// outside the owned test-path convention never mint a claim.
///
/// # Panics
/// Panics only if fixture IO fails or source selection misclassifies the fixture.
///
/// ´claim:carrier:python-source-boundaries-are-explicit´
/// ´test:integration:python-source-boundaries-are-explicit´
#[test]
fn python_source_boundaries_are_explicit() {
    let root = python_fixture();
    let fixture = include_str!("../../../ci/test_docstring_carrier.py");
    write(root.path(), "ci/ordinary.py", fixture);
    write(root.path(), "scripts/test_outside.py", fixture);
    write(
        root.path(),
        "ci/test_data.py",
        "data = '''´claim:carrier:not-a-docstring´'''\n",
    );
    track(root.path());
    let (output, report) = check_carrier(root.path());
    assert!(output.status.success(), "{report}");
    write(root.path(), "ci/test_data.py", "def test_broken(:\n");
    let (output, report) = check_carrier(root.path());
    assert_eq!(output.status.code(), Some(3), "{report}");
    assert!(report.to_string().contains("python-docstrings"), "{report}");
    assert_eq!(report["failures"], 1, "{report}");

    write(
        root.path(),
        "ci/test_data.py",
        "def ordinary():\n    '''´claim:carrier:not-a-test´'''\n\ndef outer():\n    def test_nested():\n        pass\n",
    );
    let (output, report) = check_carrier(root.path());
    assert_eq!(output.status.code(), Some(3), "{report}");
    assert_eq!(report["profile"]["covered"], 1, "{report}");
    assert!(
        report.to_string().contains("unwarranted_commentary_mint"),
        "{report}"
    );
    write(
        root.path(),
        "ci/test_data.py",
        "def ordinary():\n    '''An ordinary docstring.'''\n\ndef outer():\n    def test_nested():\n        pass\n",
    );
    let (output, report) = check_carrier(root.path());
    assert!(output.status.success(), "{report}");
    assert_eq!(report["profile"]["covered"], 1, "{report}");

    // Both package-local roots participate, and retain integration classification.
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"packages/demo\"]\n",
    );
    write(
        root.path(),
        "packages/demo/Cargo.toml",
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n",
    );
    fs::remove_file(root.path().join("ci/test_docstring_carrier.py")).expect("move fixture");
    for path in [
        "tests/test_carrier.py",
        "packages/demo/ci/test_carrier.py",
        "packages/demo/tests/test_carrier.py",
    ] {
        write(root.path(), path, fixture);
        track(root.path());
        let (output, report) = check_carrier(root.path());
        assert!(output.status.success(), "{report}");
        assert_eq!(report["profile"]["covered"], 1, "{report}");
        assert_eq!(report["profile"]["labelled"], 1, "{report}");
        fs::remove_file(root.path().join(path)).expect("move fixture");
    }
    write(root.path(), "ci/test_docstring_carrier.py", fixture);
    track(root.path());
    let mut command = cli::linter();
    command
        .args([
            "fix",
            "--profile",
            "test",
            "--write",
            "--allow-dirty",
            "--root",
        ])
        .arg(root.path());
    let output = command.output().expect("repair entry");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(
        fs::read_to_string(root.path().join("ci/test_docstring_carrier.py"))
            .expect("unchanged Python"),
        fixture
    );

    assert_inactive_fix_needs_no_python(root.path(), &mut command);
    assert_missing_python_refusal(root.path());
}

fn assert_inactive_fix_needs_no_python(root: &Path, command: &mut Command) {
    declare(
        root,
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\npartitions = [{ name = \"python-tests\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &labels::syntax_only(&["PROJECTA"], ""),
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    let reader = runtime_reader();
    let paths = std::iter::once(reader.path().to_path_buf())
        .chain(std::env::split_paths(
            &std::env::var_os("PATH").expect("PATH"),
        ))
        .collect::<Vec<_>>();
    let output = command
        .env("PATH", std::env::join_paths(paths).expect("reader PATH"))
        .env("FIXTURE_PYTHON_OLD", "1")
        .output()
        .expect("inactive test profile");
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("fix report");
    assert!(report["runtime"]["python"].is_null(), "{report}");
}

fn assert_missing_python_refusal(root: &Path) {
    let commands = tempfile::tempdir().expect("isolated command path");
    let git = std::env::split_paths(&std::env::var_os("PATH").expect("PATH"))
        .map(|path| path.join("git"))
        .find(|path| path.is_file())
        .expect("git on PATH");
    std::os::unix::fs::symlink(git, commands.path().join("git")).expect("git only");
    let reader = runtime_reader();
    std::os::unix::fs::symlink(
        reader.path().join("python3"),
        commands.path().join("python"),
    )
    .expect("fallback name");
    let fallback = runtime_command(root, commands.path(), "9.8.7-final0")
        .env("PATH", commands.path())
        .output()
        .expect("second interpreter");
    assert!(
        String::from_utf8_lossy(&fallback.stdout).contains("9.8.7-final0"),
        "{fallback:?}"
    );
    fs::remove_file(commands.path().join("python")).expect("remove fallback");
    let output = cli::linter()
        .env("PATH", commands.path())
        .args(["check", "--root"])
        .arg(root)
        .output()
        .expect("check without Python");
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("python3 cannot start")
            && String::from_utf8_lossy(&output.stderr).contains("python cannot start"),
        "{output:?}"
    );
}

/// A Python sweep writes only shapes with a reliable source map and preserves
/// a correct docstring even when its spelling is outside the writer's subset.
///
/// # Panics
/// Panics only if the fixture cannot be built or the sweep damages a source.
///
/// ´claim:fix:python-docstring-repair-keeps-unsafe-sites-unchanged´
/// ´test:integration:python-fix-repairs-only-safe-docstring-shapes´
#[test]
fn python_fix_repairs_only_safe_docstring_shapes() {
    let root = carrier_fixture();
    let missing = "def test_missing():\r\n    pass\r\n";
    let wrong = "def test_wrong():\n    \"\"\"Checks a result.\n\n    ´test:integration:old-name´\n    \"\"\"\n    pass\n";
    let correct =
        "def test_correct():\r\n    r'''´test:integration:test-correct´'''\r\n    pass\r\n";
    let unsafe_site = "def test_unsafe():\n    \"\"\"One line.\"\"\"\n    pass\n";
    let claim = "def test_claim():\n    \"\"\"Checks a result.\n\n    ´claim:carrier:does-work´\n    \"\"\"\n    pass\n";
    let mixed = "def test_mixed():\n    \"\"\"Checks a result.\n\n    ´test:integration:old-name´ ´claim:carrier:authored-words´\n    \"\"\"\n    pass\n";
    let prose = "def test_prose():\n    \"\"\"Checks a result.\n    \"\"\"\n    pass\n\ndef test_joined():\n    (\n    \"\"\"Joined\"\"\"\n        \"\"\" at eight\"\"\"\n      \"\"\" then six\"\"\"\n    )\n    pass\n";
    let inline = "def test_inline(): pass\n";
    write(root.path(), "ci/test_missing.py", missing);
    write(root.path(), "ci/test_wrong.py", wrong);
    write(root.path(), "ci/test_correct.py", correct);
    write(root.path(), "ci/test_unsafe.py", unsafe_site);
    write(root.path(), "ci/test_claim.py", claim);
    write(root.path(), "ci/test_mixed.py", mixed);
    write(root.path(), "ci/test_prose.py", prose);
    write(root.path(), "ci/test_inline.py", inline);
    track(root.path());
    let output = cli::linter()
        .args([
            "fix",
            "--profile",
            "test",
            "--write",
            "--allow-dirty",
            "--root",
        ])
        .arg(root.path())
        .output()
        .expect("Python sweep");
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("fix report");
    assert_eq!(report["files_changed"], 4, "{report}");
    assert_eq!(report["inserted"], 3, "{report}");
    assert_eq!(report["repaired"], 1, "{report}");
    assert_eq!(report["unchanged"], 1, "{report}");
    assert_eq!(report["refused"], 4, "{report}");
    assert!(
        report
            .to_string()
            .contains("mixes a label with authored words"),
        "{report}"
    );
    assert!(
        report
            .to_string()
            .contains("concatenated or nonliteral source"),
        "{report}"
    );
    assert_eq!(
        fs::read_to_string(root.path().join("ci/test_missing.py")).expect("inserted"),
        "def test_missing():\r\n    \"\"\"´test:integration:test-missing´\"\"\"\r\n    pass\r\n"
    );
    assert_eq!(
        fs::read_to_string(root.path().join("ci/test_wrong.py")).expect("replaced"),
        "def test_wrong():\n    \"\"\"Checks a result.\n\n    ´test:integration:test-wrong´\n    \"\"\"\n    pass\n"
    );
    assert_eq!(
        fs::read_to_string(root.path().join("ci/test_mixed.py")).expect("mixed"),
        mixed
    );
    assert_eq!(
        fs::read_to_string(root.path().join("ci/test_prose.py")).expect("prose"),
        "def test_prose():\n    \"\"\"Checks a result.\n\n    ´test:integration:test-prose´\n    \"\"\"\n    pass\n\ndef test_joined():\n    (\n    \"\"\"Joined\"\"\"\n        \"\"\" at eight\"\"\"\n      \"\"\" then six\"\"\"\n    )\n    pass\n"
    );
    assert_eq!(
        fs::read_to_string(root.path().join("ci/test_correct.py")).expect("correct"),
        correct
    );
    assert_eq!(
        fs::read_to_string(root.path().join("ci/test_unsafe.py")).expect("unsafe"),
        unsafe_site
    );
    assert_eq!(
        fs::read_to_string(root.path().join("ci/test_inline.py")).expect("inline"),
        inline
    );
    assert!(
        fs::read_to_string(root.path().join("ci/test_claim.py"))
            .expect("claim")
            .contains("´claim:carrier:does-work´\n    ´test:integration:test-claim´")
    );
    assert!(
        report.to_string().contains("one-line docstring"),
        "{report}"
    );
    assert!(report.to_string().contains("one-line suite"), "{report}");
}

/// A repair sweep keeps mixed endings and refuses misplaced labels and same-owner
/// collisions while it can repair the same name in separate owners.
///
/// # Panics
/// Panics only if a fixture or the Python sweep cannot be run as described.
///
/// ´claim:fix:python-repair-table-respects-place-endings-and-owner-scope´
/// ´test:integration:python-repair-table-respects-place-endings-and-owner-scope´
#[test]
fn python_repair_table_respects_place_endings_and_owner_scope() {
    let root = carrier_fixture();
    let misplaced = "def test_misplaced():\n    \"\"\"´test:integration:old-name´\n    Authored words.\n    \"\"\"\n    pass\n";
    let endings = "def test_correct():\n    \"\"\"´test:integration:test-correct´\"\"\"\n    pass\n\ndef test_endings():\r\n    pass\r\n";
    let collision = "def test_duplicate():\n    pass\n";
    write(root.path(), "ci/test_misplaced.py", misplaced);
    write(root.path(), "ci/test_endings.py", endings);
    write(root.path(), "ci/test_collision_a.py", collision);
    write(root.path(), "ci/test_collision_b.py", collision);
    track(root.path());
    let (status, report) = run(
        &["fix", "--profile", "test", "--write", "--allow-dirty"],
        root.path(),
    );
    assert_eq!(status, Some(3), "{report}");
    assert_eq!(report["inserted"], 1, "{report}");
    assert_eq!(report["repaired"], 0, "{report}");
    assert_eq!(report["unchanged"], 1, "{report}");
    assert_eq!(report["refused"], 3, "{report}");
    for reason in ["earlier test label", "collides in this owner"] {
        assert!(report.to_string().contains(reason), "{reason}: {report}");
    }
    let fixed = fs::read_to_string(root.path().join("ci/test_endings.py")).expect("mixed source");
    assert!(fixed.starts_with("def test_correct():\n"));
    assert!(fixed.contains("def test_endings():\r\n    \"\"\""));
    assert!(fixed.ends_with("\n    pass\r\n"), "{fixed}");
    for (path, original) in [
        ("ci/test_misplaced.py", misplaced),
        ("ci/test_collision_a.py", collision),
        ("ci/test_collision_b.py", collision),
    ] {
        assert_eq!(
            fs::read_to_string(root.path().join(path)).expect(path),
            original
        );
    }

    let other = tempfile::tempdir().expect("different owners fixture");
    write(
        other.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"packages/other\"]\n",
    );
    write(
        other.path(),
        "packages/other/Cargo.toml",
        "[package]\nname = \"other\"\nversion = \"0.1.0\"\n",
    );
    write(other.path(), "ci/test_owner_a.py", collision);
    write(other.path(), "packages/other/ci/test_owner_b.py", collision);
    let policies = [
        "labels.mints-well-formed",
        "labels.mints-unique",
        "labels.citations-local-resolve",
        "profile.tests-conform",
        "profile.claims-conform",
    ];
    let mut activations = String::from("policies = [\n");
    let mut lists = String::new();
    for owner in ["PROJECTA", "PROJECTB"] {
        for policy in policies {
            writeln!(
                activations,
                "{{ owner = \"{owner}\", policy = \"{policy}\" }},"
            )
            .expect("policy row");
            writeln!(lists, "[{owner}.\"{policy}\"]\nallowances = []").expect("policy list");
        }
    }
    activations.push_str("]\n");
    declare(
        other.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"PROJECTB\"]\npartitions = [{ name = \"root\", owner = \"PROJECTA\", pattern = '(%s\".linter\" [ \"/\" *VCHAR ] / %s\"Cargo.toml\" / %s\"ci\" [ \"/\" *VCHAR ])' }, { name = \"other\", owner = \"PROJECTB\", pattern = '%s\"packages/other\" [ \"/\" *VCHAR ]' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &activations,
        &lists,
    );
    track(other.path());
    let (status, report) = run(
        &["fix", "--profile", "test", "--write", "--allow-dirty"],
        other.path(),
    );
    assert_eq!(status, Some(0), "{report}");
    assert_eq!(report["inserted"], 2, "{report}");
    assert_eq!(report["refused"], 0, "{report}");
}

/// Candidate rejection rolls back only the tentative site and leaves another
/// file repairable in both preview and write mode.
///
/// # Panics
/// Panics only if the published reader fixture or repair command fails.
///
/// ´claim:fix:python-candidate-rejection-preserves-site-outcomes-and-continues´
/// ´test:integration:python-candidate-rejection-preserves-site-outcomes-and-continues´
#[test]
fn python_candidate_rejection_preserves_site_outcomes_and_continues() {
    let root = carrier_fixture();
    let rollback = "def test_correct():\n    \"\"\"´test:integration:test-correct´\"\"\"\n    pass\n\ndef test_repairable():\n    pass\n\ndef test_unsafe():\n    \"\"\"One line.\"\"\"\n    pass\n";
    let other = "def test_other():\n    pass\n";
    write(root.path(), "ci/test_rollback.py", rollback);
    write(root.path(), "ci/test_other.py", other);
    track(root.path());
    let reader = rejecting_candidate_reader();

    for write_mode in [false, true] {
        let mut command = reader_command(reader.path());
        command
            .args(["fix", "--profile", "test", "--allow-dirty", "--root"])
            .arg(root.path());
        if write_mode {
            command.arg("--write");
        }
        let output = command.output().expect("candidate rejection sweep");
        assert_eq!(output.status.code(), Some(3), "{output:?}");
        let report: serde_json::Value =
            serde_json::from_slice(&output.stdout).expect("repair report");
        assert_eq!(report["unchanged"], 1, "{report}");
        assert_eq!(report["refused"], 2, "{report}");
        assert_eq!(report["inserted"], 1, "{report}");
        assert_eq!(report["repaired"], 0, "{report}");
        assert_eq!(report["files_changed"], 1, "{report}");
        let findings = report["findings"].as_array().expect("site findings");
        assert_eq!(findings.len(), 2, "{report}");
        let repairable = findings
            .iter()
            .find(|finding| finding["asset"] == "test_repairable")
            .expect("repairable site finding");
        assert_eq!(repairable["repair"]["kind"], "none");
        assert_eq!(repairable["code"], "unfixable_standard_place");
        assert!(
            repairable["reason"].as_str().is_some_and(|reason| reason
                .contains("candidate Python code changed outside docstrings")
                && reason.contains("expected ´test:integration:test-repairable´")),
            "{repairable}"
        );
        let unsafe_site = findings
            .iter()
            .find(|finding| finding["asset"] == "test_unsafe")
            .expect("unsafe site finding");
        assert!(
            unsafe_site["reason"]
                .as_str()
                .is_some_and(|reason| reason.contains("one-line docstring")
                    && !reason.contains("candidate Python")),
            "{unsafe_site}"
        );
        assert_eq!(
            fs::read_to_string(root.path().join("ci/test_rollback.py")).expect("rollback source"),
            rollback
        );
        let written_other =
            fs::read_to_string(root.path().join("ci/test_other.py")).expect("other source");
        if write_mode {
            assert!(written_other.contains("´test:integration:test-other´"));
        } else {
            assert_eq!(written_other, other);
        }
    }
}

fn imported_fixture(document: &RegistryDocument) -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(root.path());
    declare(
        root.path(),
        "root_owner = \"ROOT\"\nowners = [\"ROOT\", \"DEMO\", \"PROJECTA\"]\n\
         imports = [{ registry = \".linter/imports/project-a.toml\", renames = { PROJECTA = \"PROJECTA\" } }]\n\
         partitions = [\
           { name = \"fixture-root\", owner = \"ROOT\", pattern = '(%s\"Cargo.toml\" / %s\"README.md\" / %s\"adr\" [ \"/\" *VCHAR ] / %s\"docs\" [ \"/\" *VCHAR ] / %s\"src\" [ \"/\" *VCHAR ] / %s\".linter\" [ \"/\" *VCHAR ])' },\
           { name = \"demo-package\", owner = \"DEMO\", pattern = '%s\"packages/demo\" [ \"/\" *VCHAR ]' }\
         ]\n\
         may_cite = [{ owner = \"DEMO\", target = \"PROJECTA\" }]\n",
        FIXTURE_ENVIRONMENTS,
        &labels::syntax_only(&["DEMO"], ""),
        "[DEMO.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/imports/project-a.toml",
        &document.render(),
    );
    write(
        root.path(),
        "packages/demo/docs/note.md",
        "## Note · `sec:demo:note`\n\nThe decision is (`[PROJECTA-sec:fixture:one]`).\n",
    );
    track(root.path());
    root
}

/// New-form imports refuse the listed owner-role, partition, package, root,
/// activation, and nested conflicts before planning.
/// ´test:integration:new-form-import-guards-refuse-conflicting-rows´
#[test]
fn new_form_import_guards_refuse_conflicting_rows() {
    let standard =
        "registry = \".linter/imports/project-a.toml\", renames = { PROJECTA = \"PROJECTA\" }";
    for (name, from, to, expected) in [
        (
            "export prefix",
            "root_owner =",
            "export_prefix = \"BAD--PREFIX\"\nroot_owner =",
            "Invalid export prefix BAD--PREFIX. Use LIB2-DOCS",
        ),
        (
            "registry path",
            standard,
            "registry = \"../outside.toml\"",
            "registry path must stay under",
        ),
        (
            "import prefix",
            standard,
            "registry = \".linter/imports/project-a.toml\", prefix = \"BAD--PREFIX\"",
            "invalid import prefix BAD--PREFIX. Use LIB2-DOCS",
        ),
        (
            "partition",
            standard,
            "registry = \".linter/imports/project-a.toml\", partition = \"foreign\"",
            "cannot take a partition",
        ),
        (
            "across rows",
            standard,
            "registry = \".linter/imports/project-a.toml\" }, { registry = \".linter/imports/project-a.toml\"",
            "collides with source owner",
        ),
        (
            "local partition",
            standard,
            "registry = \".linter/imports/project-a.toml\", renames = { PROJECTA = \"DEMO\" }",
            "claims a local partition row",
        ),
        (
            "root role",
            "root_owner = \"ROOT\"",
            "root_owner = \"PROJECTA\"",
            "claims the local root_owner role",
        ),
        (
            "non-participating",
            "may_cite =",
            "non_participating = [{ owner = \"PROJECTA\", reason = \"External\" }]\nmay_cite =",
            "claims a local non_participating row",
        ),
        (
            "nested",
            "may_cite =",
            "nested = [{ owner = \"PROJECTA\", root = \"nested\", reason = \"External\" }]\nmay_cite =",
            "nested rows require a local owner",
        ),
    ] {
        let root = imported_fixture(&exported_fixture());
        let path = root.path().join(".linter/owners.toml");
        let owners = fs::read_to_string(&path).expect("owners");
        assert!(owners.contains(from), "{name}: fixture changed");
        fs::write(&path, owners.replace(from, to)).expect("changed owners");
        let refusals = configuration(root.path())
            .refusals()
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(refusals.contains(expected), "{name}: {refusals}");
        assert!(
            ExecutionPlan::compile(root.path(), configuration(root.path())).is_err(),
            "{name}"
        );
    }
    let root = imported_fixture(&exported_fixture());
    let path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&path).expect("owners").replace("\"DEMO\", \"PROJECTA\"]", "\"DEMO\", \"PROJECTA\", \"DOCS\"]").replace(standard, "registry = \".linter/imports/project-a.toml\", renames = { CONCEPT = \"DOCS\", DESIGN = \"DOCS\" }");
    fs::write(path, owners).expect("colliding owners");
    write(
        root.path(),
        ".linter/imports/project-a.toml",
        &prefixed_export_fixture().1.render(),
    );
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        refusals.contains("collides with another source owner"),
        "{refusals}"
    );
}

/// An unknown rename key already refuses, so the nested row adds no containment error.
/// ´test:integration:unknown-rename-key-with-nested-owner-has-one-diagnostic´
#[test]
fn unknown_rename_key_with_nested_owner_has_one_diagnostic() {
    let root = imported_fixture(&exported_fixture());
    let path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&path).expect("owners")
        .replace("may_cite =", "nested = [{ owner = \"PROJECTA\", root = \"nested\", reason = \"External\" }]\nmay_cite =")
        .replace("renames = { PROJECTA = \"PROJECTA\" }", "renames = { UNKNOWN = \"PROJECTA\" }");
    fs::write(path, owners).expect("owners");
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert!(
        refusals[0].contains("unknown rename keys UNKNOWN"),
        "{refusals:?}"
    );
}

/// A retired import with a nested row reports only its spelling refusal.
/// ´test:integration:retired-import-with-nested-owner-has-one-diagnostic´
#[test]
fn retired_import_with_nested_owner_has_one_diagnostic() {
    let root = imported_fixture(&exported_fixture());
    let path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&path).expect("owners")
        .replace("may_cite =", "nested = [{ owner = \"PROJECTA\", root = \"nested\", reason = \"External\" }]\nmay_cite =")
        .replace("registry = \".linter/imports/project-a.toml\", renames = { PROJECTA = \"PROJECTA\" }", "owner = \"PROJECTA\", registry = \".linter/imports/project-a.toml\"");
    fs::write(path, owners).expect("owners");
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert_eq!(refusals.len(), 1, "{refusals:?}");
    assert!(refusals[0].contains("imports row 1"), "{refusals:?}");
}

/// A retired import row names the checked repair fragments, and the converted
/// tree passes the check.
///
/// # Panics
/// Panics only if the temporary fixture cannot be built or the CLI cannot run.
///
/// ´test:integration:retired-import-row-refuses-and-converted-tree-checks´
#[test]
fn retired_import_row_refuses_and_converted_tree_checks() {
    let root = imported_fixture(&exported_fixture());
    let path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&path).expect("owners");
    fs::write(
        &path,
        owners.replace(
            "registry = \".linter/imports/project-a.toml\", renames = { PROJECTA = \"PROJECTA\" }",
            "owner = \"PROJECTA\", registry = \".linter/imports/project-a.toml\"",
        ),
    )
    .expect("retired import");
    let loaded = configuration(root.path());
    assert!(loaded.snapshot().is_none());
    let output = programme_command(root.path(), &["check"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    for required in [
        ".linter/owners.toml",
        "imports row 1",
        "renames",
        "registry exports",
        "exporting repository's registry exports PROJECTA",
        "version-two registries",
        "template that generates this file",
        "registration and `may_cite` edges",
    ] {
        assert!(message.contains(required), "missing {required}: {message}");
    }
    fs::write(&path, owners).expect("converted import");
    let (status, report) = run(&["check"], root.path());
    assert_eq!(status, Some(0), "{report}");
}

/// A fingerprint row refuses check and the audit, append, and write
/// maintenance modes that read the list.
///
/// # Panics
/// Panics only if the temporary fixture cannot be built or the CLI cannot run.
///
/// ´test:integration:retired-fingerprint-row-refuses-check-and-maintenance´
#[test]
fn retired_fingerprint_row_refuses_check_and_maintenance() {
    let root = imported_fixture(&exported_fixture());
    let path = root.path().join(".linter/lists.toml");
    let lists = fs::read_to_string(&path).expect("lists").replace(
        "allowances = []",
        &format!(
            "allowances = [{{ fingerprint = \"sha256:{}\", maximum = 1 }}]",
            "a".repeat(64)
        ),
    );
    fs::write(&path, lists).expect("fingerprint row");
    for args in [
        &["check"][..],
        &["burn", "--audit"],
        &["burn", "--append"],
        &["burn", "--write"],
    ] {
        let output = programme_command(root.path(), args);
        assert_eq!(output.status.code(), Some(1), "{output:?}");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(".linter/lists.toml"), "{message}");
        assert!(
            message.contains(
                "remove the listed rows, then run superloop-lint burn --audit for the named owner and policy and repair the reported findings"
            ),
            "{message}"
        );
    }
}

/// Replacing a register keeps its permission bits.
///
/// # Panics
/// Panics if the fixture or replacement fails or a mode changes.
/// ´test:integration:replacing-a-register-keeps-its-permission-bits´
#[cfg(unix)]
#[test]
fn replacing_a_register_keeps_its_permission_bits() {
    use std::os::unix::fs::PermissionsExt;
    let document = exported_fixture();
    let folder = tempfile::tempdir().expect("register folder");
    let path = folder.path().join("registry");
    for mode in [0o600, 0o640, 0o664] {
        std::fs::write(&path, "old").expect("seed");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).expect("mode");
        superloop_lint::write_export(&document, &path).expect("replace");
        assert_eq!(
            path.metadata().expect("register").permissions().mode() & 0o777,
            mode
        );
        assert_eq!(
            std::fs::read_to_string(&path).expect("read"),
            document.render()
        );
    }
}

/// A file size limit leaves the register intact and lets the formatter put back the original.
///
/// # Panics
/// Panics if the fixture fails or either command loses the original bytes.
/// ´test:integration:a-file-size-limit-keeps-the-original-bytes´
#[cfg(unix)]
#[test]
fn a_file_size_limit_keeps_the_original_bytes() {
    let root = tempfile::tempdir().expect("folder");
    let run_limited = |limit: &str, args: &[&str]| {
        Command::new("sh")
            .env_remove("RUST_LOG")
            .current_dir(root.path())
            .args([
                "-c",
                r#"trap "" XFSZ; ulimit -f "$1" || exit 2; shift; exec "$@""#,
                "limit",
                limit,
                env!("CARGO_BIN_EXE_superloop-lint"),
            ])
            .args(args)
            .output()
            .expect("limited writer")
    };
    write(
        root.path(),
        "adr/fixture.md",
        "## One · `sec:fixture:one`\n\n## Two · `sec:fixture:two`\n",
    );
    write(root.path(), "registry", "old");
    ensure_fixture_surface(root.path());
    track(root.path());
    let result = run_limited("0", &["export", "--owner", "PROJECTA", "--out", "registry"]);
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("The previous file is unchanged."));
    assert_eq!(
        fs::read(root.path().join("registry")).expect("register"),
        b"old"
    );
    assert!(
        !fs::read_dir(root.path())
            .expect("folder")
            .flatten()
            .any(|entry| entry
                .file_name()
                .to_string_lossy()
                .starts_with(".publication-staged-"))
    );
    // One unit of sh's file limit can be 512 or 1024 bytes. Measure it with
    // the same shell so only the formatted text crosses the limit.
    let probe = Command::new("sh")
        .current_dir(root.path())
        .args([
            "-c",
            r#"trap "" XFSZ; ulimit -f 1 || exit 2; printf "%01025d" 0 > probe"#,
        ])
        .output()
        .expect("measure shell file limit");
    // printf should fail at the limit, so judge the bytes it managed to write.
    let stderr = String::from_utf8_lossy(&probe.stderr);
    let size = fs::metadata(root.path().join("probe"))
        .unwrap_or_else(|error| panic!("cannot read probe size: {error}; sh: {stderr}"))
        .len();
    let rows = match size {
        512 => 42,
        1024 => 84,
        bytes => panic!("expected a 512 or 1024 byte limit, got {bytes} bytes; sh: {stderr}"),
    };
    let original = "## Hi\nText.\n".repeat(rows);
    write(root.path(), "note.md", &original);
    let result = run_limited("1", &["fmt", "note.md"]);
    assert_eq!(result.status.code(), Some(3));
    assert!(String::from_utf8_lossy(&result.stderr).contains("The original text was put back."));
    assert_eq!(
        fs::read_to_string(root.path().join("note.md")).expect("read"),
        original
    );
}

/// Export writes every fixture mint with its kind and head, and the import loader reads it back with the same relation.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:cli:an-export-round-trips-through-the-import-loader´
/// ´test:integration:an-export-round-trips-through-the-import-loader´
#[test]
fn an_export_round_trips_through_the_import_loader() {
    let document = exported_fixture();
    assert_eq!(document.labels.len(), 2);
    assert_eq!(document.labels[0].label, "sec:fixture:one");
    assert_eq!(document.labels[0].head, "One");
    assert_eq!(document.labels[0].kind, "sec");
    assert_eq!(document.labels[0].file, "adr/fixture.md");
    assert_eq!(document.labels[1].label, "sec:fixture:two");
    let root = imported_fixture(&document);
    let imported = configuration(root.path());
    let loaded = imported.snapshot().expect("imported snapshot");
    let imported = loaded
        .normalized_imports()
        .get("PROJECTA")
        .expect("imported owner");
    assert_eq!(imported.source_owner, document.source.owner);
    assert_eq!(imported.labels, document.labels);
}

fn prefixed_export_fixture() -> (tempfile::TempDir, superloop_lint::RegistryDocumentV2) {
    let root = tempfile::tempdir().expect("producer root");
    write(
        root.path(),
        "Cargo.toml",
        "[package]\nname = \"producer\"\nversion = \"0.1.0\"\n",
    );
    write(root.path(), "src/lib.rs", "// Producer source.\n");
    write(
        root.path(),
        "adr/concept.md",
        "## Concept · `sec:fixture:one`\n",
    );
    write(
        root.path(),
        "docs/design.md",
        "## Design · `sec:fixture:two`\n",
    );
    declare(
        root.path(),
        "export_prefix = \"POINT\"\nroot_owner = \"CONCEPT\"\nowners = [\"CONCEPT\", \"DESIGN\"]\npartitions = [{ name = \"root\", owner = \"CONCEPT\", pattern = '(%s\"Cargo.toml\" / %s\"src\" [ \"/\" *VCHAR ] / %s\"adr\" [ \"/\" *VCHAR ] / %s\".linter\" [ \"/\" *VCHAR ])' }, { name = \"design\", owner = \"DESIGN\", pattern = '%s\"docs\" [ \"/\" *VCHAR ]' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        "policies = [{ owner = \"CONCEPT\", policy = \"labels.mints-well-formed\" }, { owner = \"DESIGN\", policy = \"labels.mints-well-formed\" }]\n",
        "[CONCEPT.\"labels.mints-well-formed\"]\nallowances = []\n[DESIGN.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    track(root.path());
    let out = root.path().join("point.toml");
    let (status, report) = run(
        &["export", "--out", out.to_str().expect("output path")],
        root.path(),
    );
    assert_eq!(status, Some(0), "{report}");
    assert_eq!(
        report["owners"],
        serde_json::json!(["POINT-CONCEPT", "POINT-DESIGN"])
    );
    assert_eq!(report["export_prefix"], "POINT");
    assert_eq!(report["labels"], 2);
    let text = fs::read_to_string(out).expect("exported registry");
    let VersionedRegistryDocument::V2(document) =
        VersionedRegistryDocument::parse(&text).expect("version-two registry")
    else {
        panic!("expected version-two registry");
    };
    (root, document)
}

/// Bare prefixed export publishes the complete local roster, including owners with no labels, and selection writes a singleton version-two registry.
///
/// A producer exports both local owners in one registry; selection retains a singleton.
///
/// # Panics
/// Panics only if the fixture cannot be built or an export is refused or malformed.
///
/// ´claim:cli:prefixed-export-publishes-all-and-selected-local-owners´
/// ´test:integration:prefixed-export-publishes-all-and-selected-local-owners´
#[test]
fn prefixed_export_publishes_all_and_selected_local_owners() {
    let (root, document) = prefixed_export_fixture();
    assert_eq!(document.source.owners, ["CONCEPT", "DESIGN"]);
    assert_eq!(document.labels[0].owner, "CONCEPT");
    assert_eq!(document.labels[1].owner, "DESIGN");
    let out = root.path().join("selected.toml");
    let (status, report) = run(
        &[
            "export",
            "--owner",
            "DESIGN",
            "--out",
            out.to_str().expect("output path"),
        ],
        root.path(),
    );
    assert_eq!(status, Some(0), "{report}");
    assert_eq!(report["owners"], serde_json::json!(["POINT-DESIGN"]));
    assert!(report.get("owner").is_none());
    let text = fs::read_to_string(out).expect("selected registry");
    let VersionedRegistryDocument::V2(selected) =
        VersionedRegistryDocument::parse(&text).expect("selected registry")
    else {
        panic!("expected version-two selection");
    };
    assert_eq!(selected.source.owners, ["DESIGN"]);
    let owners_path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&owners_path)
        .expect("owner declaration")
        .replace(
            "\"CONCEPT\", \"DESIGN\"]",
            "\"CONCEPT\", \"DESIGN\", \"EMPTY\"]",
        );
    fs::write(owners_path, owners).expect("empty owner declaration");
    let out = root.path().join("with-empty.toml");
    let (status, report) = run(
        &["export", "--out", out.to_str().expect("output path")],
        root.path(),
    );
    assert_eq!(status, Some(0), "{report}");
    let VersionedRegistryDocument::V2(with_empty) =
        VersionedRegistryDocument::parse(&fs::read_to_string(out).expect("registry"))
            .expect("registry")
    else {
        panic!("expected version two");
    };
    assert_eq!(with_empty.source.owners, ["CONCEPT", "DESIGN", "EMPTY"]);
    assert!(!with_empty.labels.iter().any(|row| row.owner == "EMPTY"));
}

/// A consumer imports one registry with a prefix override and rename and resolves segmented bracketed and data citations with reach per effective owner.
///
/// A consumer resolves both aliases from one registry with direct reach per alias.
///
/// # Panics
/// Panics only if either fixture cannot be built or the imported citations fail
/// to resolve through their registered effective owners.
///
/// ´claim:cli:prefixed-registry-import-resolves-renamed-and-overridden-citations´
/// ´test:integration:prefixed-registry-import-resolves-renamed-and-overridden-citations´
#[test]
fn prefixed_registry_import_resolves_renamed_and_overridden_citations() {
    let (_, document) = prefixed_export_fixture();
    let root = imported_fixture(&exported_fixture());
    let owner_path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&owner_path).expect("owner declaration");
    let owners = owners
        .replace("\"PROJECTA\"]", "\"DOCS\", \"ALT-DESIGN\"]")
        .replace(
            "registry = \".linter/imports/project-a.toml\", renames = { PROJECTA = \"PROJECTA\" }",
            "registry = \".linter/imports/project-a.toml\", prefix = \"ALT\", renames = { CONCEPT = \"DOCS\" }",
        )
        .replace(
            "{ owner = \"DEMO\", target = \"PROJECTA\" }",
            "{ owner = \"DEMO\", target = \"DOCS\" }, { owner = \"DEMO\", target = \"ALT-DESIGN\" }",
        );
    fs::write(owner_path, owners).expect("consumer declaration");
    write(
        root.path(),
        ".linter/imports/project-a.toml",
        &document.render(),
    );
    write(
        root.path(),
        "packages/demo/docs/note.md",
        "## Note · `sec:demo:note`\n\nSee (`[DOCS-sec:fixture:one]`) and (`[ALT-DESIGN-sec:fixture:two]`).\n",
    );
    write(
        root.path(),
        "packages/demo/docs/edges.toml",
        "edges = [{ endpoint = 'ALT-DESIGN::sec:fixture:two' }]\n",
    );
    activate_citations(
        root.path(),
        "DEMO",
        &[
            "labels.data-citations",
            "labels.citations-local-resolve",
            "labels.citations-imported-resolve",
            "labels.mints-unique",
            "labels.citations-import-form",
        ],
        &[("ROOT", "owners.reach-conform")],
    );
    write(
        root.path(),
        ".linter/policy-data-citations.toml",
        "namespace = \"class.linter.policy.labels.data-citations\"\nversion = [1, 0, 0]\n[set.toml-citation]\nendpoints = { segments = [{ key = 'edges' }, { each = true }, { key = 'endpoint' }] }\n[owners.DEMO.toml-citation]\ninclude = [{ name = 'endpoints', toml-citation = 'endpoints', pattern = '%s\"packages/demo/docs/edges.toml\"' }]\n",
    );
    track(root.path());
    let loaded = configuration(root.path());
    let plan = ExecutionPlan::compile(root.path(), loaded).expect("consumer plan");
    assert_eq!(plan.snapshot().normalized_imports().len(), 2);
    let sites = superloop_lint::citation_targets(&plan).expect("complete sites");
    assert!(sites.iter().any(|site| site.target.owner.as_str() == "DOCS"
        && site.target.label.to_string() == "sec:fixture:one"));
    assert!(
        sites
            .iter()
            .any(|site| site.target.owner.as_str() == "ALT-DESIGN"
                && site.target.label.to_string() == "sec:fixture:two"
                && site.location.path() == std::path::Path::new("packages/demo/docs/note.md"))
    );
    assert!(
        sites
            .iter()
            .any(|site| site.target.owner.as_str() == "ALT-DESIGN"
                && site.target.label.to_string() == "sec:fixture:two"
                && site.location.path() == std::path::Path::new("packages/demo/docs/edges.toml"))
    );
    let owner_path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&owner_path)
        .expect("owner declaration")
        .replace(", { owner = \"DEMO\", target = \"ALT-DESIGN\" }", "");
    fs::write(owner_path, owners).expect("narrowed reach");
    let narrowed =
        ExecutionPlan::compile(root.path(), configuration(root.path())).expect("narrowed plan");
    let report = superloop_lint::check_with_plan(&narrowed);
    assert!(
        report
            .findings
            .iter()
            .any(|finding| matches!(&finding.finding, Finding::UnreachedImport { cited_owner, .. } if cited_owner == "ALT-DESIGN"))
    );
    assert!(!report.findings.iter().any(|finding| matches!(
        &finding.finding,
        Finding::UnreachedImport { cited_owner, .. } if cited_owner == "DOCS"
    )));
    check_missing_citation_data(root.path());
}

fn check_missing_citation_data(root: &Path) {
    write(
        root,
        "packages/demo/docs/note.md",
        "## Note · `sec:demo:note`\n\nSee (`sec:demo:missing`).\n",
    );
    let held = maintain_pair(root, "--append", "DEMO", "labels.citations-local-resolve");
    assert!(held.to_string().contains("unresolved_citation"), "{held}");
    verify_held_write(
        root,
        "packages/demo/docs/edges.toml",
        "DEMO",
        "labels.citations-local-resolve",
    );
    track(root);
    let incomplete = ExecutionPlan::compile(root, configuration(root)).expect("new plan");
    let (_, guard) = superloop_lint::verify_write_guard(incomplete.write_guard());
    assert!(
        guard.iter().any(|finding| matches!(
            finding,
            superloop_lint::Finding::DataCitationAbsentFile { .. }
        )),
        "{guard:?}"
    );
    for result in [
        superloop_lint::report_with_plan(&incomplete, None, 1).err(),
        superloop_lint::coverage_with_plan(&incomplete, 1).err(),
        superloop_lint::citation_sites_with_plan(&incomplete).err(),
        superloop_lint::citation_targets(&incomplete).err(),
    ] {
        let missing = result.expect("missing citation data");
        assert!(
            missing.iter().any(|finding| matches!(
                finding,
                superloop_lint::Finding::DataCitationAbsentFile { .. }
            )),
            "{missing:?}"
        );
    }
    let registry =
        superloop_lint::export_with_plan(&incomplete, "DEMO").expect("independent export");
    assert!(
        registry
            .labels
            .iter()
            .any(|entry| entry.label == "sec:demo:note")
    );
}

/// Bare unprefixed export, imported or unknown selections, and an invalid rename refuse without an output or partial plan.
///
///
/// # Panics
/// Panics only if the fixtures cannot be built or a refusal unexpectedly succeeds.
///
/// ´claim:cli:export-selection-and-import-alias-refusals-leave-no-partial-result´
/// ´test:integration:export-selection-and-import-alias-refusals-leave-no-partial-result´
#[test]
fn export_selection_and_import_alias_refusals_leave_no_partial_result() {
    let legacy = imported_fixture(&exported_fixture());
    let bare = legacy.path().join("bare.toml");
    let (status, _) = run(
        &["export", "--out", bare.to_str().expect("output path")],
        legacy.path(),
    );
    assert_eq!(status, Some(1));
    assert!(!bare.exists());
    let imported_out = legacy.path().join("imported.toml");
    let (status, _) = run(
        &[
            "export",
            "--owner",
            "PROJECTA",
            "--out",
            imported_out.to_str().expect("output path"),
        ],
        legacy.path(),
    );
    assert_eq!(status, Some(1));
    assert!(!imported_out.exists());
    let (producer, _) = prefixed_export_fixture();
    let unknown_out = producer.path().join("unknown.toml");
    let (status, _) = run(
        &[
            "export",
            "--owner",
            "ABSENT",
            "--out",
            unknown_out.to_str().expect("output path"),
        ],
        producer.path(),
    );
    assert_eq!(status, Some(1));
    assert!(!unknown_out.exists());

    let owners_path = legacy.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&owners_path)
        .expect("owner declaration")
        .replace(
            "registry = \".linter/imports/project-a.toml\", renames = { PROJECTA = \"PROJECTA\" }",
            "registry = \".linter/imports/project-a.toml\", renames = { UNKNOWN = \"DOCS\" }",
        );
    fs::write(owners_path, owners).expect("invalid rename");
    let loaded = configuration(legacy.path());
    assert!(loaded.snapshot().is_none());
    assert!(ExecutionPlan::compile(legacy.path(), loaded).is_err());
}

/// A code-formatted title exports its words and the published row is accepted
/// by the same registry reader used by an importing corpus.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:cli:exported-code-font-titles-round-trip-through-the-registry-reader´
/// ´test:integration:an-exported-code-font-title-round-trips´
#[test]
fn an_exported_code_font_title_round_trips() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/fixture.md",
        "# `Sample Guide` · `guide:demo:sample`\n",
    );
    ensure_fixture_surface(root.path());
    track(root.path());
    let out = root.path().join("registry.toml");
    let output = cli::linter()
        .args(["export", "--owner", "PROJECTA", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&out)
        .output()
        .expect("export fixture");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let document = RegistryDocument::parse(&fs::read_to_string(out).expect("read registry"))
        .expect("the reader accepts the exported row");
    assert_eq!(document.labels[0].head, "Sample Guide");
}

/// Export refuses a mint whose heading has no words and leaves its requested
/// output absent, naming the label, file, and invalid field.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, or executed.
///
/// ´claim:cli:export-refuses-a-headless-label-before-writing´
/// ´test:integration:export-refuses-a-head-with-no-words´
#[test]
fn export_refuses_a_head_with_no_words() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(root.path(), "adr/fixture.md", "# · `guide:demo:empty`\n");
    ensure_fixture_surface(root.path());
    track(root.path());
    let out = root.path().join("registry.toml");
    let output = cli::linter()
        .args(["export", "--owner", "PROJECTA", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&out)
        .output()
        .expect("export fixture");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    assert!(!out.exists());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("guide:demo:empty"), "{stderr}");
    assert!(stderr.contains("adr/fixture.md"), "{stderr}");
    assert!(stderr.contains("empty head"), "{stderr}");
}

/// Two exports of one immutable tree have identical bytes, including the source header.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or read.
///
/// ´claim:cli:an-export-is-byte-stable-over-one-tree´
/// ´test:integration:two-exports-over-one-tree-are-byte-identical´
#[test]
fn two_exports_over_one_tree_are_byte_identical() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/fixture.md",
        "## One · `sec:fixture:one`\n",
    );
    ensure_fixture_surface(root.path());
    track(root.path());
    let left = root.path().join("left.toml");
    let right = root.path().join("right.toml");
    for out in [&left, &right] {
        let result = cli::linter()
            .args(["export", "--owner", "PROJECTA", "--root"])
            .arg(root.path())
            .arg("--out")
            .arg(out)
            .output()
            .expect("export fixture");
        assert!(
            result.status.success(),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
    }
    assert_eq!(
        fs::read(left).expect("first bytes"),
        fs::read(right).expect("second bytes")
    );
}

/// An export whose owner is absent refuses as a command failure and writes no document.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, or executed.
///
/// ´claim:cli:an-export-refuses-an-unknown-owner´
/// ´test:integration:an-export-refuses-an-unknown-owner´
#[test]
fn an_export_refuses_an_unknown_owner() {
    let root = tempfile::tempdir().expect("temporary directory");
    ensure_fixture_surface(root.path());
    track(root.path());
    let out = root.path().join("unknown.toml");
    let result = cli::linter()
        .args(["export", "--owner", "UNSEEN", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&out)
        .output()
        .expect("run export");
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(result.stdout, b"");
    assert!(!out.exists());
    assert!(
        String::from_utf8_lossy(&result.stderr)
            .contains("UNSEEN: unavailable for export. Select a local owner")
    );
}

/// Export refuses a bad configuration before writing and reports an output failure by its path.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, or executed.
///
/// ´claim:cli:export-refuses-configuration-and-output-failures´
/// ´test:integration:export-refuses-bad-configuration-and-output-path´
#[test]
fn export_refuses_bad_configuration_and_output_path() {
    let root = tempfile::tempdir().expect("temporary directory");
    let out = root.path().join("labels.toml");
    let absent = cli::linter()
        .args(["export", "--owner", "PROJECTA", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&out)
        .output()
        .expect("run export");
    assert_eq!(absent.status.code(), Some(1));
    assert_eq!(absent.stdout, b"");
    assert!(!out.exists());
    assert!(String::from_utf8_lossy(&absent.stderr).contains("check --help"));

    ensure_fixture_surface(root.path());
    track(root.path());
    let unwritable = root.path().join("missing/labels.toml");
    let failed = cli::linter()
        .args(["export", "--owner", "PROJECTA", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&unwritable)
        .output()
        .expect("run export");
    assert_eq!(failed.status.code(), Some(1));
    assert_eq!(failed.stdout, b"");
    assert!(
        String::from_utf8_lossy(&failed.stderr)
            .contains("missing does not exist. Create it or correct the path.")
    );
}

/// Export build mode publishes its JSON report and touches its stamp after writing the registry.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:cli:export-build-mode-publishes-report-and-stamp´
/// ´test:integration:export-build-mode-publishes-report-and-stamp´
#[test]
fn export_build_mode_publishes_report_and_stamp() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/fixture.md",
        "## One · `sec:fixture:one`\n",
    );
    ensure_fixture_surface(root.path());
    track(root.path());
    let out = root.path().join("labels.toml");
    let report = root.path().join("report.json");
    let stamp = root.path().join("stamp");
    let result = cli::linter()
        .args(["export", "--owner", "PROJECTA", "--root"])
        .arg(root.path())
        .arg("--out")
        .arg(&out)
        .arg("--write-report")
        .arg(&report)
        .arg("--write-stamp")
        .arg(&stamp)
        .output()
        .expect("run export");
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert_eq!(result.stdout, b"");
    assert!(out.exists());
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&fs::read(report).expect("report bytes"))
            .expect("JSON report")["labels"],
        1
    );
    assert_eq!(fs::read(stamp).expect("stamp bytes"), b"");
}

/// A package's bracketed citation reaches a mint published by another repository when its may-cite row declares the edge.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:check:an-imported-registry-resolves-a-bracketed-citation´
/// ´test:integration:an-imported-citation-resolves-through-a-registry´
#[test]
fn an_imported_citation_resolves_through_a_registry() {
    let root = imported_fixture(&exported_fixture());
    let plan = plan(root.path());
    let (sources, _findings) = plan.labels().read(root.path());
    let analysis = analyze(plan.labels().adoption(), &sources, &CodeSurface::default());
    assert!(!codes(analysis.findings()).contains(&"unresolved_citation"));
    assert_eq!(analysis.citations_resolved(), 1);
    assert_eq!(analysis.mints(), 1);
    assert_eq!(analysis.code_mints(), 0);
    let (_counts, layers) = verify_layers(
        plan.workspace(),
        plan.labels().adoption(),
        &analysis,
        plan.snapshot().may_cite(),
    );
    assert!(!codes(&layers).contains(&"unreached_import"));

    let path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&path).expect("owner declaration");
    fs::write(
        path,
        owners.replace(
            "may_cite = [{ owner = \"DEMO\", target = \"PROJECTA\" }]",
            "may_cite = []",
        ),
    )
    .expect("remove reach");
    let changed_plan = crate::plan(root.path());
    let (sources, _findings) = changed_plan.labels().read(root.path());
    let analysis = analyze(
        changed_plan.labels().adoption(),
        &sources,
        &CodeSurface::default(),
    );
    let (_counts, layers) = verify_layers(
        changed_plan.workspace(),
        changed_plan.labels().adoption(),
        &analysis,
        changed_plan.snapshot().may_cite(),
    );
    assert!(codes(&layers).contains(&"unreached_import"));
}

/// Removing an imported label leaves its citation as the ordinary unresolved citation failure.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:check:a-retired-imported-label-fails-resolution´
/// ´test:integration:a-retired-imported-label-is-unresolved´
#[test]
fn a_retired_imported_label_is_unresolved() {
    let mut document = exported_fixture();
    document.labels.retain(|row| row.label != "sec:fixture:one");
    let root = imported_fixture(&document);
    let plan = plan(root.path());
    let (sources, _findings) = plan.labels().read(root.path());
    let analysis = analyze(plan.labels().adoption(), &sources, &CodeSurface::default());
    assert!(codes(analysis.findings()).contains(&"unresolved_citation"));
}

/// A used kind with disjoint environment names refuses an imported registry.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:snapshot:an-import-with-different-kinds-is-refused´
/// ´test:integration:an-import-with-different-kinds-is-refused´
#[test]
fn an_import_with_different_kinds_is_refused() {
    let mut document = exported_fixture();
    let kind = document.labels[0].kind.clone();
    for row in document
        .kinds
        .environments
        .iter_mut()
        .chain(&mut document.kinds.extensions)
    {
        if row.kind == kind {
            row.environment = "foreign-environment".to_owned();
        }
    }
    let root = imported_fixture(&document);
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert!(
        refusals
            .iter()
            .any(|line| line.contains(&format!("kind {kind}"))
                && line.contains("foreign-environment")
                && line.contains("project-a.toml"))
    );
    let kind_refusal = configuration(root.path())
        .refusals()
        .iter()
        .find(|refusal| refusal.to_string().contains(&format!("kind {kind}")))
        .expect("kind refusal")
        .clone();
    assert_eq!(
        kind_refusal.file().as_deref(),
        Some(".linter/environments.toml")
    );
    assert!(kind_refusal.to_string().contains("extensions row"));
}

/// Each disjoint used kind has its own refusal so its importer can repair it.
///
/// # Panics
/// Panics only if the temporary registry fixture cannot be exported or loaded.
/// ´test:integration:an-import-reports-all-disjoint-used-kinds´
#[test]
fn an_import_reports_all_disjoint_used_kinds() {
    let mut document = exported_fixture();
    document.labels[1].label = "claim:fixture:two".to_owned();
    document.labels[1].kind = "claim".to_owned();
    for row in document
        .kinds
        .environments
        .iter_mut()
        .chain(&mut document.kinds.extensions)
    {
        if row.kind == "sec" || row.kind == "claim" {
            row.environment = format!("foreign-{}", row.kind);
        }
    }
    let root = imported_fixture(&document);
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        refusals.contains("kind sec") && refusals.contains("kind claim"),
        "{refusals}"
    );
    assert_eq!(
        refusals.matches(".linter/environments.toml:").count(),
        2,
        "{refusals}"
    );
}

/// An unrelated reservation difference leaves a valid imported citation available.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
/// ´test:integration:an-import-with-an-unrelated-reservation-resolves´
#[test]
fn an_import_with_an_unrelated_reservation_resolves() {
    let mut document = exported_fixture();
    document.kinds.reserved.push("alien".to_owned());
    let mut extra = document.kinds.environments[0].clone();
    extra.kind = document.labels[0].kind.clone();
    extra.environment = "additional-environment".to_owned();
    document.kinds.environments.push(extra);
    for row in document
        .kinds
        .environments
        .iter_mut()
        .chain(&mut document.kinds.extensions)
    {
        if row.kind == "claim" {
            row.environment = "foreign-unused".to_owned();
        }
    }
    let root = imported_fixture(&document);
    let plan = plan(root.path());
    let (sources, _) = plan.labels().read(root.path());
    let analysis = analyze(plan.labels().adoption(), &sources, &CodeSurface::default());
    assert_eq!(analysis.citations_resolved(), 1);
}

/// A kind declared on only one side does not prevent an otherwise valid imported citation.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, or parsed.
/// ´test:integration:one-sided-imported-kind-still-resolves´
#[test]
fn one_sided_imported_kind_still_resolves() {
    let mut document = exported_fixture();
    let kind = document.labels[0].kind.clone();
    document.kinds.environments.retain(|row| row.kind != kind);
    document.kinds.extensions.retain(|row| row.kind != kind);
    let root = imported_fixture(&document);
    assert_eq!(configuration(root.path()).refusals(), []);
    let plan = plan(root.path());
    let (sources, _) = plan.labels().read(root.path());
    let analysis = analyze(plan.labels().adoption(), &sources, &CodeSurface::default());
    assert_eq!(analysis.citations_resolved(), 1);

    let document = exported_fixture();
    let kind = document.labels[0].kind.clone();
    let root = imported_fixture(&document);
    let path = root.path().join(".linter/environments.toml");
    let text = fs::read_to_string(&path).expect("local environments");
    let without_kind = text
        .lines()
        .filter(|line| !line.contains(&format!("kind = \"{kind}\"")))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(&path, without_kind).expect("local kind absent");
    assert_eq!(configuration(root.path()).refusals(), []);
}

/// Extension-only names for a used kind still refuse when they share no local environment.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, or parsed.
/// ´test:integration:disjoint-extension-only-imported-kind-refuses´
#[test]
fn disjoint_extension_only_imported_kind_refuses() {
    let mut document = exported_fixture();
    let kind = document.labels[0].kind.clone();
    let mut moved = document
        .kinds
        .environments
        .iter()
        .find(|row| row.kind == kind)
        .expect("used kind row")
        .clone();
    moved.environment = "foreign-extension".to_owned();
    document.kinds.environments.retain(|row| row.kind != kind);
    document.kinds.extensions.retain(|row| row.kind != kind);
    document.kinds.extensions.push(moved);
    let root = imported_fixture(&document);
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n");
    assert!(refusals.contains("foreign-extension"), "{refusals}");
}

/// An imported alias cannot claim a local package name with absent or empty-prefix naming.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, or parsed.
/// ´test:integration:imported-alias-cannot-hide-a-local-package-without-naming´
#[test]
fn imported_alias_cannot_hide_a_local_package_without_naming() {
    let root = imported_fixture(&exported_fixture());
    let path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&path).expect("owners");
    let owners = owners
        .replace("\"PROJECTA\"]", "\"PROJECTA\", \"EXAMPLEDEMO\"]")
        .replace("PROJECTA = \"PROJECTA\"", "PROJECTA = \"EXAMPLEDEMO\"");
    fs::write(path, owners).expect("change import alias");
    let error = ExecutionPlan::compile(root.path(), configuration(root.path()))
        .expect_err("local package collision");
    assert!(
        matches!(error, superloop_lint::PlanError::Configuration(ref refusals)
        if matches!(refusals.as_slice(), [superloop_lint::Refusal::ImportedPackage { owner, package, without_naming: true }]
            if owner == "EXAMPLEDEMO" && package == "example-demo")),
        "{error:?}"
    );
    write(
        root.path(),
        ".linter/policy-owner-names.toml",
        "namespace = \"class.linter.policy.owner.names\"\nversion = [1, 0, 0]\n[set.name-prefix-ignore]\nentry = \"\"\n",
    );
    let error = ExecutionPlan::compile(root.path(), configuration(root.path()))
        .expect_err("empty-prefix collision");
    assert!(
        matches!(error, superloop_lint::PlanError::Configuration(ref refusals)
        if matches!(refusals.as_slice(), [superloop_lint::Refusal::ImportedPackage { owner, package, .. }]
            if owner == "EXAMPLEDEMO" && package == "example-demo")),
        "{error:?}"
    );
}

/// Format namespaces admit corpus-owned core envelopes, preserve the declared
/// burn surface, and refuse foreign lists, policy instances and registries with
/// both the offending namespace and the expected identity before checking.
///
/// # Panics
///
/// Panics only if the temporary fixture cannot be created, written, tracked,
/// executed or parsed, or if the binary violates the namespace contract.
///
/// ´claim:snapshot:format-namespaces-refuse-foreign-identities-before-checking´
/// ´test:integration:format-namespaces-refuse-foreign-identities-before-checking´
#[test]
fn format_namespaces_refuse_foreign_identities_before_checking() {
    let root = tempfile::tempdir().expect("temporary namespace fixture");
    let check = |root: &Path| {
        cli::linter()
            .env("RUST_LOG", "error")
            .args(["check", "--root"])
            .arg(root)
            .output()
            .expect("run the namespace check")
    };
    declare(
        root.path(),
        "root_owner = \"EXAMPLE\"\nowners = [\"EXAMPLE\"]\npartitions = [{ name = \"all\", owner = \"EXAMPLE\", pattern = '*VCHAR' }]\nmay_cite = []\n",
        "environments = []\n",
        &labels::syntax_only(
            &["EXAMPLE"],
            r#"{ owner = "EXAMPLE", policy = "legacy.section-references" }"#,
        ),
        "[EXAMPLE.\"legacy.section-references\"]\npath_counts = []\n[EXAMPLE.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    let policy = ".linter/policy-legacy-section-references.toml";
    write(
        root.path(),
        policy,
        "namespace = \"class.linter.policy.legacy.section-references\"\nversion = [1, 0, 0]\n\n[owners.EXAMPLE]\nprose = '%s\"note.md\"'\n",
    );
    write(root.path(), "note.md", "See § 12.3 for details.\n");
    track(root.path());
    for kind in ["owners", "environments", "policies", "shape"] {
        let text = fs::read_to_string(root.path().join(format!(".linter/{kind}.toml")))
            .expect("corpus-owned envelope");
        assert!(text.contains(&format!("namespace = \"org.example.linter.{kind}\"")));
    }
    let output = check(root.path());
    assert_eq!(output.status.code(), Some(3));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("burn report");
    assert_eq!(report["burn"]["files_scanned"], 1);
    assert_eq!(report["burn"]["occurrences"], 1);
    assert_eq!(report["findings"][0]["code"], "burn_list_growth");
    assert_eq!(
        report["configuration"]["activations"]
            .as_array()
            .expect("activation rows")
            .iter()
            .find(|row| row["policy"] == "legacy.section-references")
            .expect("burn activation")["surface_paths"],
        1
    );
    write(root.path(), "note.md", "No section reference remains.\n");
    assert!(check(root.path()).status.success());

    for (file, expected) in [
        (
            ".linter/lists.toml",
            "unknown lists namespace: org.example.linter.lists; expected class.linter.lists",
        ),
        (
            policy,
            "unknown policy namespace: org.example.linter.policy.legacy.section-references; expected prefix class.linter.policy.",
        ),
    ] {
        let original = fs::read_to_string(root.path().join(file)).expect("format envelope");
        write(
            root.path(),
            file,
            &original.replace("class.linter", "org.example.linter"),
        );
        let refused = check(root.path());
        assert_eq!(refused.status.code(), Some(1));
        assert_eq!(refused.stdout.as_slice(), b"");
        let message = String::from_utf8_lossy(&refused.stderr);
        assert!(
            message.contains(&format!("{file}: {expected}")),
            "{message}"
        );
        assert_named_refusal(&message, &format!("{file}: {expected}"));
        write(root.path(), file, &original);
    }

    let mut registry = exported_fixture();
    registry.namespace = "org.example.linter.labels".to_owned();
    let imported = imported_fixture(&registry);
    let refused = check(imported.path());
    assert_eq!(refused.status.code(), Some(1));
    assert_eq!(refused.stdout.as_slice(), b"");
    let message = String::from_utf8_lossy(&refused.stderr);
    assert!(
        message.contains(
            "unknown registry namespace: org.example.linter.labels; expected class.linter.labels"
        ),
        "{message}"
    );
}

fn assert_named_refusal(message: &str, expected: &str) {
    let records: Vec<serde_json::Value> = message
        .lines()
        .map(|line| serde_json::from_str(line).expect("JSON diagnostic"))
        .collect();
    assert_eq!(records[0]["fields"]["message"], expected);
    assert_eq!(
        records[0]["fields"]["refusal"],
        records[0]["fields"]["message"]
    );
    assert_eq!(
        records[0]["fields"]["kind"],
        "the declared configuration is not a snapshot"
    );
}

/// The import loader names an unknown namespace and its expected identity, and
/// distinguishes an unknown major version from a namespace refusal.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:snapshot:an-unknown-registry-schema-is-refused-by-name´
/// ´test:integration:unknown-registry-namespace-and-major-are-refused´
#[test]
fn unknown_registry_namespace_and_major_are_refused() {
    let mut document = exported_fixture();
    document.namespace = "org.example.linter.labels".to_owned();
    let root = imported_fixture(&document);
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert!(refusals.iter().any(|line| line.contains(
        "unknown registry namespace: org.example.linter.labels; expected class.linter.labels"
    )));

    document.namespace = "class.linter.labels".to_owned();
    document.version[0] = 3;
    write(
        root.path(),
        ".linter/imports/project-a.toml",
        &document.render(),
    );
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert!(
        refusals
            .iter()
            .any(|line| line.contains("unknown registry major version"))
    );
}

/// A malformed published document refuses the importing snapshot by the registry's path.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:snapshot:a-malformed-imported-registry-is-refused´
/// ´test:integration:a-malformed-imported-registry-is-refused´
#[test]
fn a_malformed_imported_registry_is_refused() {
    let root = imported_fixture(&exported_fixture());
    write(
        root.path(),
        ".linter/imports/project-a.toml",
        "labels = [broken\n",
    );
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert!(
        refusals
            .iter()
            .any(|line| line.contains("malformed registry"))
    );
}

/// An imported owner cannot also claim any partition of the importing tree.
///
/// # Panics
/// Panics only if the temporary fixture cannot be created, written, tracked, executed, or parsed.
///
/// ´claim:snapshot:an-imported-owner-cannot-take-a-partition´
/// ´test:integration:an-imported-owner-with-a-partition-is-refused´
#[test]
fn an_imported_owner_with_a_partition_is_refused() {
    let root = imported_fixture(&exported_fixture());
    let path = root.path().join(".linter/owners.toml");
    let owners = fs::read_to_string(&path).expect("owner declaration");
    let owners = owners.replace(
        "partitions = [",
        "partitions = [{ name = \"imported\", owner = \"PROJECTA\", pattern = '%s\"external\"' },",
    );
    fs::write(path, owners).expect("write owner declaration");
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>();
    assert!(refusals.iter().any(|line| {
        line.contains(
            "source owner PROJECTA, effective owner PROJECTA claims a local partition row",
        )
    }));
}

fn index_adoption(
    packages: &[Package],
    names: Option<&OwnerNames>,
    assemblies: &[Assembly],
) -> Adoption {
    build_index_adoption(
        packages,
        names,
        assemblies,
        fixture_kind_registry(),
        "index",
    )
}

fn codes(findings: &[Finding]) -> Vec<&'static str> {
    findings.iter().map(Finding::code).collect()
}

fn plan(root: &Path) -> ExecutionPlan {
    ensure_fixture_surface(root);

    ExecutionPlan::compile(root, configuration(root)).expect("fixture configuration")
}

/// Every covered asset seeds exactly one derived mint, so the count of derived
/// mints is the count of covered assets and neither an asset nor a mint is lost
/// between the census and the analysis. The relation is one-to-one rather than
/// merely bounded, so a collision that folded two assets into one label would
/// show as a shortfall here.
///
/// ´claim:check:every-covered-asset-seeds-exactly-one-derived-mint´
/// ´test:integration:every-covered-asset-of-a-fixture-seeds-one-derived-mint´
#[test]
fn every_covered_asset_of_a_fixture_seeds_one_derived_mint() {
    let root = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(root.path());
    track(root.path());

    let plan = plan(root.path());
    let packages = plan.workspace().packages().to_vec();
    let (census, _census_findings) = take_census(root.path(), plan.profiles().sources());
    let (profile, assets, _profile_findings) = analyze_profile(&packages, &census);

    let analysis = analyze(
        &index_adoption(
            &packages,
            Some(&superloop_lint::OwnerNames::new(
                "example-",
                [superloop_lint::UnbuiltMember::new(
                    "example-project-c",
                    "packages/project-c",
                )],
            )),
            &[],
        ),
        &[],
        &CodeSurface::default().with_tests(&assets),
    );

    assert!(
        profile.covered > 0,
        "the fixture carries covered assets to seed from"
    );
    assert_eq!(
        profile.collision_groups, 0,
        "and no two of them derive one label"
    );
    assert_eq!(
        analysis.derived_mints(),
        profile.covered,
        "every covered asset seeds exactly one mint, since the profile reports no collision"
    );
}

/// Against a census taken from an invented workspace, all four ways of naming a
/// test behave as the calculus says: a citation of a live test resolves, a
/// citation of a name nobody wrote fails, a document of another owner reaches it
/// by importing with the owner's prefix, and writing the label bare mints
/// nothing.
///
/// ´claim:check:citing-a-live-test-resolves-and-citing-a-dead-one-does-not´
/// ´test:integration:a-document-citing-a-live-test-resolves-and-a-dead-one-does-not´
#[test]
fn a_document_citing_a_live_test_resolves_and_a_dead_one_does_not() {
    let root = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(root.path());
    track(root.path());

    let plan = plan(root.path());
    let packages = plan.workspace().packages().to_vec();
    let adoption = index_adoption(
        &packages,
        Some(&superloop_lint::OwnerNames::new(
            "example-",
            [superloop_lint::UnbuiltMember::new(
                "example-project-c",
                "packages/project-c",
            )],
        )),
        &[],
    );
    let (census, _census_findings) = take_census(root.path(), plan.profiles().sources());
    let (_profile, assets, _profile_findings) = analyze_profile(&packages, &census);

    let witness = assets
        .iter()
        .find(|asset| asset.test().package() == "example-demo")
        .expect("the demo member carries a covered test");
    let label = witness.label().to_string();

    let cited = Source::new(
        "packages/demo/docs/note.md",
        format!("## Head · `sec:demo:note`\n\nThe witness is (`{label}`).\n"),
    );
    let resolved = analyze(
        &adoption,
        &[cited],
        &CodeSurface::default().with_tests(&assets),
    );

    assert_eq!(codes(resolved.findings()), Vec::<&str>::new());
    assert_eq!(
        resolved.citations_resolved(),
        1,
        "the citation is counted as resolved"
    );

    let dead = Source::new(
        "packages/demo/docs/note.md",
        "## Head · `sec:demo:note`\n\nThe witness is (`test:integration:a-test-nobody-ever-wrote`).\n",
    );
    let refused = analyze(
        &adoption,
        &[dead],
        &CodeSurface::default().with_tests(&assets),
    );

    assert_eq!(
        codes(refused.findings()),
        ["unresolved_citation"],
        "a name the census does not carry fails, naming the label and its place"
    );

    let imported = Source::new(
        "adr/001-fixture.md",
        format!("## Head · `sec:fixture:record`\n\nThe witness is (`[DEMO-{label}]`).\n"),
    );
    let reached = analyze(
        &adoption,
        &[imported],
        &CodeSurface::default().with_tests(&assets),
    );

    assert_eq!(codes(reached.findings()), Vec::<&str>::new());
    assert_eq!(
        reached.citations_resolved(),
        1,
        "and a document of the other owner reaches it"
    );

    let authored = Source::new(
        "packages/demo/docs/note.md",
        format!("## Head · `{label}`\n"),
    );
    let unwarranted = analyze(
        &adoption,
        &[authored],
        &CodeSurface::default().with_tests(&assets),
    );

    assert_eq!(
        codes(unwarranted.findings()),
        ["unwarranted_reserved_kind"],
        "while writing the label bare is still no way to mint one"
    );
}

/// A citation crossing an ownership boundary must say so: written bare it fails,
/// and the failure names the owner that minted the label and spells out the
/// imported form to write instead — delimiters included, since a rendering
/// without them is the one form the grammar reads as nothing. Written that way
/// it resolves. The reader is handed the repair rather than the rule.
///
/// ´claim:check:a-citation-crossing-an-ownership-boundary-must-be-imported´
/// ´test:integration:a-cross-owner-citation-without-brackets-fails´
#[test]
fn a_cross_owner_citation_without_brackets_fails() {
    let packages = [
        Package::new("example-project-a", ""),
        Package::new("example-project-b", "packages/project-b"),
    ];
    let adoption = index_adoption(
        &packages,
        Some(&superloop_lint::OwnerNames::new(
            "example-",
            [superloop_lint::UnbuiltMember::new(
                "example-project-c",
                "packages/project-c",
            )],
        )),
        &[],
    );

    let record = Source::new(
        "adr/014-label-calculus.md",
        "## Syntax · `sec:labels:syntax`\n",
    );
    let bare = Source::new(
        "packages/project-b/docs/note.md",
        "## Note · `sec:projectb:note`\n\nCites (`sec:labels:syntax`) across the boundary.\n",
    );
    let imported = Source::new(
        "packages/project-b/docs/note.md",
        "## Note · `sec:projectb:note`\n\nCites (`[PROJECTA-sec:labels:syntax]`) across the boundary.\n",
    );

    let refused = analyze(&adoption, &[record.clone(), bare], &CodeSurface::default());

    let [
        Finding::UnresolvedCitationWantingImport {
            minting_owner,
            suggestion,
            ..
        },
    ] = refused.findings()
    else {
        panic!(
            "expected the bracket-free crossing to fail, got {:?}",
            refused.findings()
        );
    };

    assert_eq!(minting_owner, "index");
    assert_eq!(suggestion, "(`[PROJECTA-sec:labels:syntax]`)");

    let accepted = analyze(&adoption, &[record, imported], &CodeSurface::default());

    assert_eq!(codes(accepted.findings()), Vec::<&str>::new());
    assert_eq!(accepted.citations_resolved(), 1);
    assert_binary_import_hints();
}

fn import_hint_fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("hint fixture");
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\"crates/units\", \"crates/reader\"]\n",
    );
    write(
        root.path(),
        "crates/units/Cargo.toml",
        "[package]\nname = \"quantity\"\n",
    );
    write(
        root.path(),
        "crates/reader/Cargo.toml",
        "[package]\nname = \"consumer\"\n",
    );
    write(
        root.path(),
        "crates/units/README.md",
        "## Measure · `sec:units:measure-conversion`\n",
    );
    write(
        root.path(),
        "README.md",
        "(`sec:units:measure-conversion`)\n",
    );
    let mut policies = String::from("policies = [");
    let mut lists = String::new();
    for owner in ["PROJECTA", "UNITS", "READER"] {
        for policy in [
            "labels.mints-well-formed",
            "labels.mints-unique",
            "labels.citations-local-resolve",
            "labels.citations-import-form",
            "labels.citations-imported-resolve",
        ] {
            write!(policies, "{{ owner = {owner:?}, policy = {policy:?} }},").expect("policy");
            writeln!(lists, "[{owner}.{policy:?}]\nallowances = []").expect("list");
        }
    }
    policies.push_str(r#"]
omitted_label_checks = [{ owners = ["PROJECTA", "UNITS", "READER"], policies = ["labels.mints-kind-conform", "labels.citations-layer-conform", "labels.generated-regions-conform"] }]
"#);
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"UNITS\", \"READER\"]\npartitions = [{ name = \"root\", owner = \"PROJECTA\", pattern = '(%s\"README.md\" / %s\"Cargo.toml\" / %s\".linter\" [ \"/\" *VCHAR ])' }, { name = \"units\", owner = \"UNITS\", pattern = '%s\"crates/units\" [ \"/\" *VCHAR ]' }, { name = \"reader\", owner = \"READER\", pattern = '%s\"crates/reader\" [ \"/\" *VCHAR ]' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &policies,
        &lists,
    );
    track(root.path());
    root
}

fn assert_wrong_test_citation() {
    let root = import_hint_fixture();
    let test_path = "crates/units/src/lib.rs";
    let prose = "crates/units/README.md";
    let written = "test:unit:unrelated-spelling";
    let citation = format!("(`{written}`)");
    let test = format!(
        "/// A statement.\n/// \u{b4}{written}\u{b4}\n#[test]\nfn measures_exactly() {{}}\n"
    );
    write(root.path(), test_path, &test);
    write(root.path(), prose, &citation);
    track(root.path());
    write(root.path(), "README.md", "Root prose.\n");
    let (_, inactive) = run(&["check"], root.path());
    let miss = |report: &serde_json::Value| {
        report["findings"]
            .as_array()
            .expect("rows")
            .iter()
            .find(|row| {
                row["code"] == "unresolved_citation"
                    && row["message"]
                        .as_str()
                        .is_some_and(|text| text.contains("unrelated-spelling"))
            })
            .cloned()
            .expect("addressed miss")
    };
    let row = miss(&inactive);
    assert!(row["message"].as_str().is_some_and(
        |text| text.contains("measures_exactly") && text.contains("crates/units/src/lib.rs:2")
    ));
    assert!(
        row["repair"]["text"]
            .as_str()
            .is_some_and(|text| text.contains("(`test:unit:measures-exactly`)"))
    );
    let (_, graph) = run(&["report"], root.path());
    assert_eq!(
        miss(&serde_json::json!({"findings":graph["dangling"]})),
        row
    );
    write(
        root.path(),
        test_path,
        &format!(
            "{test}\n{}",
            test.replace("measures_exactly", "measures_twice")
        ),
    );
    let (_, ambiguous) = run(&["check"], root.path());
    assert!(
        miss(&ambiguous)["message"].as_str().is_some_and(
            |text| text.contains("Several tests") && !text.contains("measures-exactly")
        )
    );
    write(root.path(), test_path, &test);
    write(root.path(), prose, "Units.\n");
    write(
        root.path(),
        "crates/reader/README.md",
        &format!("(`[UNITS-{written}]`)"),
    );
    write(
        root.path(),
        "crates/reader/Cargo.toml",
        "[package]\nname = \"consumer\"\n[dependencies]\nquantity = { path = \"../units\" }\n",
    );
    track(root.path());
    let (_, qualified) = run(&["check"], root.path());
    assert!(
        miss(&qualified)["repair"]["text"]
            .as_str()
            .is_some_and(|text| text.contains("(`[UNITS-test:unit:measures-exactly]`)"))
    );
    write(root.path(), prose, "(`test:unit:measures-exactly`)\n");
    write(
        root.path(),
        "crates/reader/README.md",
        "(`[UNITS-test:unit:measures-exactly]`)\n",
    );
    let (_, fixed) = run(&["check"], root.path());
    assert!(
        fixed["findings"]
            .as_array()
            .expect("check")
            .iter()
            .all(|finding| finding["code"] != "unresolved_citation"),
        "{fixed}"
    );
}

fn assert_binary_import_hints() {
    assert_wrong_test_citation();
    let root = import_hint_fixture();
    let (code, report) = run(&["check"], root.path());
    assert_eq!(code, Some(3), "{report}");
    let finding = &report["findings"][0];
    assert_eq!(finding["code"], "unresolved_citation_blocked_import");
    assert!(finding["message"].as_str().is_some_and(|message| message.starts_with(
        "README.md:1:2: PROJECTA cannot cite sec:units:measure-conversion in UNITS. Root prose cannot import a member owner's private premise"
    ) && !message.contains("burn --append")));
    let (_, graph) = run(&["report"], root.path());
    assert!(finding["message"].as_str().is_some_and(|message| {
        message.starts_with(
            graph["dangling"][0]["message"]
                .as_str()
                .expect("graph message"),
        )
    }));
    let owners = fs::read_to_string(root.path().join(".linter/owners.toml")).expect("owners");
    write(
        root.path(),
        ".linter/owners.toml",
        &owners.replace(
            "may_cite = []",
            "may_cite = [{ owner = \"PROJECTA\", target = \"UNITS\" }]",
        ),
    );
    let (_, root_reach) = run(&["check"], root.path());
    assert!(root_reach["findings"][0]["message"].as_str().is_some_and(|message| message.starts_with(
        "README.md:1:2: PROJECTA cannot cite sec:units:measure-conversion in UNITS. Root prose cannot import a member owner's private premise"
    ) && !message.contains("burn --append")));
    write(root.path(), ".linter/owners.toml", &owners);
    write(root.path(), "README.md", "Root policy.\n");
    write(
        root.path(),
        "crates/reader/README.md",
        "(`sec:units:measure-conversion`)\n",
    );
    track(root.path());
    let (_, unreachable) = run(&["check"], root.path());
    assert_eq!(
        unreachable["findings"][0]["code"],
        "unresolved_citation_blocked_import"
    );
    assert!(unreachable["findings"][0]["message"].as_str().is_some_and(|message| message.starts_with(
        "crates/reader/README.md:1:2: READER cannot cite sec:units:measure-conversion in UNITS. The citing owner does not reach the minting owner"
    ) && !message.contains("burn --append")));
    write(
        root.path(),
        "crates/reader/Cargo.toml",
        "[package]\nname = \"consumer\"\n[dependencies]\nquantity = { path = \"../units\" }\n",
    );
    let (_, reachable) = run(&["check"], root.path());
    assert_eq!(
        reachable["findings"][0]["code"],
        "unresolved_citation_wanting_import"
    );
    assert!(reachable["findings"][0]["message"].as_str().is_some_and(|message| message.starts_with(
        "crates/reader/README.md:1:2: citation of sec:units:measure-conversion resolves nowhere in its own owner; owner UNITS mints it, so write (`[UNITS-sec:units:measure-conversion]`)"
    ) && !message.contains("burn --append")));
    write(
        root.path(),
        "crates/reader/README.md",
        "(`[UNITS-sec:units:measure-conversion]`)\n",
    );
    let (code, repaired) = run(&["check"], root.path());
    assert_eq!(code, Some(0), "{repaired}");
}

/// Head validation reaches the command: a head whose kind the registry denies
/// its name fails the run, reporting the base word and the kinds catalogued for
/// it, and the catalogued pairing passes.
///
/// (´claim:head:a-head-whose-kind-contradicts-its-name-is-a-failure´)
/// ´test:integration:a-head-the-registry-denies-fails-the-check´
#[test]
fn a_head_the_registry_denies_fails_the_check() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "**Theorem (Warrant lapse)** · `def:fixture:warrant-lapse`\n",
    );
    track(root.path());
    ensure_fixture_surface(root.path());
    activate_fixture_heads(root.path(), "PROJECTA");

    let (code, report) = run(&["check"], root.path());

    assert_eq!(
        code,
        Some(3),
        "a head the registry denies is a failure: {report}"
    );
    assert_eq!(report["findings"][0]["code"], "misclassified_head");
    assert_eq!(report["findings"][0]["base"], "Theorem");
    assert_eq!(report["findings"][0]["catalogued"][0], "thm");

    write(
        root.path(),
        "adr/001-one.md",
        "**Meta-theorem (Warrant lapse)** · `metathm:fixture:warrant-lapse`\n",
    );

    let (code, repaired) = run(&["check"], root.path());

    assert_eq!(code, Some(0), "and the catalogued pair passes: {repaired}");
    assert_eq!(repaired["heads_validated"], 1);
}

fn activate_fixture_heads(root: &Path, owner: &str) {
    let path = root.join(".linter/policies.toml");
    let policies = fs::read_to_string(&path).expect("read policies");
    let policies = policies.replace("\"labels.mints-kind-conform\", ", "");
    let pairs = format!(
        "policies = [{{ owner = \"{owner}\", policy = \"labels.mints-kind-conform\" }}, {{ owner = \"{owner}\", policy = \"labels.heads-conform\" }},"
    );
    fs::write(path, policies.replacen("policies = [", &pairs, 1)).expect("activate heads");
    let path = root.join(".linter/lists.toml");
    let mut lists = fs::read_to_string(&path).expect("read lists");
    writeln!(lists, "\n[{owner}.\"labels.mints-kind-conform\"]\nallowances = []\n[{owner}.\"labels.heads-conform\"]\nallowances = []").expect("write lists");
    fs::write(path, lists).expect("declare head lists");
}

/// Head validation follows each declared owner's activation independently.
///
/// # Panics
/// Panics only if the fixture cannot be written or the binary violates the activation contract.
///
/// ´claim:head:head-checks-follow-owner-activation´
/// ´test:integration:head-checks-follow-owner-activation´
#[test]
fn head_checks_follow_owner_activation() {
    let root = tempfile::tempdir().expect("temporary corpus");
    declare(
        root.path(),
        "root_owner = \"VENDOR\"\nowners = [\"VENDOR\", \"LOCAL\"]\npartitions = [{ name = \"vendor\", owner = \"VENDOR\", pattern = '%s\"vendor\" [ \"/\" *VCHAR ]' }, { name = \"local\", owner = \"LOCAL\", pattern = '(%s\"local.md\" / %s\".linter\" [ \"/\" *VCHAR ])' }]\nmay_cite = []\n",
        "environments = [{ environment = \"Section\", kind = \"sec\" }]\nextensions = []\nreserved_kinds = []\n",
        "policies = [{ owner = \"VENDOR\", policy = \"labels.mints-well-formed\" }, { owner = \"VENDOR\", policy = \"labels.mints-unique\" }, { owner = \"VENDOR\", policy = \"labels.citations-local-resolve\" }, { owner = \"LOCAL\", policy = \"labels.mints-well-formed\" }]\n",
        "[VENDOR.\"labels.mints-well-formed\"]\nallowances = []\n[VENDOR.\"labels.mints-unique\"]\nallowances = []\n[VENDOR.\"labels.citations-local-resolve\"]\nallowances = []\n[LOCAL.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    write(
        root.path(),
        "vendor/README.md",
        "# Vendor · `guide:vendor:readme`\n",
    );
    write(root.path(), "local.md", "# Local · `guide:local:readme`\n");
    activate_fixture_heads(root.path(), "LOCAL");
    track(root.path());
    let (code, report) = run(&["check"], root.path());
    assert_eq!(code, Some(3), "{report}");
    let heads: Vec<_> = report["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .filter(|finding| finding["code"] == "uncatalogued_head")
        .collect();
    assert_eq!(heads.len(), 1, "{report}");
    assert_eq!(heads[0]["label"], "guide:local:readme");
    assert_eq!(report["heads_validated"], 1);
    activate_fixture_heads(root.path(), "VENDOR");
    let (_, report) = run(&["check"], root.path());
    assert_eq!(report["heads_validated"], 2);
    assert_eq!(
        report["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .filter(|finding| finding["code"] == "uncatalogued_head")
            .count(),
        2,
        "{report}"
    );
}

fn tracking_spec(root: &Path, rows: &str) {
    let list = spec_manifest("| ``alpha.md`` |\n| ``beta.md`` |");
    write(
        root,
        &format!("{SPEC_PARTS}/assembly.md"),
        &format!("{list}\n| Head | Document | Head title |\n| --- | --- | --- |\n{rows}\n"),
    );
    track(root);
}

fn activate_outlines(root: &Path, owners: &str, allowances: &str) {
    declare(
        root,
        owners,
        FIXTURE_ENVIRONMENTS,
        &format!(
            "policies = [\n\
         {{ owner = \"PROJECTA\", policy = \"labels.mints-well-formed\" }},\n\
         {{ owner = \"PROJECTA\", policy = \"labels.mints-kind-conform\" }},\n\
         {{ owner = \"PROJECTA\", policy = \"labels.heads-conform\" }},\n\
         {{ owner = \"PROJECTA\", policy = \"labels.outlines-conform\" }},\n]\n{}",
            labels::omissions(&["PROJECTA"], &["labels.mints-kind-conform"])
        ),
        &format!(
            "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"labels.mints-kind-conform\"]\nallowances = []\n\
             [PROJECTA.\"labels.heads-conform\"]\nallowances = []\n\
             [PROJECTA.\"labels.outlines-conform\"]\nallowances = [\n{allowances}]\n"
        ),
    );
}

/// Coverage starts with a local row and skips parts without labelled heads.
///
/// ´claim:check:coverage-starts-with-a-local-row-and-skips-headless-parts´
/// ´test:integration:manifest-coverage-follows-local-rows´
#[test]
fn manifest_coverage_follows_local_rows() {
    let temp = tempfile::tempdir().expect("directory");
    let root = temp.path();
    spec_fixture(root);
    let local = format!("| ``sec:fixture:alpha`` | ``{SPEC_PARTS}/alpha.md`` | The alpha part |");
    let foreign = "| ``sec:fixture:elsewhere`` | ``elsewhere.md`` | Other |";
    tracking_spec(root, &local.replace("The alpha part", "Old"));
    let (_, inactive) = run(&["check"], root);
    for row in inactive["findings"].as_array().expect("findings") {
        assert_ne!(row["code"], "untracked_part");
        assert_ne!(row["code"], "stale_head_title");
    }
    activate_outlines(root, SPEC_OWNERS, "");
    let broken = format!("{local}\n| bad | ``{SPEC_PARTS}/beta.md`` | Other |");
    for (rows, expected) in [("", 0), (foreign, 0), (&local[..], 1), (&broken[..], 0)] {
        tracking_spec(root, rows);
        let (_, report) = run(&["check"], root);
        let missing: Vec<_> = report["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .filter(|row| row["code"] == "untracked_part")
            .collect();
        assert_eq!(missing.len(), expected, "{report}");
        if let Some(row) = missing.first() {
            assert_eq!(row["location"]["line"], 8);
        }
    }
    write(root, &format!("{SPEC_PARTS}/beta.md"), "Just prose.\n");
    let (_, report) = run(&["check"], root);
    assert!(
        !report["findings"]
            .as_array()
            .expect("rows")
            .iter()
            .any(|row| row["code"] == "untracked_part")
    );
}

/// The manifest owner accepts one missing path and one stale label independently.
///
/// ´claim:check:the-manifest-owner-accepts-one-missing-path-and-one-stale-label-independently´
/// ´test:integration:outline-allowances-select-their-own-subjects´
#[test]
fn outline_allowances_select_their_own_subjects() {
    let temp = tempfile::tempdir().expect("directory");
    let root = temp.path();
    spec_fixture(root);
    activate_outlines(
        root,
        SPEC_OWNERS,
        &format!(
            "{{ finding = \"untracked_part\", path = \"{SPEC_PARTS}/beta.md\", maximum = 1 }},\n\
             {{ finding = \"stale_head_title\", label = \"sec:fixture:alpha\", maximum = 1 }},\n"
        ),
    );
    tracking_spec(
        root,
        &format!(
            "| ``sec:fixture:alpha`` | ``{SPEC_PARTS}/alpha.md`` | Old |\n\
             | ``inv:fixture:alpha`` | ``{SPEC_PARTS}/alpha.md`` | Old |"
        ),
    );
    let (_, report) = run(&["check"], root);
    let findings = report["findings"].as_array().expect("findings");
    for code in ["untracked_part", "stale_head_title"] {
        assert!(
            findings
                .iter()
                .any(|row| row["code"] == code && row["tolerated"] == true),
            "{report}"
        );
    }
    assert!(
        findings
            .iter()
            .any(|row| row["code"] == "stale_head_title" && row["tolerated"] != true),
        "{report}"
    );
}

/// The outline half of the tracking fixture, given the rows it declares.
fn outline_document(rows: &str) -> String {
    format!(
        "# The fixture outline\n\n\
         **Convention (Tracking)** · `conv:fixture:tracking`\n\n\
         | Entry | Head | Document |\n| --- | --- | --- |\n{rows}\n\n\
         **Entry (First)** · `entry:fixture:first`\n\n\
         The first environment the tracked document carries.\n\n\
         **Entry (Second)** · `entry:fixture:second`\n\n\
         The second environment the tracked document carries.\n"
    )
}

/// Both rows of the passing fixture pair.
fn both_tracking_rows() -> String {
    concat!(
        "| ``entry:fixture:first`` | ``sec:fixture:first`` | ``docs/tracked.md`` |\n",
        "| ``entry:fixture:second`` | ``sec:fixture:second`` | ``docs/tracked.md`` |",
    )
    .to_owned()
}

/// With outline checks on, a missing heading points to the row that claims
/// it. A missing row points to the table and names the heading. With the
/// policy off, the missing row passes.
///
/// ´claim:check:outline-tracking-holds-end-to-end-in-both-directions´
/// ´test:integration:an-outline-and-its-document-track-both-ways´
#[test]
fn an_outline_and_its_document_track_both_ways() {
    let both_heads = "# The tracked document\n\n\
                      ## First · `sec:fixture:first`\n\nProse.\n\n\
                      ## Second · `sec:fixture:second`\n\nProse.\n";

    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "docs/outline.md",
        &outline_document(&both_tracking_rows()),
    );
    write(root.path(), "docs/tracked.md", both_heads);
    let owners = SPEC_OWNERS.replace("packages", "docs");
    activate_outlines(root.path(), &owners, "");
    track(root.path());

    let (code, tracked) = run(&["check"], root.path());

    assert_eq!(code, Some(0), "the fixture pair tracks: {tracked}");
    assert_eq!(tracked["failures"], 0);

    // Drift one way: the tracked document loses a head the outline claims.
    write(
        root.path(),
        "docs/tracked.md",
        "# The tracked document\n\n## First · `sec:fixture:first`\n\nProse.\n",
    );

    let (code, unfulfilled) = run(&["check"], root.path());

    assert_eq!(
        code,
        Some(3),
        "a head the outline claims went missing: {unfulfilled}"
    );
    assert_eq!(
        unfulfilled["findings"][0]["code"],
        "unfulfilled_outline_entry"
    );
    assert_eq!(unfulfilled["findings"][0]["head"], "sec:fixture:second");
    assert_eq!(
        unfulfilled["findings"][0]["location"]["path"], "docs/outline.md",
        "the claiming row is where the reader repairs it"
    );
    assert_eq!(
        unfulfilled["findings"][0]["document"], "docs/tracked.md",
        "and the document that should have carried it is named beside it"
    );

    // Drift the other way: the document keeps both heads, the outline drops a row.
    write(root.path(), "docs/tracked.md", both_heads);
    write(
        root.path(),
        "docs/outline.md",
        &outline_document(
            "| ``entry:fixture:first`` | ``sec:fixture:first`` | ``docs/tracked.md`` |",
        ),
    );

    let (code, unclaimed) = run(&["check"], root.path());

    assert_eq!(
        code,
        Some(3),
        "a head no entry claims is drift too: {unclaimed}"
    );
    assert_eq!(unclaimed["findings"][0]["code"], "unclaimed_head");
    assert_eq!(unclaimed["findings"][0]["head"], "sec:fixture:second");
    let missing = &unclaimed["findings"][0];
    assert_eq!(missing["location"]["path"], "docs/outline.md");
    assert_eq!(missing["location"]["line"], 7);
    assert_eq!(missing["declaration"]["path"], "docs/tracked.md");
    assert_eq!(missing["declaration"]["line"], 7);

    declare(
        root.path(),
        &owners,
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    let (code, inactive) = run(&["check"], root.path());
    assert_eq!(code, Some(0), "tracking is off: {inactive}");
}

/// The report describes and never judges: an uncited mint and a dangling
/// citation are both listed and the command still exits zero, while the check
/// over the same tree fails that citation. A reverse lookup answers when asked,
/// and a malformed question is a usage failure that prints nothing.
///
/// ´claim:cli:the-report-command-describes-without-judging´
/// ´test:integration:the-report-command-describes-the-graph-without-judging-it´
#[test]
fn the_report_command_describes_the_graph_without_judging_it() {
    let package = comparison_fixture();
    let package_table = "[package]\nname = \"example\"\nversion = \"0.1.0\"\n";
    for suffix in ["", "[workspace]\n", "[workspace]\nmembers = []\n"] {
        write(
            package.path(),
            "Cargo.toml",
            &format!("{package_table}{suffix}"),
        );
        track(package.path());
        let (_, diagnostic) = run(&["check"], package.path());
        assert!(
            !diagnostic.to_string().contains("traversal_failure"),
            "{diagnostic}"
        );
        let compiled = plan(package.path());
        assert!(
            compiled
                .workspace()
                .packages()
                .iter()
                .any(|package| package.directory().as_os_str().is_empty()),
            "{suffix}"
        );
        assert!(
            superloop_lint::report_with_plan(&compiled, None, 1).is_ok(),
            "{suffix}"
        );
        assert!(
            superloop_lint::coverage_with_plan(&compiled, 1).is_ok(),
            "{suffix}"
        );
        assert!(
            superloop_lint::citation_sites_with_plan(&compiled).is_ok(),
            "{suffix}"
        );
    }
    write(
        package.path(),
        "Cargo.toml",
        &format!("{package_table}[workspace]\nmembers = [\".\"]\n"),
    );
    let (_, checked) = run(&["check"], package.path());
    assert!(
        !checked.to_string().contains("traversal_failure"),
        "{checked}"
    );
    for malformed in ["[package", "[workspace]\nmembers = [\"missing\"]\n"] {
        write(package.path(), "Cargo.toml", malformed);
        let compiled = plan(package.path());
        assert!(superloop_lint::report_with_plan(&compiled, None, 1).is_err());
        assert!(superloop_lint::shape_with_plan(&compiled).is_ok());
    }

    fs::remove_file(package.path().join("Cargo.toml")).expect("omit tracked root manifest");
    let missing_root = plan(package.path());
    assert!(superloop_lint::report_with_plan(&missing_root, None, 1).is_err());
    assert!(superloop_lint::shape_with_plan(&missing_root).is_ok());

    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "## Hub · `sec:fixture:hub`\n\nProse.\n\n\
         ## Leaf · `sec:fixture:leaf`\n\nCites (`sec:fixture:hub`) and (`sec:fixture:missing`).\n",
    );
    track(root.path());

    let (code, report) = run(&["report"], root.path());

    assert_eq!(
        code,
        Some(0),
        "an uncited mint and a dangling citation are both reported, not judged: {report}"
    );
    assert!(
        report.get("schema").is_none(),
        "the graph report states no version of itself"
    );
    assert_eq!(report["mints"], 2);
    assert_eq!(report["citations"], 1);
    assert_eq!(report["orphans"][0]["label"], "sec:fixture:leaf");
    assert_eq!(report["hubs"][0]["label"], "sec:fixture:hub");
    assert_eq!(report["hubs"][0]["citations"], 1);
    assert_eq!(report["dangling"][0]["code"], "unresolved_citation");
    assert!(report["reverse"].is_null(), "no lookup was asked for");

    assert_eq!(
        run(&["check"], root.path()).0,
        Some(3),
        "while the check still fails the same dangling citation"
    );

    let (code, looked_up) = run(&["report", "--cites", "sec:fixture:hub"], root.path());

    assert_eq!(code, Some(0));
    assert_eq!(looked_up["reverse"]["label"], "sec:fixture:hub");
    assert_eq!(
        looked_up["reverse"]["citers"][0]["from"],
        "sec:fixture:leaf"
    );

    let (code, refused) = run(&["report", "--cites", "not a label"], root.path());

    assert_eq!(code, Some(2), "a malformed question is a usage failure");
    assert!(refused.is_null(), "and stdout stays empty");
}

/// The report over a small declared graph is internally consistent: the totals
/// are the mints and citations the sources carry, a citation of a name nobody
/// minted is listed as dangling, the mints nobody cites are the orphans and not
/// every mint is one, the hubs come back ranked by how often they are cited, and
/// within every owner the mints cited and the mints uncited add up to the mints
/// there are.
///
/// ´claim:graph:a-declared-graphs-report-is-internally-consistent´
/// ´test:integration:a-small-declared-graph-reports-totals-orphans-dangles-and-hubs´
#[test]
fn a_small_declared_graph_reports_totals_orphans_dangles_and_hubs() {
    let root = tempfile::tempdir().expect("temporary directory");

    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\".\", \"packages/demo\"]\n\n[package]\nname = \"example-fixture\"\n",
    );
    write(
        root.path(),
        "packages/demo/Cargo.toml",
        "[package]\nname = \"example-demo\"\n",
    );
    write(
        root.path(),
        "adr/001-hub.md",
        "## Hub · `sec:fixture:hub`\n\nProse.\n\n## Second · `sec:fixture:second`\n\nProse.\n",
    );
    write(
        root.path(),
        "adr/002-cites.md",
        "## Cites · `sec:fixture:cites`\n\nCites (`sec:fixture:hub`), then (`sec:fixture:second`), then (`sec:fixture:hub`) again.\n",
    );
    write(
        root.path(),
        "adr/003-dangles.md",
        "## Dangles · `sec:fixture:dangles`\n\nCites (`sec:fixture:gone`), which nobody minted.\n",
    );
    write(
        root.path(),
        "packages/demo/docs/note.md",
        "## Note · `sec:demo:note`\n\nProse.\n",
    );
    track(root.path());
    ensure_fixture_surface(root.path());

    let quiet =
        superloop_lint::report(root.path(), None, superloop_lint::DEFAULT_HUBS).expect("graph");
    assert!(quiet.dangling.is_empty());
    let path = root.path().join(".linter/policies.toml");
    let original = fs::read_to_string(&path).expect("policies");
    let mut active = original
        .split("omitted_label_checks")
        .next()
        .expect("activation array")
        .trim_end()
        .trim_end_matches(']')
        .to_owned();
    let mut lists = fs::read_to_string(root.path().join(".linter/lists.toml")).expect("lists");
    for policy in ["labels.mints-unique", "labels.citations-local-resolve"] {
        write!(active, ", {{ owner = \"PROJECTA\", policy = {policy:?} }}").expect("activation");
        writeln!(lists, "\n[PROJECTA.{policy:?}]\nallowances = []").expect("table");
    }
    active.push_str("]\n");
    write(root.path(), ".linter/policies.toml", &active);
    write(root.path(), ".linter/lists.toml", &lists);
    let report = superloop_lint::report(root.path(), None, superloop_lint::DEFAULT_HUBS)
        .expect("complete inspection");

    assert_eq!(report.summary.mints, 5, "the five heads the fixture writes");
    assert_eq!(
        report.dangling.len(),
        1,
        "the one citation nobody minted: {:?}",
        report.dangling
    );
    assert!(
        !report.summary.orphans.is_empty(),
        "some mints are legitimately uncited"
    );
    assert!(
        report.summary.orphans.len() < report.summary.mints,
        "though not all of them: {} of {}",
        report.summary.orphans.len(),
        report.summary.mints
    );
    assert_eq!(
        report.summary.hubs[0].label.to_string(),
        "sec:fixture:hub",
        "the most-cited head leads"
    );
    assert!(
        report
            .summary
            .hubs
            .windows(2)
            .all(|pair| pair[0].citations >= pair[1].citations),
        "the hubs are ranked: {:?}",
        report.summary.hubs
    );

    for cell in report.summary.by_owner.values() {
        assert_eq!(
            cell.mints,
            cell.cited + cell.orphans,
            "every mint is cited or is not"
        );
    }
}

fn verify_mixed_publications(root: &Path) {
    let file = root.join(".linter/policy-assembly-publications.toml");
    let held = fs::read_to_string(&file).expect("publication");
    let second = held
        .lines()
        .last()
        .expect("row")
        .replace("spec =", "extra =")
        .replace(SPEC_TARGET, "packages/project-b/docs/extra.md");
    fs::write(&file, format!("{held}\n{second}\n")).expect("second target");
    for command in ["check", "assemble"] {
        let (_, report) = run(&[command], root);
        let rows: Vec<_> = report["findings"]
            .as_array()
            .expect("rows")
            .iter()
            .filter(|row| row["code"] == "stale_assembly")
            .collect();
        assert_eq!(rows.len(), 2, "{report}");
        for row in rows {
            assert_eq!(row["repair"]["kind"], "edit", "{row}");
            assert!(
                row["message"]
                    .as_str()
                    .expect("message")
                    .contains("all stale"),
                "{row}"
            );
        }
    }
    fs::write(file, held).expect("restore");
}

/// A configuration refusal takes precedence over a missing target's command.
fn verify_assembly_admission(root: &Path) {
    write(root, "unassigned.md", "Undeclared.");
    track(root);
    let (_, blocked) = run(&["check"], root);
    let stale = blocked["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|row| row["code"] == "stale_assembly")
        .expect("missing publication");
    assert_eq!(stale["repair"]["kind"], "edit", "{blocked}");
    let advice = stale["message"].as_str().expect("instruction");
    assert!(advice.contains("First repair"), "{blocked}");
    let (_, preview) = run(&["assemble"], root);
    assert!(preview.to_string().contains("Run check first"), "{preview}");
    assert_eq!(run(&["assemble", "--write"], root).0, Some(1));
    assert!(!root.join(SPEC_TARGET).exists());
    fs::remove_file(root.join("unassigned.md")).expect("remove stray");
    track(root);
}

/// The assemble and check commands agree through the whole cycle: unpublished
/// parts are stale and the check mode writes nothing, writing settles them in
/// the manifest's order, editing a part stales the publication again,
/// reassembly repairs it, and a further write finds nothing to do.
///
/// ´claim:assembly:the-assemble-and-check-commands-agree-through-publish-stale-and-repair´
/// ´test:integration:an-assembled-publication-stales-when-a-part-changes´
#[test]
#[allow(
    clippy::cognitive_complexity,
    reason = "the test walks one fixture through assemble, stale, and repair in order; splitting it would hide the sequence it exists to pin"
)]
fn an_assembled_publication_stales_when_a_part_changes() {
    let root = tempfile::tempdir().expect("temporary directory");
    spec_fixture(root.path());
    track(root.path());

    let (code, before) = run(&["assemble"], root.path());

    assert_eq!(code, Some(3), "nothing is published yet: {before}");
    assert!(
        before.get("schema").is_none(),
        "the assemble report states no version of itself"
    );
    assert_eq!(before["write"], false);
    assert_eq!(before["assemblies"][0]["dormant"], false);
    assert_eq!(before["assemblies"][0]["assembled"], 2);
    assert_eq!(before["assemblies"][0]["target"], SPEC_TARGET);
    assert_eq!(before["findings"][0]["code"], "stale_assembly");
    assert!(
        !root.path().join(SPEC_TARGET).exists(),
        "and the check mode wrote nothing"
    );

    verify_assembly_admission(root.path());
    let repair = &before["findings"][0]["repair"];
    assert_eq!(repair["kind"], "command");
    let written = follow(repair, "argv");
    assert_eq!(written["findings"], serde_json::json!([]));
    assert_eq!(written["assemblies"][0]["written"], true);

    let published = fs::read_to_string(root.path().join(SPEC_TARGET)).expect("the publication");

    assert!(
        published.starts_with("<!-- Assembled from packages/project-b/docs/spec/ under"),
        "got {published:?}"
    );
    assert!(
        published.find("sec:fixture:alpha") < published.find("sec:fixture:beta"),
        "the manifest's order is the publication's order"
    );

    let (code, fresh) = run(&["check"], root.path());

    assert_eq!(
        code,
        Some(0),
        "the parts and their publication agree: {fresh}"
    );
    assert_eq!(fresh["assembly"]["verified"], 1);
    assert_eq!(fresh["assembly"]["dormant"], 0);
    assert_eq!(fresh["assembly"]["parts"], 2);

    write(root.path(), SPEC_TARGET, "corrected by hand");
    let (_, hand) = run(&["check"], root.path());
    let advice = &hand["findings"][0];
    assert_eq!(advice["repair"]["kind"], "edit", "{hand}");
    assert!(
        advice["message"]
            .as_str()
            .expect("message")
            .contains(SPEC_PARTS)
    );
    assert!(
        advice["message"]
            .as_str()
            .expect("message")
            .contains(SPEC_TARGET)
    );

    verify_mixed_publications(root.path());

    // Editing a part stales the publication, and the check is where it shows.
    write(
        root.path(),
        &format!("{SPEC_PARTS}/alpha.md"),
        &spec_part("alpha", "The first part, rewritten."),
    );

    let (code, stale) = run(&["check"], root.path());

    assert_eq!(
        code,
        Some(3),
        "an edited part stales the publication: {stale}"
    );
    assert_eq!(stale["findings"][0]["code"], "stale_assembly");
    assert_eq!(stale["findings"][0]["target"], SPEC_TARGET);
    assert_eq!(stale["findings"][0]["repair"]["kind"], "edit");
    assert!(stale["findings"][0]["repair"].get("argv").is_none());

    let (code, repaired) = run(&["assemble", "--write"], root.path());

    assert_eq!(code, Some(0), "and reassembly repairs it: {repaired}");
    assert_eq!(run(&["check"], root.path()).0, Some(0));

    // Assembly is byte-stable: a second write changes nothing and reports fresh.
    let settled = fs::read_to_string(root.path().join(SPEC_TARGET)).expect("the publication");
    let (code, again) = run(&["assemble", "--write"], root.path());

    assert_eq!(code, Some(0));
    assert_eq!(
        again["assemblies"][0]["written"], false,
        "there was nothing to write"
    );
    assert_eq!(again["assemblies"][0]["fresh"], true);
    assert_eq!(
        fs::read_to_string(root.path().join(SPEC_TARGET)).expect("the publication"),
        settled
    );
}

/// The assemble command reports its wall time in the result object, matching the
/// judging commands that decide a corpus verdict.
///
/// # Panics
///
/// Panics only when the temporary fixture cannot be created, written, tracked,
/// executed, or parsed.
///
/// ´claim:cli:the-assemble-command-reports-elapsed-micros´
/// ´test:integration:the-assemble-command-reports-elapsed-micros´
#[test]
fn the_assemble_command_reports_elapsed_micros() {
    let root = tempfile::tempdir().expect("temporary directory");
    spec_fixture(root.path());
    track(root.path());

    let (code, report) = run(&["assemble"], root.path());

    assert_eq!(code, Some(3), "nothing is published yet: {report}");
    assert_elapsed_micros(&report);
}

/// Through the command as through the library, a part no manifest row names is
/// reported rather than silently dropped from the publication.
///
/// (´claim:assembly:a-part-no-row-names-is-reported-and-the-rest-still-assemble´)
/// ´test:integration:an-unlisted-part-is-reported-rather-than-dropped´
#[test]
fn an_unlisted_part_is_reported_rather_than_dropped() {
    let root = tempfile::tempdir().expect("temporary directory");
    spec_fixture(root.path());
    write(
        root.path(),
        &format!("{SPEC_PARTS}/assembly.md"),
        &spec_manifest("| ``alpha.md`` |"),
    );
    track(root.path());

    let (code, report) = run(&["assemble"], root.path());

    let codes: Vec<&str> = report["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|finding| finding["code"].as_str().expect("a code"))
        .collect();

    assert_eq!(
        code,
        Some(3),
        "a part nothing assembles is a finding: {report}"
    );
    assert!(codes.contains(&"unassembled_part"), "got {codes:?}");
}

/// The same fixture manifest, carrying the draft marker before its table.
fn spec_draft_manifest(rows: &str) -> String {
    format!(
        "# The specification manifest\n\n\
         **Draft.**\n\n\
         **Convention (Assembly)** · `conv:fixture:assembly`\n\n\
         | Part |\n| --- |\n{rows}\n"
    )
}

/// A draft assembly is checked for membership but not for freshness, and writing
/// one is refused outright so a partial assembly cannot overwrite the standing
/// publication. An unlisted part still fires while the manifest is a draft, and
/// removing the marker restores the freshness verdict over the very same tree.
///
/// ´claim:assembly:writing-a-draft-assembly-is-refused-and-the-target-left-standing´
/// ´test:integration:a-draft-assembly-forms-no-freshness-verdict-and-refuses-write´
#[test]
fn a_draft_assembly_forms_no_freshness_verdict_and_refuses_write() {
    let root = tempfile::tempdir().expect("temporary directory");
    spec_fixture(root.path());
    write(
        root.path(),
        &format!("{SPEC_PARTS}/assembly.md"),
        &spec_draft_manifest("| ``alpha.md`` |\n| ``beta.md`` |"),
    );
    write(
        root.path(),
        SPEC_TARGET,
        "# The old, unrelated specification\n",
    );
    track(root.path());

    // A draft assembly is checked for membership but forms no freshness verdict,
    // so the standing target — deliberately not what the parts assemble into —
    // is not reported stale.
    let (code, clean) = run(&["check"], root.path());

    assert_eq!(
        code,
        Some(0),
        "a draft assembly forms no freshness verdict: {clean}"
    );
    assert_eq!(clean["assembly"]["dormant"], 0, "the rewrite has started");
    assert_eq!(clean["assembly"]["verified"], 1);

    // Writing a draft assembly is refused: it would overwrite the standing
    // target with a partial assembly rather than update it.
    let (code, refused) = run(&["assemble", "--write"], root.path());

    assert_eq!(
        code,
        Some(3),
        "writing a draft assembly is refused: {refused}"
    );
    assert_eq!(refused["assemblies"][0]["draft"], true);
    assert_eq!(refused["assemblies"][0]["written"], false);
    assert!(
        refused["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["code"] == "draft_assembly_write"),
        "got {refused}"
    );
    assert_eq!(
        fs::read_to_string(root.path().join(SPEC_TARGET)).expect("the old target"),
        "# The old, unrelated specification\n",
        "the standing target was not overwritten"
    );

    // Membership is still checked both ways in draft mode: a part standing in
    // the directory that no row lists is still reported.
    write(
        root.path(),
        &format!("{SPEC_PARTS}/assembly.md"),
        &spec_draft_manifest("| ``alpha.md`` |"),
    );

    let (code, unassembled) = run(&["check"], root.path());
    let codes: Vec<&str> = unassembled["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|finding| finding["code"].as_str().expect("a code"))
        .collect();

    assert_eq!(
        code,
        Some(3),
        "an unlisted part still fires in draft mode: {unassembled}"
    );
    assert!(codes.contains(&"unassembled_part"), "got {codes:?}");

    // Removing the marker restores full membership and live freshness: the same
    // old target is now exactly what draft mode was declining to judge.
    write(
        root.path(),
        &format!("{SPEC_PARTS}/assembly.md"),
        &spec_manifest("| ``alpha.md`` |\n| ``beta.md`` |"),
    );

    let (code, stale) = run(&["check"], root.path());

    assert_eq!(
        code,
        Some(3),
        "the marker is gone, so freshness binds again: {stale}"
    );
    assert!(
        stale["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["code"] == "stale_assembly"),
        "got {stale}"
    );
}

/// The shape report measures and never judges: it counts environments, marks
/// which are divisions, distributes the two kinds apart, and exits zero
/// regardless. It compares the corpus with nothing, so an invented tree is
/// reported exactly as the repository is.
///
/// ´claim:cli:the-shape-command-measures-without-judging´
/// ´test:integration:the-shape-command-measures-without-judging´
#[test]
fn the_shape_command_measures_without_judging() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "## A division · `sec:fixture:division`\n\n\
         **Invariant (Short)** · `inv:fixture:short`\n\nOne.\n\n\
         **Invariant (Long)** · `inv:fixture:long`\n\n\
         Cites (`inv:fixture:short`) at length, over many more words than its sibling carries.\n",
    );
    track(root.path());

    let (code, report) = run(&["shape"], root.path());

    assert_eq!(code, Some(0), "size is measured and never judged: {report}");
    assert!(
        report.get("schema").is_none(),
        "the shape report states no version of itself"
    );
    assert_eq!(report["documents_measured"], 1);
    assert_eq!(report["environments"], 3);
    assert_eq!(
        report["named"], 2,
        "the division is measured apart from the two named"
    );
    assert_eq!(report["by_document"][0]["document"], "adr/001-one.md");
    assert_eq!(
        report["by_document"][0]["environments"][0]["division"],
        true
    );
    assert_eq!(
        report["words"]["count"], 2,
        "the two named environments are distributed"
    );
    assert_eq!(
        report["division_words"]["count"], 1,
        "and the division in its own"
    );
    assert!(
        report.get("band").is_none()
            && report.get("long").is_none()
            && report.get("short").is_none(),
        "the report carries no yardstick and calls nothing an outlier: {report}"
    );
}

/// The census over an invented workspace classifies and derives a label for
/// every test function it holds, with none left underivable, and the invented
/// manifests populate every area the profile supports. What is asserted is
/// completeness rather than magnitude: the classification reaches the whole
/// census, and no area goes unexercised because the fixture forgot to write one.
///
/// ´claim:census:a-census-covers-and-derives-every-test-function-it-holds´
/// ´test:integration:a-fixture-census-covers-and-derives-every-test-function´
#[test]
fn a_fixture_census_covers_and_derives_every_test_function() {
    let root = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(root.path());
    track(root.path());

    let plan = plan(root.path());
    let packages = plan.workspace().packages().to_vec();
    let (census, findings) = take_census(root.path(), plan.profiles().sources());
    let (analysis, _assets, _profile_findings) = analyze_profile(&packages, &census);

    assert_eq!(
        codes(&findings),
        Vec::<&str>::new(),
        "every invented source parses"
    );
    assert!(
        !census.tests().is_empty(),
        "the fixture holds tests to classify"
    );
    assert_eq!(
        analysis.covered,
        census.tests().len(),
        "every censused test is classified and derived"
    );
    assert_eq!(
        analysis.underivable, 0,
        "every identifier transforms into a label name"
    );

    for area in ["unit", "crate", "integration"] {
        assert!(
            analysis.by_area[area] > 0,
            "the fixture exercises the {area} area, found {}",
            analysis.by_area[area]
        );
    }
}

/// Every edge of a reference graph lands on a mint at both ends, and there are
/// several edges to check rather than one: the analysis carries no edge whose
/// endpoint is not a node of the graph it belongs to.
///
/// ´claim:graph:every-edge-of-a-reference-graph-lands-on-a-mint´
/// ´test:integration:every-edge-of-a-fixture-reference-graph-lands-on-a-mint´
#[test]
fn every_edge_of_a_fixture_reference_graph_lands_on_a_mint() {
    let sources = [
        Source::new(
            "adr/001-one.md",
            "## Hub · `sec:fixture:hub`\n\nProse.\n\n## Second · `sec:fixture:second`\n\nCites (`sec:fixture:hub`).\n",
        ),
        Source::new(
            "adr/002-two.md",
            "## Third · `sec:fixture:third`\n\nCites (`sec:fixture:hub`) and (`sec:fixture:second`).\n",
        ),
    ];

    let analysis = analyze(
        &index_adoption(
            &[],
            Some(&superloop_lint::OwnerNames::new(
                "example-",
                [superloop_lint::UnbuiltMember::new(
                    "example-project-c",
                    "packages/project-c",
                )],
            )),
            &[],
        ),
        &sources,
        &CodeSurface::default(),
    );
    let graph = analysis.graph();

    assert_eq!(
        codes(analysis.findings()),
        Vec::<&str>::new(),
        "the fixture dangles nothing"
    );
    assert_eq!(graph.edge_count(), 3, "three citations, three edges");

    for edge in graph.edge_indices() {
        let (from, to) = graph.edge_endpoints(edge).expect("endpoints");

        assert!(graph.node_weight(from).is_some(), "edge source is a mint");
        assert!(graph.node_weight(to).is_some(), "edge target is a mint");
    }
}

/// Two documents citing each other resolve whichever is read first, with the
/// same counts either way, so mutual reference across files is not an ordering
/// problem.
///
/// (´claim:check:the-traversal-order-decides-nothing´)
/// ´test:integration:a-fixture-corpus-resolves-across-files´
#[test]
fn a_fixture_corpus_resolves_across_files() {
    let minting = Source::new(
        "adr/one.md",
        "## Head · `sec:fixture:head`\n\nProse citing (`sec:fixture:other`).\n",
    );
    let citing = Source::new(
        "adr/two.md",
        "## Other · `sec:fixture:other`\n\nProse citing (`sec:fixture:head`).\n",
    );

    let forward = analyze(
        &index_adoption(
            &[],
            Some(&superloop_lint::OwnerNames::new(
                "example-",
                [superloop_lint::UnbuiltMember::new(
                    "example-project-c",
                    "packages/project-c",
                )],
            )),
            &[],
        ),
        &[minting.clone(), citing.clone()],
        &CodeSurface::default(),
    );
    let backward = analyze(
        &index_adoption(
            &[],
            Some(&superloop_lint::OwnerNames::new(
                "example-",
                [superloop_lint::UnbuiltMember::new(
                    "example-project-c",
                    "packages/project-c",
                )],
            )),
            &[],
        ),
        &[citing, minting],
        &CodeSurface::default(),
    );

    assert_eq!(codes(forward.findings()), Vec::<&str>::new());
    assert_eq!(codes(backward.findings()), Vec::<&str>::new());
    assert_eq!(forward.citations_resolved(), 2);
    assert_eq!(backward.citations_resolved(), 2);
    assert_eq!(forward.mints(), backward.mints());
}

/// A corpus breaking every rule at once is told about every one of them, not
/// merely the first: each defect is reported with its own code, and the findings
/// arrive ordered by source and then by position, which is the order a reader
/// would walk the tree in.
///
/// ´claim:check:every-rule-a-corpus-breaks-is-reported-in-reading-order´
/// ´test:integration:a-fixture-corpus-reports-every-rule-it-breaks´
#[test]
fn a_fixture_corpus_reports_every_rule_it_breaks() {
    let sources = [
        Source::new("adr/one.md", "## Head · `sec:fixture:head`\n"),
        Source::new("adr/two.md", "## Repeat · `sec:fixture:head`\n"),
        Source::new("adr/three.md", "Cites (`sec:fixture:missing`).\n"),
        Source::new("adr/four.md", "## Asset · `test:unit:decode`\n"),
        Source::new("adr/five.md", "Imports (`[SPEC-sec:fixture:head]`).\n"),
        Source::new(
            "adr/six.md",
            "Bare import `[SPEC-sec:fixture:head]` here.\n",
        ),
        Source::new("adr/seven.md", "An unpaired ` backtick.\n"),
        Source::new("adr/eight.md", "Nearly (`Sec:fixture:head`).\n"),
    ];

    let analysis = analyze(
        &index_adoption(
            &[],
            Some(&superloop_lint::OwnerNames::new(
                "example-",
                [superloop_lint::UnbuiltMember::new(
                    "example-project-c",
                    "packages/project-c",
                )],
            )),
            &[],
        ),
        &sources,
        &CodeSurface::default(),
    );

    assert_eq!(
        codes(analysis.findings()),
        [
            // Ordered by source path, then by position within the source.
            "near_miss",                 // adr/eight.md
            "unregistered_prefix",       // adr/five.md
            "unwarranted_reserved_kind", // adr/four.md
            "unpaired_backtick",         // adr/seven.md
            "non_parenthesized_import",  // adr/six.md
            "unresolved_citation",       // adr/three.md
            "duplicate_mint",            // adr/two.md
        ]
    );

    let duplicate = analysis
        .findings()
        .iter()
        .find(|finding| matches!(finding, Finding::DuplicateMint { .. }))
        .expect("a duplicate mint");

    let Finding::DuplicateMint { first, second, .. } = duplicate else {
        panic!("expected a duplicate mint");
    };

    assert_eq!(first.path(), Path::new("adr/one.md"));
    assert_eq!(second.path(), Path::new("adr/two.md"));
}

/// Displayed material never participates, end to end: labels shown in doubled
/// spans or inside a fenced block yield no citation and no finding, while the
/// one head written for real still mints.
///
/// (´claim:prose:a-non-participating-region-yields-neither-occurrence-nor-finding´)
/// ´test:integration:displayed-material-never-participates´
#[test]
fn displayed_material_never_participates() {
    let sources = [Source::new(
        "adr/one.md",
        concat!(
            "## Head · `sec:fixture:head`\n\n",
            "Displayed inline: ``sec:fixture:nowhere`` and (``sec:fixture:nowhere``).\n\n",
            "```text\n",
            "`sec:fixture:nowhere`\n",
            "(`sec:fixture:nowhere`)\n",
            "(`[SPEC-sec:fixture:nowhere]`)\n",
            "```\n",
        ),
    )];

    let analysis = analyze(
        &index_adoption(
            &[],
            Some(&superloop_lint::OwnerNames::new(
                "example-",
                [superloop_lint::UnbuiltMember::new(
                    "example-project-c",
                    "packages/project-c",
                )],
            )),
            &[],
        ),
        &sources,
        &CodeSurface::default(),
    );

    assert_eq!(codes(analysis.findings()), Vec::<&str>::new());
    assert_eq!(analysis.mints(), 1);
    assert_eq!(analysis.citations_resolved(), 0);
}

/// The check command emits exactly one JSON object on standard output, carrying
/// the run's counts and stating no version of itself, and exits zero over a
/// clean tree. A caller can parse the result without reading prose.
///
/// ´claim:cli:the-check-command-emits-one-json-object-and-exits-zero-when-clean´
/// ´test:integration:the-check-command-emits-json-and-exits-clean´
#[test]
fn the_check_command_emits_json_and_exits_clean() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "## Head · `sec:fixture:head`\n\nCites (`sec:fixture:head`).\n",
    );
    track(root.path());
    ensure_fixture_surface(root.path());

    let output = cli::linter()
        .args(["check", "--root"])
        .arg(root.path())
        .output()
        .expect("run the linter");

    assert_eq!(output.status.code(), Some(0));

    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("one JSON object on stdout");

    assert!(
        report.get("schema").is_none(),
        "the check report states no version of itself"
    );
    assert_eq!(report["clean"], true);
    assert_eq!(report["mints"], 1);
    assert_eq!(report["citations_resolved"], 1);
}

/// The check command reports its wall time in the result object, matching the
/// other judging commands that decide a corpus verdict.
///
/// # Panics
///
/// Panics only when the temporary fixture cannot be created, written, tracked,
/// executed, or parsed.
///
/// ´claim:cli:the-check-command-reports-elapsed-micros´
/// ´test:integration:the-check-command-reports-elapsed-micros´
#[test]
fn the_check_command_reports_elapsed_micros() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "## Head · `sec:fixture:head`\n\nCites (`sec:fixture:head`).\n",
    );
    track(root.path());
    ensure_fixture_surface(root.path());

    let output = cli::linter()
        .args(["check", "--root"])
        .arg(root.path())
        .output()
        .expect("run the linter");

    assert_eq!(output.status.code(), Some(0));

    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("one JSON object on stdout");
    assert_elapsed_micros(&report);
}

/// A tree with findings exits with the documented failure code and still emits
/// its report, so a caller learns both that the run failed and precisely what
/// failed from the same invocation.
///
/// ´claim:cli:a-failing-check-exits-with-its-documented-code-and-still-reports´
/// ´test:integration:the-check-command-exits-nonzero-on-findings´
#[test]
fn the_check_command_exits_nonzero_on_findings() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "Cites (`sec:fixture:missing`).\n",
    );
    track(root.path());
    ensure_fixture_surface(root.path());

    let output = cli::linter()
        .args(["check", "--root"])
        .arg(root.path())
        .output()
        .expect("run the linter");

    assert_eq!(output.status.code(), Some(3));

    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("one JSON object on stdout");

    assert_eq!(report["clean"], false);
    assert_eq!(report["failures"], 1);
    assert_eq!(report["findings"][0]["code"], "unresolved_citation");
}

fn verify_manifest_absence() {
    let dir = tempfile::tempdir().expect("project");
    let root = dir.path();
    ensure_fixture_surface(root);
    write(root, "public-set.toml", "");
    track(root);
    omit_sparse(root, "public-set.toml");
    let (exit, result) = run(&["check"], root);
    assert_eq!(exit, Some(3), "{result}");
    assert!(
        result["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|row| row["path"] == "public-set.toml"),
        "{result}"
    );
}

fn omit_sparse(root: &Path, path: &str) {
    assert!(
        Command::new("git")
            .current_dir(root)
            .args(["update-index", "--skip-worktree", "--", path])
            .status()
            .expect("mark sparse")
            .success()
    );
    fs::remove_file(root.join(path)).expect("omit sparse input");
}

fn verify_held_write(root: &Path, path: &str, owner: &str, policy: &str) {
    let list = root.join(".linter/lists.toml");
    let before = fs::read(&list).expect("recorded rows");
    omit_sparse(root, path);
    let held = maintain_pair(root, "--write", owner, policy);
    assert_eq!(
        held["targets"][0]["coverage"], "evaluation_failed",
        "{held}"
    );
    assert_eq!(fs::read(list).expect("held rows"), before);
}

fn protect_sparse_code() {
    let dir = tempfile::tempdir().expect("corpus");
    let root = dir.path();
    fixture_workspace(root);
    write(
        root,
        "src/lib.rs",
        "// See (\u{b4}sec:fixture:missing\u{b4}).\n#[test]\nfn checks() {}\n",
    );
    write(root, "docs/note.md", "See (`test:unit:checks`).\n");
    track(root);
    declare_fixture_profile(root, "labels.mints-unique");
    declare_fixture_profile(root, "labels.citations-local-resolve");
    let (_, report) = run(&["burn", "--append"], root);
    let saved = fs::read_to_string(root.join(".linter/lists.toml")).expect("allowances");
    assert!(saved.contains("unresolved_citation"), "{report}");
    checkpoint(root);
    verify_held_write(
        root,
        "src/lib.rs",
        "PROJECTA",
        "labels.citations-local-resolve",
    );
    let (_, check) = run(&["check"], root);
    assert!(
        check["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|row| row["message"]
                .as_str()
                .is_some_and(|text| text.contains("src/lib.rs could not be evaluated"))),
        "{check}"
    );
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("gone.rs", root.join("src/lib.rs")).expect("dangling input");
        let held = maintain_pair(
            root,
            "--write",
            "PROJECTA",
            "labels.citations-local-resolve",
        );
        assert_eq!(
            fs::read_to_string(root.join(".linter/lists.toml")).expect("rows"),
            saved,
            "{held}"
        );
    }
}

fn protect_member_lists(sparse: bool) {
    let dir = tempfile::tempdir().expect("globbed workspace");
    let root = dir.path();
    fixture_workspace(root);
    write(
        root,
        "packages/demo/src/lib.rs",
        "#[test]\nfn unnamed() {}\n",
    );
    track(root);
    declare_fixture_profile(root, "profile.tests-conform");
    let (_, initial) = run(&["burn", "--append"], root);
    assert_eq!(initial["failures"], 0, "{initial}");
    let manifest = root.join("Cargo.toml");
    let old = fs::read_to_string(&manifest).expect("workspace");
    fs::write(&manifest, old.replace("packages/demo", "packages/*")).expect("glob");
    assert!(
        Command::new("git")
            .current_dir(root)
            .args(["add", "Cargo.toml"])
            .status()
            .expect("stage")
            .success()
    );
    checkpoint(root);
    let lists = root.join(".linter/lists.toml");
    let before = fs::read(&lists).expect("allowances");
    assert!(String::from_utf8_lossy(&before).contains("missing_inventory_label"));
    if sparse {
        verify_held_write(
            root,
            "packages/demo/Cargo.toml",
            "DEMO",
            "profile.tests-conform",
        );
        return;
    }
    fs::remove_file(root.join("packages/demo/Cargo.toml")).expect("lose member");
    let output = cli::linter()
        .args(["burn", "--write", "--root"])
        .arg(root)
        .output()
        .expect("burn");
    let messages = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(messages.contains("packages/demo/Cargo.toml"), "{messages}");
    assert_eq!(fs::read(lists).expect("unchanged lists"), before);
}

/// One test of each area is unlabelled, one already carries a correct label,
/// and one carries a stale one, so a sweep must insert twice, repair once, and
/// leave one alone.
/// Build a two-package fixture workspace exercising all three areas.
fn fixture_workspace(root: &Path) {
    write(
        root,
        "Cargo.toml",
        "[workspace]\nmembers = [\".\", \"packages/demo\"]\n\n[package]\nname = \"example-fixture\"\n",
    );
    write(
        root,
        "src/lib.rs",
        "#[cfg(test)]\nmod tests {\n    /// Checks it.\n    #[test]\n    fn a_unit_test() {}\n}\n",
    );
    write(
        root,
        "src/tests/mod.rs",
        "/// \u{b4}test:crate:a-stale-name\u{b4}\n#[test]\nfn stale_label_carrier() {}\n",
    );
    write(
        root,
        "packages/demo/Cargo.toml",
        "[package]\nname = \"example-demo\"\n",
    );
    write(
        root,
        "packages/demo/tests/end_to_end.rs",
        "/// \u{b4}test:integration:already-right\u{b4}\n#[test]\nfn already_right() {}\n",
    );
}

fn checkpoint(root: &Path) {
    assert!(
        Command::new("git")
            .current_dir(root)
            .args(["init", "-q"])
            .status()
            .expect("initialise disposable Git repository")
            .success()
    );
    fs::write(root.join(".git/info/exclude"), ".linter/\n")
        .expect("exclude declarations from the code-only fixture");
    for args in [
        vec!["add", "."],
        vec![
            "-c",
            "user.name=Fixture",
            "-c",
            "user.email=fixture@example.org",
            "commit",
            "--allow-empty",
            "-qm",
            "fixture",
        ],
    ] {
        assert!(
            Command::new("git")
                .current_dir(root)
                .args(args)
                .status()
                .expect("clean fixture")
                .success()
        );
    }
}

fn follow(repair: &serde_json::Value, field: &str) -> serde_json::Value {
    let mut words = repair[field]
        .as_array()
        .expect("executable repair")
        .iter()
        .map(|word| word.as_str().expect("literal argument"));
    assert_eq!(words.next(), Some("superloop-lint"));
    let output = cli::linter().args(words).output().expect("execute repair");
    assert!(!output.stdout.is_empty(), "{repair} {field} {output:?}");
    assert!(matches!(output.status.code(), Some(0 | 3)), "{output:?}");
    serde_json::from_slice(&output.stdout).expect("command report")
}

/// Run the linter binary and return its exit code and parsed stdout.
fn run(arguments: &[&str], root: &Path) -> (Option<i32>, serde_json::Value) {
    ensure_fixture_surface(root);

    let output = cli::linter()
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("run the linter");

    let parsed = serde_json::from_slice(&output.stdout).unwrap_or(serde_json::Value::Null);

    (output.status.code(), parsed)
}

fn assert_elapsed_micros(report: &serde_json::Value) {
    assert!(
        report["elapsed_micros"].as_u64().is_some(),
        "the report carries a nonnegative elapsed_micros: {report}"
    );
}

/// Activate the profile exercised by a two-package check-and-fix fixture.
fn declare_fixture_profile(root: &Path, policy: &str) {
    ensure_fixture_surface(root);
    let policies =
        fs::read_to_string(root.join(".linter/policies.toml")).expect("fixture policies");
    let lists = fs::read_to_string(root.join(".linter/lists.toml")).expect("fixture lists");
    write(root, ".linter/policies.toml", &policies.replacen("policies = [", &format!(
        "policies = [{{ owner = \"PROJECTA\", policy = {policy:?} }}, {{ owner = \"DEMO\", policy = {policy:?} }},"
    ), 1));
    write(
        root,
        ".linter/lists.toml",
        &format!(
            "{lists}\n[PROJECTA.{policy:?}]\nallowances = []\n[DEMO.{policy:?}]\nallowances = []\n"
        ),
    );
}

fn assert_relative_previews(directory: &tempfile::TempDir, root: &Path) {
    for (cwd, input) in [(root, "."), (directory.path(), "-reader's copy")] {
        let diagnostic = cli::linter()
            .current_dir(cwd)
            .args(["check", &format!("--root={input}")])
            .output()
            .expect("relative check");
        let report: serde_json::Value =
            serde_json::from_slice(&diagnostic.stdout).expect("relative report");
        let words = report["findings"][0]["repair"]["preview_argv"]
            .as_array()
            .expect("preview")
            .iter()
            .map(|word| word.as_str().expect("argument"))
            .collect::<Vec<_>>();
        let mut expected = vec!["superloop-lint", "fix"];
        if input != "." {
            expected.push("--root=-reader's copy");
        }
        expected.extend(["--profile", "test"]);
        assert_eq!(words, expected);
        let message = report["findings"][0]["message"]
            .as_str()
            .expect("shell instruction");
        let (shell, _) = message
            .split_once("Preview with ")
            .expect("preview command")
            .1
            .split_once(" and apply")
            .expect("end of command");
        let executable = std::path::Path::new(env!("CARGO_BIN_EXE_superloop-lint"));
        let mut search = vec![executable.parent().expect("binary directory").to_path_buf()];
        search.extend(std::env::split_paths(
            &std::env::var_os("PATH").expect("search path"),
        ));
        let preview = Command::new("sh")
            .current_dir(cwd)
            .env("PATH", std::env::join_paths(search).expect("shell path"))
            .args(["-c", shell])
            .output()
            .expect("relative preview");
        assert!(preview.status.success(), "{preview:?}");
        let rendered: serde_json::Value = serde_json::from_slice(&preview.stdout).expect("fix");
        assert_eq!(rendered["dry_run"], true);
        assert_eq!(rendered["inserted"], 1);
    }
}

/// Check, sweep, and check again leaves a tree clean and settled: the first
/// check counts what is missing, wrong and already right; the sweep inserts,
/// repairs and leaves alone exactly those; the second check passes; the author's
/// own line survives with the label indented to match; and a further sweep
/// changes nothing.
///
/// ´claim:cli:check-then-sweep-then-check-leaves-a-tree-clean-and-settled´
/// ´test:integration:a-fixture-package-tree-checks-and-then-fixes-clean´
#[test]
fn a_fixture_package_tree_checks_and_then_fixes_clean() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let child = directory.path().join("-reader's copy");
    fs::create_dir(&child).expect("quoted directory");
    let root = child.as_path();
    fixture_workspace(root);
    track(root);
    declare_fixture_profile(root, "profile.tests-conform");

    let (code, before) = run(&["check"], root);

    assert_eq!(code, Some(3), "the fixture wants labels");
    assert_eq!(before["profile"]["covered"], 3);
    assert_eq!(before["profile"]["by_area"]["unit"], 1);
    assert_eq!(before["profile"]["by_area"]["crate"], 1);
    assert_eq!(before["profile"]["by_area"]["integration"], 1);
    assert_eq!(
        before["profile"]["labelled"], 1,
        "one test is already right"
    );
    assert_eq!(
        before["profile"]["missing"], 1,
        "one test has no label at all"
    );
    assert_eq!(
        before["profile"]["wrong"], 1,
        "one test attests the wrong label"
    );

    let edit = &before["findings"][0]["repair"];
    assert_eq!(edit["kind"], "edit");
    checkpoint(root);
    assert_eq!(edit["argv"][3], root.to_str().expect("text root"));
    assert!(
        before["findings"][0]["message"]
            .as_str()
            .expect("message")
            .contains(r"reader'\''s copy")
    );
    assert_relative_previews(&directory, root);
    let preview = follow(edit, "preview_argv");
    assert_eq!(preview["dry_run"], true);
    let swept = follow(edit, "argv");
    assert_eq!(swept["dry_run"], false);
    assert_eq!(swept["inserted"], 1);
    assert_eq!(swept["repaired"], 1);
    assert_eq!(swept["unchanged"], 1);
    assert_eq!(swept["refused"], 0);

    let (code, after) = run(&["check"], root);

    assert_eq!(code, Some(0), "the sweep leaves the fixture clean: {after}");
    assert_eq!(after["profile"]["labelled"], 3);
    assert_eq!(after["profile"]["missing"], 0);
    assert_eq!(after["profile"]["wrong"], 0);

    let unit = fs::read_to_string(root.join("src/lib.rs")).expect("read");
    assert_eq!(
        unit,
        concat!(
            "#[cfg(test)]\nmod tests {\n",
            "    /// Checks it.\n    ///\n    /// \u{b4}test:unit:a-unit-test\u{b4}\n    #[test]\n    fn a_unit_test() {}\n}\n",
        ),
        "the author's line is preserved and the label indented with the attribute"
    );

    let (code, again) = run(
        &["fix", "--profile", "test", "--write", "--allow-dirty"],
        root,
    );

    assert_eq!(code, Some(0));
    assert_eq!(again["inserted"], 0, "the sweep is idempotent");
    assert_eq!(again["repaired"], 0);
    assert_eq!(again["unchanged"], 3);
}

fn protect_recorded_tests() {
    let dir = tempfile::tempdir().expect("project");
    let root = dir.path();
    fixture_workspace(root);
    track(root);
    declare_fixture_profile(root, "profile.tests-conform");
    let policy = "profile.tests-conform";
    let args = |mode| {
        run(
            &["burn", mode, "--owner", "PROJECTA", "--policy", policy],
            root,
        )
    };
    let list = root.join(".linter/lists.toml");
    let original = fs::read(&list).expect("empty rows");
    let (_, appended) = args("--append");
    let saved = fs::read(&list).expect("recorded tests");
    assert_ne!(saved, original, "{appended}");
    assert!(
        Command::new("git")
            .current_dir(root)
            .args(["add", "-f", ".linter"])
            .status()
            .expect("stage rules")
            .success()
    );
    checkpoint(root);
    let index = root.join(".git/index");
    fs::remove_file(&index).expect("omit index");
    for broken in [false, true] {
        if broken {
            fs::write(&index, b"broken index").expect("damage index");
        }
        let (exit, audit) = args("--audit");
        assert_ne!(exit, Some(0), "{audit}");
        let cause = if broken {
            "ls-files"
        } else {
            "no tracked file"
        };
        assert!(audit.to_string().contains(cause), "{audit}");
        assert!(!audit.to_string().contains("--write"), "{audit}");
        for mode in ["--append", "--write"] {
            let (code, response) = args(mode);
            assert_eq!(fs::read(&list).expect("preserved"), saved, "{mode}");
            assert_eq!(code, Some(1), "{response}");
        }
    }
}

/// Append admits current typed findings; repair exposes unused capacity; write removes it and a repeated write preserves bytes.
///
/// A generated allowance covers current debt and lowers after its repair.
///
/// ´claim:cli:generated-allowance-cli-converges-after-repair´
/// ´test:integration:generated-allowance-cli-converges-after-repair´
#[test]
fn generated_allowance_cli_converges_after_repair() {
    protect_recorded_tests();
    protect_member_lists(true);
    protect_member_lists(false);
    verify_manifest_absence();
    protect_sparse_code();
    let root = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(root.path());
    track(root.path());
    declare_fixture_profile(root.path(), "profile.tests-conform");
    let (before_code, before) = run(&["check"], root.path());
    assert_eq!(before_code, Some(3), "{before}");
    assert!(
        before["findings"]
            .as_array()
            .is_some_and(|rows| !rows.is_empty())
    );
    assert!(!before.to_string().contains("--append"));
    let (_, audit) = run(&["burn", "--audit"], root.path());
    assert!(audit.get("directions").is_none());
    assert_eq!(audit["repairs"][0]["kind"], "edit");
    let accept = &audit["repairs"][1];
    assert_eq!(accept["kind"], "accept", "{audit}");
    let append = follow(accept, "argv");
    assert_eq!(append["failures"], 0);
    assert!(
        append["targets"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| {
                row["added"]
                    .as_array()
                    .is_some_and(|changes| !changes.is_empty())
            }))
    );
    let (covered_code, covered) = run(&["check"], root.path());
    assert_eq!(covered_code, Some(0), "{covered}");
    let (fix_code, fix) = run(
        &["fix", "--profile", "test", "--write", "--allow-dirty"],
        root.path(),
    );
    assert_eq!(fix_code, Some(0), "{fix}");
    let (stale_code, stale) = run(&["check"], root.path());
    assert_eq!(stale_code, Some(3), "{stale}");
    let capacity = stale["findings"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["code"] == "unused_allowance_capacity")
        .expect("capacity");
    let repair = &capacity["repair"];
    assert_eq!(repair["kind"], "command");
    let write = follow(repair, "argv");
    assert_eq!(write["failures"], 0);
    let (settled_code, settled) = run(&["check"], root.path());
    assert_eq!(settled_code, Some(0), "{settled}");
    let lists = root.path().join(".linter/lists.toml");
    let bytes = fs::read(&lists).expect("settled lists");
    let (again_code, again) = run(&["burn", "--write"], root.path());
    assert_eq!(again_code, Some(0), "{again}");
    assert_eq!(again["failures"], 0);
    assert_eq!(fs::read(lists).expect("repeat lists"), bytes);
}

/// Selectors without a maintenance mode and unknown selected owners exit with usage status.
///
/// Maintenance selectors require a mode and name an admitted pair.
///
/// ´claim:cli:burn-selector-refusals-exit-usage´
/// ´test:integration:burn-selector-refusals-exit-usage´
#[test]
fn burn_selector_refusals_exit_usage() {
    let root = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(root.path());
    track(root.path());
    declare_fixture_profile(root.path(), "profile.tests-conform");
    for arguments in [
        &["burn", "--owner", "MISSING"][..],
        &["burn", "--append", "--owner", "MISSING"][..],
    ] {
        let (status, report) = run(arguments, root.path());
        assert_eq!(status, Some(2), "{arguments:?}: {report}");
        assert!(report.is_null());
    }
}

/// An unrestricted append admits a newly found SPDX path and exits without a remaining failure.
///
///
/// ´claim:cli:append-admits-spdx-path-without-remaining-failure´
/// ´test:integration:append-admits-spdx-path-without-remaining-failure´
#[test]
fn append_admits_spdx_path_without_remaining_failure() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\".\"]\n[package]\nname = \"spdx-fixture\"\n",
    );
    write(root.path(), "tools/run.sh", "echo demo\n");
    ensure_fixture_surface(root.path());
    let policies = fs::read_to_string(root.path().join(".linter/policies.toml")).expect("policies");
    write(
        root.path(),
        ".linter/policies.toml",
        &policies.replacen(
            "\npolicies = [",
            "\npolicies = [{ owner = \"PROJECTA\", policy = \"spdx.headers-conform\" }, ",
            1,
        ),
    );
    let lists = fs::read_to_string(root.path().join(".linter/lists.toml")).expect("lists");
    write(
        root.path(),
        ".linter/lists.toml",
        &format!("{lists}\n[PROJECTA.\"spdx.headers-conform\"]\npaths = []\n"),
    );
    write(
        root.path(),
        ".linter/policy-spdx.toml",
        "namespace = \"class.linter.policy.spdx\"\nversion = [1, 0, 0]\n[set.identifier]\ngpl = \"GPL-3.0-or-later\"\n[set.copyright]\nfixture = \"2026 Fixture contributors\"\n[owners.PROJECTA.identifier]\nexclude = []\npartitions = [{ name = \"all\", identifier = \"gpl\", pattern = '*VCHAR' }]\n[owners.PROJECTA.copyright]\nexclude = []\npartitions = [{ name = \"all\", copyright = \"fixture\", pattern = '*VCHAR' }]\n",
    );
    track(root.path());
    let output = cli::linter()
        .args(["burn", "--append", "--root"])
        .arg(root.path())
        .output()
        .expect("append");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap_or_default();
    assert_eq!(
        output.status.code(),
        Some(0),
        "{report}; {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(report["failures"], 0, "{report}");
    assert!(
        report["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .any(|target| target["policy"] == "spdx.headers-conform"
                && target["added"]
                    .as_array()
                    .is_some_and(|rows| !rows.is_empty())),
        "{report}"
    );
    verify_missing_listed_script(root.path());
    check_script_exclusion(root.path());
    #[cfg(unix)]
    {
        let list = root.path().join(".linter/lists.toml");
        let before = fs::read(&list).expect("read admitted rows");
        let source = root.path().join("tools/run.sh");
        fs::remove_file(&source).expect("remove original");
        assert!(
            Command::new("mkfifo")
                .arg(&source)
                .status()
                .expect("create pipe")
                .success()
        );
        let (code, answer) = run(&["burn", "--write"], root.path());
        assert_eq!(code, Some(3), "{answer}");
        assert!(answer.to_string().contains("named pipe"), "{answer}");
        assert_eq!(fs::read(list).expect("kept rows and reasons"), before);
    }
}

fn check_script_exclusion(root: &Path) {
    let policy = root.join(".linter/policy-spdx.toml");
    let list = root.join(".linter/lists.toml");
    let saved = fs::read(&list).expect("header rows");
    let active = fs::read_to_string(&policy).expect("header policy");
    fs::write(
        &policy,
        active.replace(
            "exclude = []",
            r#"exclude = [{name="script", pattern='%s"tools/run.sh"'}]"#,
        ),
    )
    .expect("exclude script");
    let (exit, report) = run(&["burn", "--write"], root);
    assert_eq!(exit, Some(0), "{report}");
    assert!(
        !fs::read_to_string(&list)
            .expect("rewritten")
            .contains("tools/run.sh")
    );
    fs::write(policy, active).expect("restore surface");
    fs::write(list, saved).expect("restore fixture");
}

fn verify_sparse_inventory(root: &Path) {
    let shape = root.join(".linter/shape.toml");
    let tracked = fs::read_to_string(&shape).expect("shape");
    fs::write(&shape, tracked.replace("git-tracked", "tracked-exclusive")).expect("exclusive");
    let (exit, held) = run(
        &[
            "burn",
            "--audit",
            "--owner",
            "PROJECTA",
            "--policy",
            "spdx.headers-conform",
        ],
        root,
    );
    assert_eq!(exit, Some(3), "{held}");
    assert_eq!(
        held["targets"][0]["coverage"], "evaluation_failed",
        "{held}"
    );
    let labels = maintain_pair(root, "--audit", "PROJECTA", "labels.mints-well-formed");
    assert_eq!(labels["targets"][0]["coverage"], "complete", "{labels}");
    let (exit, report) = run(&["check"], root);
    let text = report.to_string();
    assert_eq!(exit, Some(3), "{text}");
    assert!(text.contains("git sparse-checkout disable"), "{text}");
    assert!(!text.contains("git rm"), "{text}");
    for command in ["burn", "shape"] {
        let (exit, result) = run(&[command], root);
        assert_eq!(exit, Some(0), "{result}");
        assert!(result.is_object());
    }
    fs::write(shape, tracked).expect("restore universe");
}

fn verify_missing_listed_script(root: &Path) {
    write(
        root,
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\nversion = [1, 0, 0]\nuniverse = \"git-tracked\"\nignore = []\n",
    );
    let list = root.join(".linter/lists.toml");
    let before = fs::read(&list).expect("read admitted rows");
    let source = root.join("tools/run.sh");
    fs::remove_file(&source).expect("remove admitted source");
    for sparse in [false, true] {
        if sparse {
            assert!(
                Command::new("git")
                    .current_dir(root)
                    .args(["update-index", "--skip-worktree", "--", "tools/run.sh"])
                    .status()
                    .expect("mark sparse")
                    .success()
            );
        }
        let (code, answer) = run(&["check"], root);
        assert_eq!(code, Some(3), "{answer}");
        let findings = answer["findings"].as_array().expect("check findings");
        assert_eq!(findings.len(), 1, "{answer}");
        assert_eq!(findings[0]["code"], "traversal_failure", "{answer}");
        assert_eq!(findings[0]["path"], "tools/run.sh", "{answer}");
        if sparse {
            assert!(
                findings[0]["message"]
                    .as_str()
                    .expect("cause")
                    .contains("git sparse-checkout disable")
            );
        }
        if !sparse {
            let shape = root.join(".linter/shape.toml");
            let prior = fs::read_to_string(&shape).expect("shape");
            fs::write(&shape, prior.replace("git-tracked", "tracked-exclusive"))
                .expect("exclusive");
            let audit = maintain_pair(root, "--audit", "PROJECTA", "labels.mints-well-formed");
            assert_eq!(audit["targets"][0]["coverage"], "complete", "{audit}");
            fs::write(shape, prior).expect("restore declaration");
        }
        let (_, burn) = run(&["burn"], root);
        if sparse {
            assert!(!burn.to_string().contains("git rm"), "{burn}");
            let typed = maintain_pair(root, "--audit", "PROJECTA", "labels.mints-well-formed");
            assert_eq!(typed["targets"][0]["coverage"], "complete", "{typed}");
            verify_sparse_inventory(root);
        }
        assert_eq!(fs::read(&list).expect("held list"), before);
    }
    write(root, "tools/run.sh", "echo demo\n");
}

/// Through the command as through the library, the default dry run reports
/// what it would insert and leaves every file byte-for-byte as it was.
/// The fixture activates its owners' test profile so it belongs to the sweep.
///
/// (´claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing´)
/// ´test:integration:the-fix-command-writes-nothing-on-a-dry-run´
#[test]
fn the_fix_command_writes_nothing_on_a_dry_run() {
    let root = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(root.path());
    track(root.path());
    declare_fixture_profile(root.path(), "profile.tests-conform");

    let before = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");
    let (code, report) = run(&["fix", "--profile", "test"], root.path());
    let after = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");

    assert_eq!(code, Some(0));
    assert_eq!(report["dry_run"], true);
    assert_eq!(report["inserted"], 1, "it still counts what it would do");
    assert_eq!(before, after, "and leaves every file alone");
}

/// The sweep refuses to run over a tree carrying uncommitted changes and writes
/// nothing, so its edits always arrive as a diff a reviewer can read against a
/// clean baseline.
///
/// ´claim:cli:the-sweep-refuses-a-tree-with-uncommitted-changes´
/// ´test:integration:the-fix-command-refuses-a-dirty-tree´
#[test]
fn the_fix_command_refuses_a_dirty_tree() {
    let root = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(root.path());

    declare_fixture_profile(root.path(), "profile.tests-conform");
    checkpoint(root.path());
    let source = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");
    write(
        root.path(),
        "src/lib.rs",
        &format!("{source}\n// pending edit\n"),
    );
    let before = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");
    let (code, _report) = run(&["fix", "--profile", "test", "--write"], root.path());
    let after = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");

    assert_eq!(code, Some(1), "an unswept tree with changes is refused");
    assert_eq!(before, after, "and nothing is written");

    assert!(
        Command::new("git")
            .current_dir(root.path())
            .args(["add", "src/lib.rs"])
            .status()
            .expect("stage")
            .success()
    );
    write(root.path(), ".git/config", "[core]\nfsmonitor = true\n");
    let git = superloop_publication_profile::git(root.path());
    assert!(
        git.get_envs()
            .any(|(k, v)| k == "GIT_NO_LAZY_FETCH" && v == Some(std::ffi::OsStr::new("1")))
    );
    let query = superloop_publication_profile::git(root.path())
        .args(["config", "--get", "core.fsmonitor"])
        .output()
        .expect("monitor override");
    assert_eq!(query.stdout, b"false\n");
    write(
        root.path(),
        ".git/config",
        "[filter \"a=b\"]\nclean = cat\n",
    );
    assert!(superloop_lint::is_tree_dirty(root.path()).is_err());
    write(
        root.path(),
        ".git/config",
        "[filter \"media\"]\nclean = cat\nrequired = true\n",
    );
    write(root.path(), ".gitattributes", "*.rs filter=media\n");
    write(root.path(), "notes.txt", "unrelated");
    let (exit, report) = run(&["fix", "--profile", "test", "--write"], root.path());
    assert_eq!(exit, Some(0), "the index holds the original: {report}");
    assert_eq!(
        run(&["fix", "--profile", "test", "--write"], root.path()).0,
        Some(1)
    );
    assert_ne!(
        before,
        fs::read_to_string(root.path().join("src/lib.rs")).expect("sweep")
    );
}

/// Build a workspace of deficiency notices exercising the to-do sweep's cases.
///
/// One notice of each area is unlabelled, one already carries its derived label,
/// and one carries a stale one, so a sweep must write twice, rewrite once, and
/// leave one alone. One of the unlabelled notices carries the qualifier this
/// corpus already writes, and one stands after code as a trailing comment.
fn notice_workspace(root: &Path) {
    write(
        root,
        "Cargo.toml",
        "[workspace]\nmembers = [\".\", \"packages/demo\"]\n\n[package]\nname = \"example-fixture\"\n",
    );
    write(
        root,
        "src/lib.rs",
        "// TODO(ADR-T-016 2026-08-19): read the policy flag before deciding\n\
         // and then act on what it says.\n\
         pub const LIMIT: usize = 0; // FIXME: raise the limit once measured\n",
    );
    write(
        root,
        "src/tests/mod.rs",
        "// TODO \u{b4}todo:test:a-stale-name\u{b4}: cover the recovery path\n",
    );
    write(
        root,
        "packages/demo/Cargo.toml",
        "[package]\nname = \"example-demo\"\n",
    );
    write(
        root,
        "packages/demo/src/lib.rs",
        "// TODO \u{b4}todo:code:already-right\u{b4}: already right\n",
    );
}

/// The same cycle settles the notice profile: the check counts the labelled, the
/// unlabelled and the wrongly attested; the sweep writes, rewrites and leaves
/// alone exactly those; the qualifier, the continuation line and the code before
/// a trailing marker all stand; and a further sweep changes nothing.
///
/// (´claim:cli:check-then-sweep-then-check-leaves-a-tree-clean-and-settled´)
/// ´test:integration:a-fixture-notice-tree-checks-and-then-fixes-clean´
#[test]
fn a_fixture_notice_tree_checks_and_then_fixes_clean() {
    let root = tempfile::tempdir().expect("temporary directory");
    notice_workspace(root.path());
    track(root.path());
    declare_fixture_profile(root.path(), "profile.todos-conform");

    let (code, before) = run(&["check"], root.path());

    assert_eq!(
        code,
        Some(3),
        "the stale attestation fails from the first commit"
    );
    assert_eq!(before["todo"]["covered"], 4);
    assert_eq!(before["todo"]["by_area"]["code"], 3);
    assert_eq!(before["todo"]["by_area"]["test"], 1);
    assert_eq!(before["todo"]["labelled"], 1, "one notice is already right");
    assert_eq!(
        before["todo"]["unlabelled"], 2,
        "two are the register's family"
    );
    assert_eq!(
        before["todo"]["wrong"], 1,
        "one attests a label it does not derive"
    );

    let edit = &before["findings"][0]["repair"];
    assert_eq!(edit["kind"], "edit");
    checkpoint(root.path());
    let preview = follow(edit, "preview_argv");
    assert_eq!(preview["dry_run"], true);
    let swept = follow(edit, "argv");
    assert_eq!(swept["profile"], "todo");
    assert_eq!(swept["dry_run"], false);
    assert_eq!(swept["inserted"], 2);
    assert_eq!(swept["repaired"], 1);
    assert_eq!(swept["unchanged"], 1);
    assert_eq!(swept["refused"], 0);

    let (code, after) = run(&["check"], root.path());

    assert_eq!(code, Some(0), "the sweep leaves the fixture clean: {after}");
    assert_eq!(after["todo"]["labelled"], 4);
    assert_eq!(
        after["todo"]["unlabelled"], 0,
        "the register's family is empty"
    );
    assert_eq!(after["todo"]["wrong"], 0);

    let swept_source = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");
    assert_eq!(
        swept_source,
        concat!(
            "// TODO(ADR-T-016 2026-08-19) \u{b4}todo:code:read-the-policy-flag-before-deciding\u{b4}: ",
            "read the policy flag before deciding\n",
            "// and then act on what it says.\n",
            "pub const LIMIT: usize = 0; // FIXME \u{b4}todo:code:raise-the-limit-once-measured\u{b4}: ",
            "raise the limit once measured\n",
        ),
        "the qualifier, the continuation, and the code before a trailing marker all stand"
    );

    let (code, again) = run(
        &["fix", "--profile", "todo", "--write", "--allow-dirty"],
        root.path(),
    );

    assert_eq!(code, Some(0));
    assert_eq!(again["inserted"], 0, "the sweep is idempotent");
    assert_eq!(again["repaired"], 0);
    assert_eq!(again["unchanged"], 4);
    assert_eq!(again["files_changed"], 0);
}

/// A notice's ownership citation remains resolvable through check and fix while
/// neither its target nor its owner becomes part of the derived notice name.
///
/// # Panics
/// Panics only if fixture IO fails or the executable violates the ownership slot.
///
/// ´claim:todo:ownership-survives-check-and-fix´
/// ´test:integration:todo-ownership-survives-check-and-fix´
#[test]
fn todo_ownership_survives_check_and_fix() {
    let root = tempfile::tempdir().expect("fixture");
    notice_workspace(root.path());
    let relative = "packages/demo/src/lib.rs";
    write(
        root.path(),
        relative,
        "// TODO ´todo:code:already-right´ (´todo:code:already-right´): already right\n// TODO (´todo:code:already-right´): repair the reader\n",
    );
    track(root.path());
    declare_fixture_profile(root.path(), "profile.todos-conform");
    let (code, before) = run(&["check"], root.path());
    assert_eq!(code, Some(3));
    assert_eq!(
        before["todo"]["wrong"], 1,
        "only the existing stale fixture: {before}"
    );
    let (code, swept) = run(
        &["fix", "--profile", "todo", "--write", "--allow-dirty"],
        root.path(),
    );
    assert_eq!(code, Some(0), "{swept}");
    let source = fs::read_to_string(root.path().join(relative)).expect("rewritten notice");
    // Expected output.
    assert_eq!(
        source,
        "// TODO ´todo:code:already-right´ (´todo:code:already-right´): already right\n// TODO ´todo:code:repair-the-reader´ (´todo:code:already-right´): repair the reader\n"
    );
    let (code, after) = run(&["check"], root.path());
    assert_eq!(code, Some(0), "{after}");
    assert_eq!(after["todo"]["wrong"], 0);
    let (code, again) = run(
        &["fix", "--profile", "todo", "--write", "--allow-dirty"],
        root.path(),
    );
    assert_eq!(code, Some(0), "{again}");
    assert_eq!(again["files_changed"], 0);
}

/// The notice sweep reports its mode truthfully: without `--write` it counts
/// what it would change and leaves every file alone, while with `--write` it
/// reports a write and applies the changes.
/// The fixture activates its owners' todo profile so it belongs to the sweep.
///
/// (´claim:fix:a-dry-run-counts-what-it-would-do-and-writes-nothing´)
/// ´test:integration:the-todo-sweep-writes-nothing-on-a-dry-run´
#[test]
fn the_todo_sweep_writes_nothing_on_a_dry_run() {
    let root = tempfile::tempdir().expect("temporary directory");
    notice_workspace(root.path());
    track(root.path());
    declare_fixture_profile(root.path(), "profile.todos-conform");

    let before = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");
    let (code, report) = run(&["fix", "--profile", "todo"], root.path());
    let after = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");

    assert_eq!(code, Some(0));
    assert_eq!(report["dry_run"], true);
    let preview = report["files"].clone();
    assert_eq!(
        preview,
        serde_json::json!(["src/lib.rs", "src/tests/mod.rs"])
    );
    assert_eq!(report["inserted"], 2, "it still counts what it would do");
    assert_eq!(before, after, "and leaves every file alone");

    let (code, report) = run(
        &["fix", "--profile", "todo", "--write", "--allow-dirty"],
        root.path(),
    );
    let written = fs::read_to_string(root.path().join("src/lib.rs")).expect("read");

    assert_eq!(code, Some(0));
    assert_eq!(report["dry_run"], false);
    assert_eq!(report["files"], preview);
    assert_ne!(before, written, "and the write mode applies its changes");
}

/// The burn list of one fixture tree: prose under its documentation and comments
/// under its sources.
fn fixture_burn_list() -> BurnList {
    BurnList::new(
        "section references",
        Shape::Legacy(&[LegacyRule::SectionNumber]),
        vec![PathBuf::from("docs")],
        vec![PathBuf::from("src")],
    )
}

/// The ratchet a fixture declares, in the rows the canonical list carries.
fn declared(rows: &[(&str, usize)]) -> Vec<RegisterRow> {
    rows.iter()
        .map(|(path, count)| {
            RegisterRow::new(*path, *count, Location::new(".linter/lists.toml", "", 0))
        })
        .collect()
}

/// Census a fixture tree and judge its declared ratchet, as the check does.
fn ratchet(root: &Path, list: &BurnList, rows: &[(&str, usize)]) -> Vec<&'static str> {
    let plan = plan(root);
    let (taken, census_findings) = census(
        root,
        list,
        plan.topology().corpus(),
        plan.topology().partition().attribution(),
    );

    assert_eq!(codes(&census_findings), Vec::<&str>::new());

    codes(&verify(list, &taken, &declared(rows)))
}

/// The ratchet binds in both directions: the census as found passes, one more
/// reference fails as growth with the new occurrence named, and one fewer fails
/// as a stale row until the list falls with it. A file losing its last reference
/// leaves the list rather than standing at zero.
///
/// ´claim:burn:the-ratchet-fails-on-growth-and-on-a-list-that-overstates´
/// ´test:integration:a-burn-list-fails-on-growth-and-on-a-stale-row´
#[test]
fn a_burn_list_fails_on_growth_and_on_a_stale_row() {
    let root = tempfile::tempdir().expect("temporary directory");
    let list = fixture_burn_list();

    write(
        root.path(),
        "docs/note.md",
        "As §10.3 requires, and §6.1 too.\n",
    );
    write(root.path(), "src/lib.rs", "//! Per §4.2.\nfn f() {}\n");
    track(root.path());

    let held = [("docs/note.md", 2), ("src/lib.rs", 1)];

    assert_eq!(
        ratchet(root.path(), &list, &held),
        Vec::<&str>::new(),
        "the census as found is the ratchet, so the gate is clean"
    );

    // Growth: one more reference than the list accounts for.
    write(
        root.path(),
        "docs/note.md",
        "As §10.3 requires, and §6.1 too, and §7.4.\n",
    );
    assert_eq!(
        ratchet(root.path(), &list, &held),
        ["burn_list_growth"],
        "adding a section reference anywhere fails"
    );

    // And the finding names the occurrence that took the file over.
    let plan = plan(root.path());
    let (grown, _findings) = census(
        root.path(),
        &list,
        plan.topology().corpus(),
        plan.topology().partition().attribution(),
    );
    let rendered: Vec<String> = verify(&list, &grown, &declared(&held))
        .iter()
        .map(ToString::to_string)
        .collect();

    assert!(
        rendered
            .iter()
            .any(|finding| finding.contains("§7.4") && finding.contains("docs/note.md")),
        "the growth names the new occurrence: {rendered:#?}"
    );

    // Shrinkage: fewer references than the list accounts for, and the list is
    // stale until it falls with them.
    write(root.path(), "docs/note.md", "As §10.3 requires.\n");
    assert_eq!(
        ratchet(root.path(), &list, &held),
        ["stale_burn_entry"],
        "removing a section reference fails until the list shrinks"
    );

    assert_eq!(
        ratchet(
            root.path(),
            &list,
            &[("docs/note.md", 1), ("src/lib.rs", 1)]
        ),
        Vec::<&str>::new(),
        "and passes once the list shrinks with it"
    );

    // A file that loses its last reference leaves the list outright.
    write(root.path(), "docs/note.md", "No reference at all.\n");
    assert_eq!(
        ratchet(
            root.path(),
            &list,
            &[("docs/note.md", 1), ("src/lib.rs", 1)]
        ),
        ["stale_burn_entry"]
    );
    assert_eq!(
        ratchet(root.path(), &list, &[("src/lib.rs", 1)]),
        Vec::<&str>::new(),
        "the emptied file leaves the list rather than standing at zero"
    );
}

/// Root rows are refused only when workspace ownership supplies structural
/// reach, including a root-owned member under a virtual manifest.
///
/// # Panics
///
/// Panics only if fixture IO fails or the binary violates the root-reach contract.
///
/// ´claim:layers:structural-root-rows-are-refused´
/// ´test:integration:structural-root-rows-are-refused´
#[test]
fn structural_root_rows_are_refused() {
    let root = tempfile::tempdir().expect("temporary directory");
    let owners = r#"root_owner = "ROOT"
owners = ["ROOT", "LEAF"]
may_cite = [{ owner = "LEAF", target = "ROOT" }]
partitions = [
  { name = "root", owner = "ROOT", pattern = '%s".linter" [ "/" *VCHAR ] / %s"Cargo.toml" / %s"src" [ "/" *VCHAR ]' },
  { name = "leaf", owner = "LEAF", pattern = '%s"leaf" [ "/" *VCHAR ]' },
]
"#;
    declare(
        root.path(),
        owners,
        "environments = []\n",
        "policies = []\n",
        "",
    );
    let virtual_manifest = "[workspace]\nmembers = [\"leaf\"]\n";
    write(
        root.path(),
        "Cargo.toml",
        &format!(
            "{}[package]\nname = \"example-root\"\nversion = \"0.1.0\"\n",
            virtual_manifest.replace("[\"leaf\"]", "[\".\", \"leaf\"]")
        ),
    );
    write(root.path(), "src/lib.rs", "");
    write(
        root.path(),
        "leaf/Cargo.toml",
        "[package]\nname = \"example-leaf\"\nversion = \"0.1.0\"\n",
    );
    write(root.path(), "leaf/src/lib.rs", "");
    track(root.path());
    let check = || programme_command(root.path(), &["check"]);
    let refused = || {
        let output = check();
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(output.stdout, [] as [u8; 0]);
        let stderr = String::from_utf8(output.stderr).expect("diagnostic");
        assert!(stderr.contains("may_cite: LEAF : ROOT"), "{stderr}");
        assert!(
            stderr.contains("crate-bearing root structurally"),
            "{stderr}"
        );
    };
    refused();
    declare(
        root.path(),
        &owners.replace(
            "may_cite = [{ owner = \"LEAF\", target = \"ROOT\" }]",
            "may_cite = []",
        ),
        "environments = []\n",
        "policies = []\n",
        "",
    );
    let output = check();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    // With no root-owned package the explicit edge is a real permission.
    write(root.path(), "Cargo.toml", virtual_manifest);
    declare(
        root.path(),
        owners,
        "environments = []\n",
        "policies = []\n",
        "",
    );
    let output = check();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    // A physical root package is not required: ownership of a member suffices.
    declare(
        root.path(),
        &owners.replace("owner = \"LEAF\", pattern", "owner = \"ROOT\", pattern"),
        "environments = []\n",
        "policies = []\n",
        "",
    );
    refused();
}

/// Catalogued burns subtract exact policy-local patterns from prose and code, including root censuses.
///
/// # Panics
/// Panics only if fixture IO fails or the binary violates the exclusion contract.
///
/// ´claim:burn:catalogued-burns-subtract-declared-patterns´
/// ´test:integration:catalogued-burns-subtract-declared-patterns´
#[test]
fn catalogued_burns_subtract_declared_patterns() {
    for (owner, policy, surface) in [
        (
            "PROJECTB",
            "legacy.section-references",
            r#"%s"content" [ "/" *VCHAR ]"#,
        ),
        ("PROJECTA", "legacy.section-references-repository", "*VCHAR"),
    ] {
        let root = tempfile::tempdir().expect("temporary directory");
        declare(
            root.path(),
            "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"PROJECTB\"]\n\
             partitions = [{ name = \"config\", owner = \"PROJECTA\", pattern = '%s\".linter\" [ \"/\" *VCHAR ]' }, \
             { name = \"content\", owner = \"PROJECTB\", pattern = '%s\"content\" [ \"/\" *VCHAR ]' }]\nmay_cite = []\n",
            "environments = []\n",
            &format!("policies = [{{ owner = \"{owner}\", policy = \"{policy}\" }}]\n"),
            &format!("[{owner}.\"{policy}\"]\npath_counts = []\n"),
        );
        let path = root.path().join(".linter/policy-burn.toml");
        let source = format!(
            "namespace = \"class.linter.policy.{policy}\"\nversion = [1, 0, 0]\n\n[owners.{owner}]\nprose = '{surface}'\ncode = '{surface}'\n"
        );
        fs::write(&path, &source).expect("policy");
        for (file, text) in [
            ("content/omit/debt.md", "Per §1.\n"),
            ("content/omit/debt.rs", "//! Per §2.\n"),
            ("content/omit-neighbor.rs", "//! Per §3.\n"),
            ("content/keep.md", "Per §4.\n"),
        ] {
            write(root.path(), file, text);
        }
        track(root.path());
        let family_name = if policy.ends_with("-repository") {
            "section-sign references (repository)"
        } else {
            "section-sign references"
        };
        let (status, report) = run(&["burn"], root.path());
        assert_eq!(status, Some(3), "unregistered debt: {report}");
        let family = report["families"]
            .as_array()
            .expect("families")
            .iter()
            .find(|family| family["family"] == family_name)
            .expect("active family");
        assert_eq!(family["occurrences"], 4, "{report}");
        let exclude = r#"%s"content/omit" [ "/" *VCHAR ]"#;
        fs::write(&path, format!("{source}exclude = '{exclude}'\n")).expect("exclude");
        let (status, report) = run(&["burn"], root.path());
        assert_eq!(status, Some(3), "remaining debt: {report}");
        let family = report["families"]
            .as_array()
            .expect("families")
            .iter()
            .find(|family| family["family"] == family_name)
            .expect("active family");
        assert_eq!(family["occurrences"], 2, "{report}");
        assert_eq!(family["files_scanned"], 2, "{report}");
        assert_eq!(family["excluded"], serde_json::json!([exclude]));
        let paths: Vec<_> = family["rows"]
            .as_array()
            .expect("rows")
            .iter()
            .map(|row| row["path"].as_str().expect("path"))
            .collect();
        assert_eq!(paths, ["content/keep.md", "content/omit-neighbor.rs"]);
        for invalid in ["exclude = 7\n", "exclude = 'unknown-rule'\n"] {
            fs::write(&path, format!("{source}{invalid}")).expect("invalid exclude");
            let output = programme_command(root.path(), &["burn"]);
            assert_eq!(output.status.code(), Some(1));
            assert_eq!(output.stdout, [] as [u8; 0]);
            let error = String::from_utf8_lossy(&output.stderr);
            assert!(
                error.contains(&format!("owners.{owner}.exclude")),
                "{error}"
            );
        }
    }
}

/// The burn command reports and writes nothing unless asked: every adopted
/// family is registered at its census, none is rewritten, and the trees excluded
/// from each census are named in the report rather than left to be remembered.
///
/// ´claim:cli:the-burn-command-reports-and-writes-nothing-by-default´
/// ´test:integration:the-burn-command-emits-json-and-writes-nothing-by-default´
#[test]
fn the_burn_command_emits_json_and_writes_nothing_by_default() {
    let root = tempfile::tempdir().expect("temporary directory");

    // A tree with nothing for any family to count. What is being read here is
    // the report and the mutation, and a census at zero says both without
    // pinning a population: the run either emits its object and leaves the tree
    // alone or it does not.
    // A census looks where the corpus says it does, and it says so in the
    // document of the policy that activates it, so every family's surface is
    // declared here rather than remembered by the binary. What it never reads is
    // derived from the same declaration and written down nowhere: the checker's
    // own share, and for a repository-scoped family the shares whose owners hold
    // the per-owner sibling of its program.
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"PROJECTB\", \"SUPERLOOPLINT\"]\n\
         partitions = [{ name = \"declared-surface\", owner = \"PROJECTA\", pattern = '%s\".linter\" [ \"/\" *VCHAR ]' }, \
         { name = \"project-b-package\", owner = \"PROJECTB\", pattern = '%s\"packages/project-b\" [ \"/\" *VCHAR ]' }, \
         { name = \"linter-package\", owner = \"SUPERLOOPLINT\", pattern = '%s\"packages/superloop-lint\" [ \"/\" *VCHAR ]' }]\n\
         may_cite = []\n",
        "environments = []\n",
        &censused_policies(),
        &censused_lists(),
    );

    for (domain, owner, prose, code) in CENSUS_SURFACES {
        let mut text = format!(
            "namespace = \"class.linter.policy.{domain}\"\nversion = [1, 0, 0]\n\n[owners.{owner}]\n"
        );

        for (key, pattern) in [("prose", prose), ("code", code)] {
            if !pattern.is_empty() {
                let _ignored = writeln!(text, "{key} = '{pattern}'");
            }
        }

        writeln!(text, "exclude = '%s\"omitted\" [ \"/\" *VCHAR ]'").expect("pattern");
        write(
            root.path(),
            &format!(".linter/policy-{}.toml", domain.replace('.', "-")),
            &text,
        );
    }

    track(root.path());
    let before = tree(root.path());
    let (code, report) = run(&["burn"], root.path());

    assert_eq!(
        code,
        Some(0),
        "a census the ratchet accounts for exits clean: {report}"
    );
    assert!(
        report.get("schema").is_none(),
        "the burn report states no version of itself"
    );
    assert_eq!(report["write"], false);
    assert_eq!(report["lowered"], false);
    assert_eq!(report["failures"], 0);

    let families = report["families"].as_array().expect("families");

    assert!(!families.is_empty(), "every adopted family is reported");

    for family in families {
        assert_eq!(
            family["occurrences"], family["registered"],
            "{} is registered at its census",
            family["family"]
        );
        assert!(
            family["excluded"]
                .as_array()
                .expect("exclusions")
                .contains(&serde_json::json!(r#"%s"omitted" [ "/" *VCHAR ]"#))
        );
        assert!(
            family["excluded"]
                .as_array()
                .expect("exclusions")
                .contains(&serde_json::json!("SUPERLOOPLINT")),
            "{} keeps the checker's derived share beside the declared pattern",
            family["family"]
        );
        assert_eq!(family["kept"], 0);
        assert_eq!(family["owed"], family["registered"]);
        assert!(
            !family["excluded"]
                .as_array()
                .expect("exclusions")
                .is_empty(),
            "{} names the trees it does not read rather than leaving them to be remembered",
            family["family"]
        );
    }

    assert_eq!(
        tree(root.path()),
        before,
        "a default run writes not one byte"
    );
}

/// A family with kept and unkept rows retains their full registered count
/// while reporting the two parts, and the check report sums each part across
/// two families.
///
/// # Panics
///
/// Panics only if the temporary fixture cannot be read, written, executed, or parsed.
///
/// ´claim:cli:kept-and-owed-counts-sum-across-families´
/// ´test:integration:kept-and-owed-counts-sum-across-families´
#[test]
fn kept_and_owed_counts_sum_across_families() {
    let root = characterization_census_fixture();
    let path = root.path().join(".linter/lists.toml");
    let lists = fs::read_to_string(&path).expect("the lists");
    let lists = lists.replacen(
        "path_counts = [\n  { path = \"packages/project-b/docs/debt.md\", maximum = 1 },\n]",
        "path_counts = [\n  { path = \"packages/project-b/docs/debt.md\", maximum = 1, kept = \"printed text\" },\n  { path = \"packages/project-b/docs/other.md\", maximum = 2 },\n]",
        1,
    );
    let lists = lists.replacen(
        "[PROJECTB.\"legacy.record-references\"]\npath_counts = []",
        "[PROJECTB.\"legacy.record-references\"]\npath_counts = [\n  { path = \"packages/project-b/docs/debt.md\", maximum = 4, kept = \"machine input\" },\n]",
        1,
    );
    fs::write(path, lists).expect("the revised lists");

    let (_code, report) = run(&["check"], root.path());
    let families = report["burn"]["families"]
        .as_array()
        .expect("burn families");
    let first = families
        .iter()
        .find(|family| family["registered"] == 3)
        .expect("the family with two rows");
    assert_eq!(first["kept"], 1);
    assert_eq!(first["owed"], 2);
    assert_eq!(first["registered"].as_u64(), Some(3));
    assert_eq!(first["kept"].as_u64(), Some(1));
    assert_eq!(first["owed"].as_u64(), Some(2));

    let second = families
        .iter()
        .find(|family| family["registered"] == 4)
        .expect("the second family");
    assert_eq!(second["kept"], 4);
    assert_eq!(second["owed"], 0);
    assert_eq!(report["burn"]["kept"], 5);
    assert_eq!(report["burn"]["owed"], 2);

    let (_code, burn) = run(&["burn"], root.path());
    let burn_families = burn["families"].as_array().expect("burn families");
    let burn_first = burn_families
        .iter()
        .find(|family| family["registered"] == 3)
        .expect("the first burn family");
    assert_eq!(burn_first["kept"], 1);
    assert_eq!(burn_first["owed"], 2);
}

/// A lowering write over empty declared lists has no ceiling to lower: growth
/// in two files remains a finding for each file, and only append may record it.
/// The declaration and the rest of the tree retain their bytes.
///
/// ´claim:cli:the-burn-write-lowers-nothing-from-an-empty-declaration-and-keeps-growth´
/// ´test:integration:the-burn-write-lowers-nothing-from-an-empty-declaration-and-keeps-growth´
#[test]
fn the_burn_write_lowers_nothing_from_an_empty_declaration_and_keeps_growth() {
    let root = tempfile::tempdir().expect("temporary directory");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"PROJECTB\", \"SUPERLOOPLINT\"]\n\
         partitions = [{ name = \"declared-surface\", owner = \"PROJECTA\", pattern = '%s\".linter\" [ \"/\" *VCHAR ]' }, \
         { name = \"project-b-package\", owner = \"PROJECTB\", pattern = '%s\"packages/project-b\" [ \"/\" *VCHAR ]' }, \
         { name = \"linter-package\", owner = \"SUPERLOOPLINT\", pattern = '%s\"packages/superloop-lint\" [ \"/\" *VCHAR ]' }]\n\
         may_cite = []\n",
        "environments = []\n",
        &censused_policies(),
        &censused_lists().replace("\n[", "\n\n["),
    );

    for (domain, owner, prose, code) in CENSUS_SURFACES {
        let mut text = format!(
            "namespace = \"class.linter.policy.{domain}\"\nversion = [1, 0, 0]\n\n[owners.{owner}]\n"
        );

        for (key, pattern) in [("prose", prose), ("code", code)] {
            if !pattern.is_empty() {
                let _ignored = writeln!(text, "{key} = '{pattern}'");
            }
        }

        write(
            root.path(),
            &format!(".linter/policy-{}.toml", domain.replace('.', "-")),
            &text,
        );
    }

    let paths = [
        "packages/project-b/docs/one.md",
        "packages/project-b/docs/two.md",
    ];
    for path in paths {
        write(root.path(), path, "The retired locator is §1.\n");
    }
    track(root.path());

    let lists_path = root.path().join(".linter/lists.toml");
    let before_lists = fs::read(&lists_path).expect("declared lists");
    let before_tree = tree(root.path());
    let (code, report) = run(&["burn", "--write"], root.path());

    assert_eq!(code, Some(3), "growth remains a failure: {report}");
    assert_eq!(report["operation"], "write");
    let growth: Vec<&serde_json::Value> = report["targets"]
        .as_array()
        .expect("targets")
        .iter()
        .flat_map(|target| target["growth"].as_array().into_iter().flatten())
        .collect();
    assert_eq!(
        growth.len(),
        paths.len(),
        "one finding per holding file: {report}"
    );
    for (finding, path) in growth.iter().zip(paths) {
        assert_eq!(finding["identity"]["path"], path);
        assert_eq!(finding["previous"], 0);
        assert_eq!(finding["observed"], 1);
    }
    assert_eq!(fs::read(&lists_path).expect("declared lists"), before_lists);
    assert_eq!(
        tree(root.path()),
        before_tree,
        "the whole tree keeps its bytes"
    );

    assert_eq!(report["before_lists_sha256"], report["after_lists_sha256"]);
}

/// The burn command reports its wall time in the result object, matching the
/// judging commands that decide a corpus verdict.
///
/// # Panics
///
/// Panics only when the temporary fixture cannot be created, written, tracked,
/// executed, or parsed.
///
/// ´claim:cli:the-burn-command-reports-elapsed-micros´
/// ´test:integration:the-burn-command-reports-elapsed-micros´
#[test]
fn the_burn_command_reports_elapsed_micros() {
    let root = characterization_census_fixture();

    let (code, report) = run(&["burn"], root.path());

    assert_eq!(code, Some(0), "the census matches its registers: {report}");
    assert_elapsed_micros(&report);
}

/// Public-pack mode reads the outside-tree document when the declared local
/// document is absent, reports the supplied path and external source kind, and
/// uses its modes to find public occurrences with their file and line while
/// preserving the policy-local exclusion.
///
/// ´claim:burn:public-pack-mode-reports-and-uses-its-effective-external-input´
/// ´test:integration:the-external-document-in-public-pack-mode-is-honored-and-its-path-reported´
#[test]
fn the_external_document_in_public_pack_mode_is_honored_and_its_path_reported() {
    let (root, _verifier, input) = public_pack_fixture();
    let output = run_public_pack(root.path(), &input);

    assert_eq!(
        output.status.code(),
        Some(3),
        "the public hits fail the check"
    );
    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("the superloop-pack check report");
    let families = report["burn"]["families"]
        .as_array()
        .expect("the burn family reports");
    let family = families
        .iter()
        .find(|family| family["family"] == "public-pack values")
        .expect("the external-value family");

    assert!(report["public_pack"].as_bool().expect("the mode flag"));
    assert_eq!(family["declared"], 2);
    assert_eq!(family["mode"]["substring"], 1);
    assert_eq!(family["mode"]["identifier"], 1);
    assert_eq!(family["source"], input.to_string_lossy().as_ref());
    assert_eq!(family["source_kind"], "external");
    assert_eq!(
        family["excluded"],
        serde_json::json!([r#"%s"local" [ "/" *VCHAR ]"#])
    );
    assert_eq!(family["occurrences"], 2);
    assert_eq!(family["rows"][0]["path"], "docs/guide.md");
    assert_eq!(family["rows"][0]["count"], 2);

    let growth = report["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|finding| finding["code"] == "burn_list_growth")
        .expect("the public hit");
    assert_eq!(growth["location"]["path"], "docs/guide.md");
    assert_eq!(growth["location"]["line"], 2);
}

fn report_without_elapsed_suffix(stdout: &[u8]) -> Vec<u8> {
    let text = std::str::from_utf8(stdout).expect("report stdout is UTF-8");

    assert_eq!(
        text.matches(",\"elapsed_micros\":").count(),
        1,
        "the report has exactly one elapsed_micros key: {text}"
    );

    let text = text.strip_suffix('\n').expect("report ends with newline");
    let body = text.strip_suffix('}').expect("report is a JSON object");
    let (report, elapsed) = body
        .rsplit_once(",\"elapsed_micros\":")
        .expect("elapsed_micros is serialized last");

    assert!(
        !elapsed.is_empty() && elapsed.bytes().all(|byte| byte.is_ascii_digit()),
        "elapsed_micros suffix is decimal digits: {text}"
    );

    let mut without_elapsed = String::with_capacity(report.len() + 2);
    without_elapsed.push_str(report);
    without_elapsed.push_str("}\n");
    without_elapsed.into_bytes()
}

/// Two superloop-pack checks over the same immutable tree and verifier input emit
/// identical JSON payloads after eliding the wall-time field, so neither
/// filesystem order nor value matching introduces report drift.
///
/// ´claim:report:public-pack-reports-are-byte-deterministic´
/// ´test:integration:two-runs-over-the-same-tree-produce-payload-identical-reports´
#[test]
fn two_runs_over_the_same_tree_produce_payload_identical_reports() {
    let (root, _verifier, input) = public_pack_fixture();
    let first = run_public_pack(root.path(), &input);
    let second = run_public_pack(root.path(), &input);

    assert_eq!(first.status.code(), Some(3));
    assert_eq!(second.status.code(), Some(3));

    assert_eq!(
        report_without_elapsed_suffix(&first.stdout),
        report_without_elapsed_suffix(&second.stdout)
    );
}

/// Build an extracted-tree fixture and a separate verifier input.
fn public_pack_fixture() -> (tempfile::TempDir, tempfile::TempDir, PathBuf) {
    let root = tempfile::tempdir().expect("temporary public tree");
    let verifier = tempfile::tempdir().expect("temporary verifier directory");
    let input = verifier.path().join("example-burn.toml");

    write(
        root.path(),
        "docs/guide.md",
        "Fictional public guide.\nsagofink-loop is a derived name.\npreexample-loopsuffix is broad.\n",
    );
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"LOCAL\"]\n\
         partitions = [\
           { name = \"public-tree\", owner = \"PROJECTA\", pattern = '(%s\".linter\" [ \"/\" *VCHAR ] / %s\"docs\" [ \"/\" *VCHAR ])' },\
           { name = \"local-overlay\", owner = \"LOCAL\", pattern = '%s\"local\" [ \"/\" *VCHAR ]' }\
         ]\n\
         may_cite = []\n",
        "environments = []\n",
        "policies = [{ owner = \"PROJECTA\", policy = \"public-pack.values-absent\" }]\n",
        "[PROJECTA.\"public-pack.values-absent\"]\npath_counts = []\n",
    );
    write(
        root.path(),
        ".linter/policy-public-pack-values.toml",
        "namespace = \"class.linter.policy.public-pack.values-absent\"\n\
         version = [1, 0, 0]\n\
         \n\
         [owners.PROJECTA]\n\
         surface = \"*VCHAR\"\n\
         values = \"local/linter/example-burn.toml\"\n\
         exclude = '%s\"local\" [ \"/\" *VCHAR ]'\n",
    );
    fs::write(
        &input,
        "values = [\n\
         { value = \"sagofink\", match = \"identifier\" },\n\
         { value = \"example-loop\", match = \"substring\" },\n\
         ]\n",
    )
    .expect("the outside burn-value document");
    track(root.path());

    (root, verifier, input)
}

/// Run a check under the superloop-pack command-contract inputs.
fn run_public_pack(root: &Path, input: &Path) -> std::process::Output {
    cli::linter()
        .arg("--public-pack")
        .arg("--burn-input")
        .arg(input)
        .arg("check")
        .arg("--root")
        .arg(root)
        .output()
        .expect("run the superloop-pack check")
}

/// The censused families, by the domain whose document declares each surface.
///
/// Seven stand in project B's share and one is the to-do census over the
/// members, which is the root owner's; the last two are the repository-scoped
/// halves, which name the corpus entire and are the only ones a sibling
/// activation cuts anything out of. Three of the ten stand in a domain named for
/// the shape they read rather than for their own policy, because a census of a
/// shape belongs beside the declaration of that shape.
const CENSUS_SURFACES: [(&str, &str, &str, &str); 11] = [
    (
        "legacy.section-references",
        "PROJECTB",
        PROJECTB_PROSE,
        PROJECTB_CODE,
    ),
    (
        "legacy.record-references",
        "PROJECTB",
        PROJECTB_PROSE,
        PROJECTB_CODE,
    ),
    (
        "legacy.unprefixed-record-references",
        "PROJECTB",
        PROJECTB_PROSE,
        PROJECTB_CODE,
    ),
    ("legacy.tag-references", "PROJECTB", PROJECTB_PROSE, ""),
    (
        "references.scenarios",
        "PROJECTB",
        PROJECTB_PROSE,
        PROJECTB_CODE,
    ),
    (
        "references.divisions",
        "PROJECTB",
        PROJECTB_PROSE,
        PROJECTB_CODE,
    ),
    (
        "references.prefix-numbers",
        "PROJECTB",
        PROJECTB_PROSE,
        PROJECTB_CODE,
    ),
    ("legacy.todos", "PROJECTA", "", MEMBER_CODE),
    ("legacy.implementation", "PROJECTB", "", PROJECTB_CODE),
    (
        "legacy.section-references-repository",
        "PROJECTA",
        CORPUS_SURFACE,
        CORPUS_SURFACE,
    ),
    (
        "legacy.record-references-repository",
        "PROJECTA",
        CORPUS_SURFACE,
        CORPUS_SURFACE,
    ),
];

/// The prose tree project B's censuses walk in this fixture.
const PROJECTB_PROSE: &str = r#"%s"packages/project-b/docs" [ "/" *VCHAR ]"#;

/// The code tree project B's censuses walk in this fixture.
const PROJECTB_CODE: &str = r#"%s"packages/project-b/src" [ "/" *VCHAR ]"#;

/// The trees the to-do census walks, which are the members rather than one share.
const MEMBER_CODE: &str = r#"( %s"src" / %s"packages" ) [ "/" *VCHAR ]"#;

/// The corpus entire, which is how a repository-scoped census states its surface.
const CORPUS_SURFACE: &str = "*VCHAR";

/// The activations the ten censuses stand at, each at the owner whose debt it is.
fn censused_policies() -> String {
    let rows: Vec<String> = census_activations()
        .map(|(owner, policy)| format!("{{ owner = \"{owner}\", policy = \"{policy}\" }}"))
        .collect();

    format!(
        "policies = [{{ owner = \"PROJECTB\", policy = \"labels.mints-well-formed\" }}, {}]\n",
        rows.join(", ")
    )
}

/// The empty ratchet each of those activations carries, because an activation wants one.
fn censused_lists() -> String {
    census_activations().fold(
        String::from("[PROJECTB.\"labels.mints-well-formed\"]\nallowances = []\n"),
        |mut lists, (owner, policy)| {
            let _ignored = writeln!(lists, "[{owner}.\"{policy}\"]\npath_counts = []");
            lists
        },
    )
}

/// The owner and policy of each censused family, joined as the catalog joins them.
fn census_activations() -> impl Iterator<Item = (&'static str, &'static str)> {
    [
        ("PROJECTB", "legacy.section-references"),
        ("PROJECTB", "legacy.record-references"),
        ("PROJECTB", "legacy.unprefixed-record-references"),
        ("PROJECTB", "legacy.tag-references"),
        ("PROJECTB", "legacy.scenario-numbers"),
        ("PROJECTB", "legacy.division-names"),
        ("PROJECTB", "legacy.residual-litter"),
        ("PROJECTB", "legacy.todos"),
        ("PROJECTB", "legacy.implementation"),
        ("PROJECTA", "legacy.section-references-repository"),
        ("PROJECTA", "legacy.record-references-repository"),
    ]
    .into_iter()
}

/// Every file of a tree with its bytes, for the assertion that a run wrote none.
fn tree(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];

    while let Some(directory) = pending.pop() {
        for entry in fs::read_dir(&directory)
            .expect("read the fixture tree")
            .flatten()
        {
            let path = entry.path();

            if path.is_dir() {
                pending.push(path);
            } else {
                let held = fs::read(&path).expect("read a fixture file");

                found.push((path, held));
            }
        }
    }

    found.sort();
    found
}

/// Give legacy semantic fixtures an explicit, untracked declaration without
/// changing the tracked corpus they exercise.
fn ensure_fixture_surface(root: &Path) {
    if root.join(".linter").is_dir() {
        return;
    }

    if root.join("packages/demo").is_dir() {
        declare(
            root,
            "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"DEMO\"]\n\
             partitions = [\
               { name = \"fixture-root\", owner = \"PROJECTA\", pattern = '(%s\"Cargo.toml\" / %s\"README.md\" / %s\"adr\" [ \"/\" *VCHAR ] / %s\"docs\" [ \"/\" *VCHAR ] / %s\"src\" [ \"/\" *VCHAR ])' },\
               { name = \"demo-package\", owner = \"DEMO\", pattern = '%s\"packages/demo\" [ \"/\" *VCHAR ]' }\
             ]\n\
             may_cite = []\n",
            FIXTURE_ENVIRONMENTS,
            "policies = [\
               { owner = \"PROJECTA\", policy = \"labels.mints-well-formed\" },\
               { owner = \"DEMO\", policy = \"labels.mints-well-formed\" }\
             ]\nomitted_label_checks = [{ owners = [\"PROJECTA\", \"DEMO\"], policies = [\"labels.mints-unique\", \"labels.mints-kind-conform\", \"labels.citations-local-resolve\", \"labels.citations-import-form\", \"labels.citations-imported-resolve\", \"labels.citations-layer-conform\", \"labels.generated-regions-conform\"] }]\n",
            "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n\
             [DEMO.\"labels.mints-well-formed\"]\nallowances = []\n",
        );
    } else {
        declare(
            root,
            "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\n\
             partitions = [{ name = \"fixture\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\n\
             may_cite = []\n",
            FIXTURE_ENVIRONMENTS,
            "policies = [{ owner = \"PROJECTA\", policy = \"labels.mints-well-formed\" }, { owner = \"PROJECTA\", policy = \"labels.mints-unique\" }, { owner = \"PROJECTA\", policy = \"labels.citations-local-resolve\" }]\nomitted_label_checks = [{ owners = [\"PROJECTA\"], policies = [\"labels.mints-kind-conform\", \"labels.citations-import-form\", \"labels.citations-imported-resolve\", \"labels.citations-layer-conform\", \"labels.generated-regions-conform\"] }]\n",
            "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n[PROJECTA.\"labels.mints-unique\"]\nallowances = []\n[PROJECTA.\"labels.citations-local-resolve\"]\nallowances = []\n",
        );
    }
}

fn run_build_check(root: &Path, report: &Path, stamp: &Path) -> std::process::Output {
    run_build_check_with_filter(root, report, stamp, None)
}

fn run_build_check_with_filter(
    root: &Path,
    report: &Path,
    stamp: &Path,
    filter: Option<&str>,
) -> std::process::Output {
    let mut command = cli::linter();
    if let Some(filter) = filter {
        command.env("RUST_LOG", filter);
    }
    command
        .args(["check", "--root"])
        .arg(root)
        .arg("--write-report")
        .arg(report)
        .arg("--write-stamp")
        .arg(stamp)
        .output()
        .expect("run build-mode check")
}

use observation_support::{final_observation, stderr_records};

/// A completed direct check records entry, work and publication.
///
/// # Panics
/// Panics only if the fixture or executable fails its output contract.
/// ´claim:observation:check-covers-admission-and-publication´
/// ´test:integration:check-observation-covers-admission-and-publication´
#[test]
fn check_observation_covers_admission_and_publication() {
    let root = build_mode_fixture("## Head · `sec:fixture:head`\n\nCites (`sec:fixture:head`).\n");
    let output = cli::linter()
        .env("RUST_LOG", "info")
        .args(["check", "--root"])
        .arg(root.path())
        .output()
        .expect("direct check");
    assert_eq!(output.status.code(), Some(0), "{:?}", output.stderr);
    let observation = final_observation(&output);
    assert_eq!(observation["operation"], "check");
    assert_eq!(observation["coverage"]["entry"], "cli");
    assert_eq!(observation["coverage"]["end"], "semantic-publication");
    assert_eq!(observation["output"], "direct");
    assert_eq!(observation["publication"], "complete");
    assert_eq!(observation["exit_code"], 0);
    assert_eq!(
        observation_support::stage_by_path(&observation, &["check"])["name"],
        "check"
    );
    let stages = observation["stages"].as_array().expect("stages");
    assert_eq!(stages[0]["name"], "check");
    for name in [
        "startup.identity",
        "admission.arguments",
        "configuration.load",
        "plan.compile",
        "reader.prepare",
        "check.evaluate",
        "publication.result",
    ] {
        assert!(stages.iter().any(|stage| stage["name"] == name), "{name}");
    }
    let checks_run: u64 = stages
        .iter()
        .map(|stage| stage["counts"]["checks_run"].as_u64().unwrap_or(0))
        .sum();
    assert_eq!(checks_run, 11);
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("report");
    assert!(report["elapsed_micros"].is_number());

    assert!(
        stages
            .iter()
            .any(|stage| stage["name"] == "check.inventory.tests"
                && stage["policy"] == "profile.tests-conform")
    );
}

/// Tracing filters cannot hide the final observation on configuration refusal.
///
/// # Panics
/// Panics only if the fixture or executable fails its output contract.
/// ´claim:observation:check-observes-filters-and-configuration-refusal´
/// ´test:integration:check-observation-survives-filters-and-configuration-refusal´
#[test]
fn check_observation_survives_filters_and_configuration_refusal() {
    let root = tempfile::tempdir().expect("fixture");
    for filter in [
        None,
        Some("off"),
        Some("error"),
        Some("debug"),
        Some("superloop-lint-observation=off"),
        Some("superloop-lint-observation=trace"),
    ] {
        let mut command = cli::linter();
        if let Some(filter) = filter {
            command.env("RUST_LOG", filter);
        }
        let output = command
            .args(["check", "--root"])
            .arg(root.path())
            .output()
            .expect("refused check");
        assert_eq!(output.status.code(), Some(1));
        assert_eq!(output.stdout, b"");
        if filter == Some("error") {
            for record in stderr_records(&output)
                .into_iter()
                .filter(|record| record["kind"] != "observation")
            {
                assert!(record.get("span").is_none(), "{record}");
                assert!(record.get("spans").is_none(), "{record}");
            }
        }
        if filter == Some("superloop-lint-observation=trace") {
            assert!(stderr_records(&output).iter().all(|record| {
                record["kind"] == "observation" || record["target"] != "superloop-lint-observation"
            }));
        }
        let observation = final_observation(&output);
        assert_eq!(observation["publication"], "not-attempted");
        assert_eq!(
            observation["stages"]
                .as_array()
                .expect("stages")
                .last()
                .expect("last")["outcomes"]["refused"],
            1
        );
    }
    for (filter, debug, expect_debug) in [
        (None, true, true),
        (Some("warn"), true, false),
        (None, false, false),
    ] {
        let mut command = cli::linter();
        if let Some(filter) = filter {
            command.env("RUST_LOG", filter);
        }
        if debug {
            command.arg("--debug");
        }
        let output = command
            .args(["check", "--root"])
            .arg(root.path())
            .output()
            .expect("diagnostic filter check");
        let records = stderr_records(&output);
        let has_debug = records.iter().any(|record| {
            record["level"] == "DEBUG" && record["fields"]["code"] == "diagnostic_filter_ready"
        });
        assert_eq!(has_debug, expect_debug, "{filter:?} {debug}");
        assert!(records.iter().any(|record| record["level"] == "ERROR"));
        assert_eq!(final_observation(&output)["schema"], 2);
    }
}

/// A clean build check publishes stable report bytes and an empty, refreshed stamp.
///
/// # Panics
///
/// Panics only if the fixture cannot be written or the linter violates the stamp contract.
///
/// Witnesses (´[TOOLS-inv:output:observation-stays-out-of-build-artifacts]´).
/// ´claim:cli:a-clean-build-check-publishes-stable-report-bytes´
/// ´test:integration:a-clean-build-check-publishes-stable-report-bytes´
#[test]
fn a_clean_build_check_publishes_stable_report_bytes() {
    let root = build_mode_fixture("## Head · `sec:fixture:head`\n\nCites (`sec:fixture:head`).\n");
    let output = tempfile::tempdir().expect("output directory");
    let report = output.path().join("check.json");
    let stamp = output.path().join("check.stamp");
    let first = run_build_check(root.path(), &report, &stamp);
    assert_eq!(first.status.code(), Some(0), "{:?}", first.stderr);
    assert_eq!(first.stdout, b"");
    let first_observation = final_observation(&first);
    assert_eq!(first_observation["output"], "build");
    assert_eq!(first_observation["publication"], "complete");
    assert_eq!(fs::metadata(&stamp).expect("stamp").len(), 0);
    let bytes = fs::read(&report).expect("report");
    let modified = fs::metadata(&report)
        .expect("report metadata")
        .modified()
        .expect("mtime");
    std::thread::sleep(std::time::Duration::from_millis(20));
    let second = run_build_check_with_filter(root.path(), &report, &stamp, Some("off"));
    assert_eq!(second.status.code(), Some(0), "{:?}", second.stderr);
    assert_eq!(second.stdout, b"");
    let second_observation = final_observation(&second);
    assert_eq!(second_observation["output"], "build");
    assert_eq!(second_observation["publication"], "complete");
    assert_eq!(fs::read(&report).expect("second report"), bytes);
    assert_eq!(
        fs::metadata(&report)
            .expect("second metadata")
            .modified()
            .expect("mtime"),
        modified
    );
}

/// A completed check with findings writes a report but never a success stamp.
///
/// # Panics
///
/// Panics only if the fixture cannot be written or a failing check stamps success.
///
/// Witnesses (´[TOOLS-inv:output:observation-stays-out-of-build-artifacts]´).
/// ´claim:cli:a-failing-build-check-never-stamps-success´
/// ´test:integration:a-failing-build-check-never-stamps-success´
#[test]
fn a_failing_build_check_never_stamps_success() {
    let root =
        build_mode_fixture("## Head · `sec:fixture:head`\n\n## Again · `sec:fixture:head`\n");
    let output = tempfile::tempdir().expect("output directory");
    let report = output.path().join("check.json");
    let stamp = output.path().join("check.stamp");
    let result = run_build_check(root.path(), &report, &stamp);
    assert_eq!(result.status.code(), Some(3), "{:?}", result.stderr);
    assert!(report.exists());
    assert!(!stamp.exists());
    let observation = final_observation(&result);
    assert_eq!(observation["exit_code"], 3);
    assert_eq!(observation["publication"], "complete");
}

/// A stamp carrying foreign bytes is preserved and refused.
///
/// # Panics
///
/// Panics only if the fixture cannot be written or a foreign stamp is changed.
///
/// ´claim:cli:a-nonempty-build-stamp-is-preserved-and-refused´
/// ´test:integration:a-nonempty-build-stamp-is-preserved-and-refused´
#[test]
fn a_nonempty_build_stamp_is_preserved_and_refused() {
    let root = build_mode_fixture("## Head · `sec:fixture:head`\n");
    let output = tempfile::tempdir().expect("output directory");
    let report = output.path().join("check.json");
    let stamp = output.path().join("check.stamp");
    fs::write(&stamp, b"foreign").expect("foreign stamp");
    let result = run_build_check(root.path(), &report, &stamp);
    assert_eq!(result.status.code(), Some(1), "{:?}", result.stderr);
    assert_eq!(fs::read(&stamp).expect("foreign stamp"), b"foreign");
}

/// An incomplete pair and a write paired with check outputs are usage errors.
///
/// # Panics
///
/// Panics only if the subprocess cannot run or invalid arguments are admitted.
///
/// ´claim:cli:incomplete-and-writing-output-pairs-are-usage-errors´
/// ´test:integration:incomplete-and-writing-output-pairs-are-usage-errors´
#[test]
fn incomplete_and_writing_output_pairs_are_usage_errors() {
    let output = tempfile::tempdir().expect("output directory");
    let report = output.path().join("check.json");
    let lone = cli::linter()
        .args(["check", "--write-report"])
        .arg(&report)
        .output()
        .expect("lone report");
    assert_eq!(lone.status.code(), Some(2));
    let stamp = output.path().join("check.stamp");
    let single = cli::linter()
        .args(["check", "--write-stamp"])
        .arg(&stamp)
        .output()
        .expect("lone stamp");
    assert_eq!(single.status.code(), Some(2));
    for (report_path, stamp_path, option) in [
        (std::path::Path::new(""), stamp.as_path(), "--write-report"),
        (report.as_path(), std::path::Path::new(""), "--write-stamp"),
    ] {
        let output = cli::linter()
            .arg("check")
            .arg("--write-report")
            .arg(report_path)
            .arg("--write-stamp")
            .arg(stamp_path)
            .output()
            .expect("empty output path");
        assert_eq!(output.status.code(), Some(2));
        let stderr = String::from_utf8_lossy(&output.stderr);
        assert!(
            stderr.contains(&format!("The path for {option} is empty.")),
            "{stderr}"
        );
        assert!(!report.exists() && !stamp.exists());
    }
    for args in [
        vec!["project", "--write"],
        vec!["fmt"],
        vec!["assemble", "--write"],
    ] {
        let write = cli::linter()
            .args(&args)
            .arg("--write-report")
            .arg(&report)
            .arg("--write-stamp")
            .arg(&stamp)
            .output()
            .expect("writing pair");
        assert_eq!(write.status.code(), Some(2), "{args:?}");
    }
    assert!(!stamp.exists());
    let root = build_mode_fixture("A clean document.\n");
    let alias = run_build_check(root.path(), &report, &report);
    assert_eq!(alias.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&alias.stderr).contains("aliased checker outputs"));
    assert!(!report.exists());
    let retired_text = cli::linter()
        .args(["check", "--text"])
        .output()
        .expect("retired argument");
    assert_eq!(retired_text.status.code(), Some(2));
    assert_eq!(retired_text.stdout, [] as [u8; 0]);
    let usage = stderr_records(&retired_text)
        .into_iter()
        .find(|record| record["kind"] == "usage_error")
        .expect("JSON usage record");
    assert_eq!(usage["kind"], "usage_error");
    assert_eq!(usage["fields"]["clap_error_kind"], "unknown_argument");
    assert_eq!(final_observation(&retired_text)["operation"], "unadmitted");
    assert!(!report.exists());
}

/// A tree with no declaration directory refuses before command dispatch
/// with one addressed setup diagnostic and empty stdout.
///
/// ´claim:cli:an-absent-declaration-refuses-without-running-the-command´
/// ´test:integration:an-absent-declaration-refuses-without-running-the-command´
#[test]
fn an_absent_declaration_refuses_without_running_the_command() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "## Head · `sec:fixture:head`\n\nCites (`sec:fixture:head`).\n",
    );
    track(root.path());

    let output = cli::linter()
        .args(["check", "--root"])
        .arg(root.path())
        .output()
        .expect("run the linter");

    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");

    let records = stderr_records(&output);
    let refusals: Vec<_> = records
        .iter()
        .filter(|record| record["fields"]["kind"] == "the declared configuration is not a snapshot")
        .collect();
    let observation = final_observation(&output);
    assert_eq!(observation["operation"], "check");
    assert_eq!(observation["publication"], "not-attempted");
    assert_eq!(
        observation["stages"]
            .as_array()
            .expect("stages")
            .last()
            .expect("last")["name"],
        "configuration.load"
    );

    assert_eq!(refusals.len(), 1);
    let fields = &refusals[0]["fields"];
    assert_eq!(fields["file"], ".linter");
    assert_eq!(fields["repair"]["kind"], "edit");
    assert!(
        fields["repair"]["text"]
            .as_str()
            .is_some_and(|text| text.contains("check --help"))
    );
    assert!(fields["repair"].get("argv").is_none());
    assert_eq!(fields["refusal"], fields["message"]);
    let message = fields["message"].as_str().expect("message");
    assert_eq!(
        message.matches(&root.path().display().to_string()).count(),
        1
    );
    assert!(message.contains("check --help"), "{message}");
}

/// A declaration that is not a snapshot refuses the command entire: the exit is
/// the shared failure class rather than the findings class, and stdout is
/// empty. A command that cannot read its own configuration has no standing to
/// say anything about the corpus, so it says nothing rather than reporting a
/// verdict it could not have formed.
///
/// ´claim:cli:a-refused-snapshot-exits-one-with-an-empty-stdout´
/// ´test:integration:a-refused-snapshot-exits-one-with-an-empty-stdout´
#[test]
fn a_refused_snapshot_exits_one_with_an_empty_stdout() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "## Head · `sec:fixture:head`\n",
    );

    declare(
        root.path(),
        DECLARED_OWNERS,
        "environments = []\n",
        "policies = [{ owner = \"PROJECTA\", policy = \"labels.mints-unheard-of\" }]\n",
        DECLARED_LISTS,
    );

    for command in ["check", "burn", "coverage", "shape"] {
        let output = cli::linter()
            .args([command, "--root"])
            .arg(root.path())
            .output()
            .expect("run the linter");

        assert_eq!(output.status.code(), Some(1), "{command}");
        assert!(output.stdout.is_empty(), "{command}");
    }
}

/// A profile activated without the label calculus it reads refuses every
/// command before dispatch. The shared configuration-failure surface keeps
/// stdout empty and names the missing same-owner label prerequisite on stderr,
/// so an incomplete declaration cannot silently run a partial policy.
///
/// ´claim:cli:a-dependent-policy-without-label-prerequisites-refuses-loudly´
/// ´test:integration:a-dependent-policy-without-label-prerequisites-refuses-loudly´
#[test]
fn a_dependent_policy_without_label_prerequisites_refuses_loudly() {
    let root = tempfile::tempdir().expect("temporary directory");

    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\n\
         partitions = [{ name = \"fixture\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\n\
         may_cite = []\n",
        "environments = []\n",
        "policies = [{ owner = \"PROJECTA\", policy = \"profile.tests-conform\" }]\n",
        "[PROJECTA.\"profile.tests-conform\"]\nallowances = []\n",
    );
    track(root.path());

    for (name, arguments) in [
        ("check", &["check"][..]),
        ("report", &["report"][..]),
        ("coverage", &["coverage"][..]),
        ("shape", &["shape"][..]),
        ("assemble", &["assemble"][..]),
        ("burn", &["burn"][..]),
        ("project", &["project"][..]),
        ("fix-test", &["fix", "--profile", "test"][..]),
        ("fix-todo", &["fix", "--profile", "todo"][..]),
        ("burn-audit", &["burn", "--audit"][..]),
    ] {
        let output = cli::linter()
            .env("RUST_LOG", "error")
            .args(arguments)
            .args(["--root"])
            .arg(root.path())
            .output()
            .expect("run the linter");

        assert_eq!(output.status.code(), Some(1), "{name}");
        assert!(output.stdout.is_empty(), "{name}: {:?}", output.stdout);

        let stderr = String::from_utf8(output.stderr).expect("JSON diagnostics are UTF-8");
        assert!(
            stderr.contains(
                "policy dependency: PROJECTA : profile.tests-conform: missing same-owner pair PROJECTA : labels.mints-well-formed"
            ),
            "{name}: {stderr}"
        );
    }
}

/// A snapshot whose declaration is complete but whose partition disagrees with
/// the tree is judged rather than refused: the run happens, the object is
/// complete, and the exit is the findings class with the unaccounted path named
/// in the report.
///
/// ´claim:cli:a-parsed-snapshot-that-disagrees-is-judged-rather-than-refused´
/// ´test:integration:a-parsed-snapshot-that-disagrees-is-judged-rather-than-refused´
#[test]
fn a_parsed_snapshot_that_disagrees_is_judged_rather_than_refused() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "## Head · `sec:fixture:head`\n",
    );
    write(root.path(), "stray.md", "nothing accounts for this\n");

    declare(
        root.path(),
        DECLARED_OWNERS,
        "environments = []\n",
        &labels::syntax_only(&["PROJECTA"], ""),
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    track(root.path());

    let output = cli::linter()
        .args(["check", "--root"])
        .arg(root.path())
        .output()
        .expect("run the linter");

    assert_eq!(output.status.code(), Some(3));

    let report: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("one JSON object on stdout");

    assert_eq!(report["clean"], false);
    assert_eq!(report["configuration"]["pairs"], 1);
    assert_eq!(report["configuration"]["partition"]["unaccounted"], 1);
    assert_eq!(report["configuration"]["missing_dependencies"], 0);

    let raised: Vec<&str> = report["findings"]
        .as_array()
        .expect("an array of findings")
        .iter()
        .filter_map(|finding| finding["code"].as_str())
        .collect();

    assert!(raised.contains(&"unaccounted_path"), "{raised:?}");
}

/// Every writing mode refuses to mutate under a declaration that disagrees with
/// the tree. That is stricter than the exit codes alone require and
/// deliberately so: a writer that proceeded would record a conclusion drawn
/// from a question the corpus had not answered, so it exits the failure class
/// with an empty stdout instead.
///
/// ´claim:cli:a-writing-mode-refuses-a-declaration-that-disagrees-with-the-tree´
/// ´test:integration:a-writing-mode-refuses-a-declaration-that-disagrees-with-the-tree´
#[test]
fn a_writing_mode_refuses_a_declaration_that_disagrees_with_the_tree() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "## Head · `sec:fixture:head`\n",
    );
    write(root.path(), "stray.md", "nothing accounts for this\n");

    declare(
        root.path(),
        DECLARED_OWNERS,
        "environments = []\n",
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    track(root.path());

    for command in ["burn", "project", "assemble"] {
        let refused = cli::linter()
            .args([command, "--root"])
            .arg(root.path())
            .arg("--write")
            .output()
            .expect("run the linter");

        assert_eq!(refused.status.code(), Some(1), "{command}");
        assert!(refused.stdout.is_empty(), "{command}");

        let read_only = cli::linter()
            .args([command, "--root"])
            .arg(root.path())
            .output()
            .expect("run the linter");

        assert!(!read_only.stdout.is_empty(), "{command}");
    }
}

/// The nine genre rows are the whole of the Document arrangement, so a title
/// minting the kind that once stood beside them is now answered for at the
/// catalogue like any other head: the name is catalogued, the kind is not
/// catalogued under it, and the nine senses the name does carry are named back.
/// Nothing is written specially for the departed kind — the row that admitted it
/// is simply gone, and its absence is the whole of the judgment.
///
/// (´claim:head:a-title-validates-on-every-kind-the-relation-rows-its-environment´)
/// ´test:integration:a-title-minting-the-departed-document-kind-fails-at-the-catalogue´
#[test]
fn a_title_minting_the_departed_document_kind_fails_at_the_catalogue() {
    const GENRES: &str = "environments = [\
        { environment = \"Document\", kind = \"rec\" }, \
        { environment = \"Document\", kind = \"rep\" }, \
        { environment = \"Document\", kind = \"reg\" }, \
        { environment = \"Document\", kind = \"log\" }, \
        { environment = \"Document\", kind = \"proposal\" }, \
        { environment = \"Document\", kind = \"spec\" }, \
        { environment = \"Document\", kind = \"thesis\" }, \
        { environment = \"Document\", kind = \"plan\" }, \
        { environment = \"Document\", kind = \"guide\" }]\n";

    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-one.md",
        "# A Titled Document · `doc:fixture:document`\n",
    );
    declare(
        root.path(),
        DECLARED_OWNERS,
        GENRES,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    activate_fixture_heads(root.path(), "PROJECTA");
    track(root.path());

    let (code, report) = run(&["check"], root.path());

    assert_eq!(code, Some(3), "no row admits the departed kind: {report}");
    assert_eq!(report["findings"][0]["code"], "misclassified_head");
    assert_eq!(report["findings"][0]["base"], "Document");

    let catalogued = report["findings"][0]["catalogued"]
        .as_array()
        .expect("the kinds the name does carry")
        .len();

    assert_eq!(
        catalogued, 9,
        "and the name answers with its nine senses: {report}"
    );

    write(
        root.path(),
        "adr/001-one.md",
        "# A Titled Document · `rec:fixture:document`\n",
    );
    track(root.path());

    let (code, repaired) = run(&["check"], root.path());

    assert_eq!(code, Some(0), "while a rowed genre passes: {repaired}");
    assert_eq!(repaired["heads_validated"], 1);
}

/// Frozen semantic bytes exclude runtime evidence as well as build identity.
///
/// # Panics
/// Panics only if provenance changes the semantic byte oracle.
///
/// ´claim:identity:frozen-oracles-exclude-runtime-evidence´
/// ´test:integration:frozen-oracles-exclude-runtime-evidence´
#[test]
fn frozen_oracles_exclude_runtime_evidence() {
    let version = cli::linter().arg("--version").output().expect("version");
    let record: serde_json::Value = serde_json::from_slice(&version.stderr).expect("record");
    let identity = serde_json::to_string(&record["identity"]).expect("identity");
    let bytes = format!(
        r#"{{"identity":{identity},"runtime":{{"python":{{"implementation":"fixture","version":"9.8.7-final0"}}}},"ok":true}}"#
    );
    let expected = br#"{"ok":true}"#;
    frozen_bytes(
        "runtime-oracle",
        bytes.as_bytes(),
        expected.len(),
        &byte_digest(expected),
    );
}

/// Capture base bytes while blessing, otherwise compare them with the frozen oracle.
fn frozen_bytes(name: &str, bytes: &[u8], expected_len: usize, expected_digest: &str) {
    let stripped;
    let bytes = if bytes.starts_with(b"{\"identity\":") {
        let value: serde_json::Value = serde_json::from_slice(bytes).expect("identified report");
        assert_eq!(value["identity"]["schema"], 1);
        let digest = identity::binary_digest(Path::new(env!("CARGO_BIN_EXE_superloop-lint")));
        identity::assert_image(&value["identity"], digest.as_deref());
        // Consume only provenance values, retaining the semantic bytes verbatim.
        // Runtime contains a nested object, so a first-brace search is not enough.
        let mut remaining = &bytes[1..];
        for key in [b"\"identity\":".as_slice(), b"\"runtime\":".as_slice()] {
            if let Some(value) = remaining.strip_prefix(key) {
                let mut stream =
                    serde_json::Deserializer::from_slice(value).into_iter::<serde_json::Value>();
                stream
                    .next()
                    .expect("provenance value")
                    .expect("valid provenance");
                remaining = &value[stream.byte_offset() + 1..];
            }
        }
        stripped = [&b"{"[..], remaining].concat();
        stripped.as_slice()
    } else {
        bytes
    };
    if let Some(directory) = std::env::var_os("LINTER_CHARACTERIZATION_CAPTURE") {
        let directory = PathBuf::from(directory);
        fs::create_dir_all(&directory).expect("create the characterization capture directory");
        fs::write(directory.join(name), bytes).expect("capture characterized bytes");
    } else {
        assert_eq!(bytes.len(), expected_len, "{name} byte length");
        assert_eq!(byte_digest(bytes), expected_digest, "{name} byte digest");
    }
}

/// Fix one subprocess's three observable channels.
fn frozen_observable(
    name: &str,
    output: &std::process::Output,
    elide_elapsed: bool,
    expected_status: i32,
    expected_len: usize,
    expected_digest: &str,
) {
    let operation = match name {
        "projection" => "project",
        "assembly" => "assemble",
        "control" => "burn",
        "fix-test" | "fix-todo" => "fix",
        other => other,
    };
    frozen_observable_with_observation(
        name,
        output,
        elide_elapsed,
        expected_status,
        expected_len,
        expected_digest,
        Some(operation),
    );
}

fn frozen_observable_with_observation(
    name: &str,
    output: &std::process::Output,
    elide_elapsed: bool,
    expected_status: i32,
    expected_len: usize,
    expected_digest: &str,
    expected_observation: Option<&str>,
) {
    assert_eq!(
        output.status.code(),
        Some(expected_status),
        "{name} status: stdout={:?}, stderr={:?}",
        output.stdout,
        output.stderr
    );
    if let Some(operation) = expected_observation {
        observation_support::assert_observation_records(output, operation, 2, 1);
        if operation == "check" && expected_status == 1 {
            observation_support::assert_check_refusal_records(output);
        }
    } else {
        assert_eq!(output.stderr, b"", "{name} stderr");
    }

    let stdout = if elide_elapsed {
        Cow::Owned(report_without_elapsed_suffix(&output.stdout))
    } else {
        Cow::Borrowed(output.stdout.as_slice())
    };
    frozen_bytes(
        &format!("{name}.stdout"),
        &stdout,
        expected_len,
        expected_digest,
    );
}

/// A two-finding prose tree used to pin ordering as well as the report bytes.
fn characterization_prose_fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "adr/001-first.md",
        "Cites (`sec:fixture:first-missing`).\n",
    );
    write(
        root.path(),
        "adr/002-second.md",
        "Cites (`sec:fixture:second-missing`).\n",
    );
    track(root.path());
    root
}

/// Every command class refuses with the same empty data streams when the
/// required shape document is absent from an invented root.
///
/// ´claim:harness:no-surface-refusal-fixes-every-observable-byte´
/// ´test:integration:characterizes-no-surface-bytes´
#[test]
fn characterizes_no_surface_bytes() {
    let root = tempfile::tempdir().expect("temporary directory");
    write(
        root.path(),
        "Cargo.toml",
        "[package]\nname = \"fictional-root\"\nversion = \"0.0.0\"\nedition = \"2024\"\n",
    );
    write(root.path(), "src/lib.rs", "pub fn invented() {}\n");
    write(root.path(), "README.md", "# Fictional root\n");
    track(root.path());

    for (name, arguments) in [
        ("no-surface-check", &["check"][..]),
        ("no-surface-report", &["report"][..]),
        ("no-surface-coverage", &["coverage"][..]),
        ("no-surface-shape", &["shape"][..]),
        ("no-surface-burn", &["burn"][..]),
        ("no-surface-control", &["burn", "--audit"][..]),
        ("no-surface-project", &["project"][..]),
        ("no-surface-assemble", &["assemble"][..]),
        ("no-surface-fix-test", &["fix", "--profile", "test"][..]),
        ("no-surface-fix-todo", &["fix", "--profile", "todo"][..]),
    ] {
        let output = observable(root.path(), arguments);
        frozen_observable_with_observation(
            name,
            &output,
            false,
            1,
            0,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
            Some(arguments[0]),
        );
    }
}

/// A declared burn surface with one registered occurrence and nine empty families.
fn characterization_census_fixture() -> tempfile::TempDir {
    let root = tempfile::tempdir().expect("temporary directory");
    let lists = censused_lists().replacen(
        "path_counts = []",
        "path_counts = [\n  { path = \"packages/project-b/docs/debt.md\", maximum = 1 },\n]",
        1,
    );

    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"PROJECTB\", \"SUPERLOOPLINT\"]\n\
         partitions = [{ name = \"declared-surface\", owner = \"PROJECTA\", pattern = '%s\".linter\" [ \"/\" *VCHAR ]' }, \
         { name = \"project-b-package\", owner = \"PROJECTB\", pattern = '%s\"packages/project-b\" [ \"/\" *VCHAR ]' }, \
         { name = \"linter-package\", owner = \"SUPERLOOPLINT\", pattern = '%s\"packages/superloop-lint\" [ \"/\" *VCHAR ]' }]\n\
         may_cite = []\n",
        "environments = []\n",
        &censused_policies(),
        &lists,
    );

    for (domain, owner, prose, code) in CENSUS_SURFACES {
        let mut text = format!(
            "namespace = \"class.linter.policy.{domain}\"\nversion = [1, 0, 0]\n\n[owners.{owner}]\n"
        );

        for (key, pattern) in [("prose", prose), ("code", code)] {
            if !pattern.is_empty() {
                let _ignored = writeln!(text, "{key} = '{pattern}'");
            }
        }

        write(
            root.path(),
            &format!(".linter/policy-{}.toml", domain.replace('.', "-")),
            &text,
        );
    }

    write(
        root.path(),
        "packages/project-b/docs/debt.md",
        "The retired locator is §1.\n",
    );
    track(root.path());
    root
}

/// A check over this deliberately undeclared fixture refuses before findings
/// can be ordered.
///
/// ´claim:harness:check-fixes-every-observable-byte´
/// ´test:integration:characterizes-check-bytes´
#[test]
fn characterizes_check_bytes() {
    let root = characterization_prose_fixture();
    let output = observable(root.path(), &["check"]);
    frozen_observable_with_observation(
        "check",
        &output,
        false,
        1,
        0,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        Some("check"),
    );
}

/// A corpus finding is reported once because reporting it twice doubles a failure count a reader acts on and names the same repair twice.
///
/// # Panics
///
/// Panics only when the temporary fixture cannot be created, written, tracked, executed, inspected, or removed.
///
/// ´claim:cli:the-check-reports-a-corpus-finding-once´
/// ´test:integration:the-check-reports-a-corpus-finding-once´
#[test]
fn the_check_reports_a_corpus_finding_once() {
    let root = tempfile::tempdir().expect("temporary directory");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\n\
         partitions = [{ name = \"fixture\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\n\
         may_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &labels::syntax_only(&["PROJECTA"], ""),
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\nversion = [1, 0, 0]\n\nuniverse = \"tracked-exclusive\"\n\nignore = []\n",
    );
    write(root.path(), "README.md", "# Fixture\n");
    track(root.path());
    write(root.path(), "draft.md", "# Draft\n");

    let (code, report) = run(&["check"], root.path());
    let findings = report["findings"].as_array().expect("findings array");
    assert_eq!(code, Some(3), "{report}");
    assert_eq!(findings.len(), 1, "{report}");
    assert_eq!(findings[0]["code"], "untracked_path");
    assert_eq!(findings[0]["path"], "draft.md");
    assert_eq!(report["failures"], 1);

    fs::remove_file(root.path().join("draft.md")).expect("remove untracked file");
    let (code, clean) = run(&["check"], root.path());
    assert_eq!(code, Some(0), "{clean}");
    assert_eq!(clean["findings"], serde_json::json!([]));
    assert_eq!(clean["failures"], 0);
}

/// A missing tracked Markdown path draws one corpus finding and no reader
/// failure, so one absent file names one repair; restoring its bytes clears it.
///
/// # Panics
///
/// Panics only when the temporary fixture cannot be created, written, tracked, executed, inspected, or removed.
///
/// ´claim:cli:the-check-reports-a-missing-tracked-path-once´
/// ´test:integration:the-check-reports-a-missing-tracked-path-once´
#[test]
fn the_check_reports_a_missing_tracked_path_once() {
    let root = tempfile::tempdir().expect("temporary directory");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\n\
         partitions = [{ name = \"fixture\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\n\
         may_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &labels::syntax_only(&["PROJECTA"], ""),
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\nversion = [1, 0, 0]\n\nuniverse = \"tracked-exclusive\"\n\nignore = []\n",
    );
    write(root.path(), "README.md", "# Fixture\n");
    write(root.path(), "notes.md", "# Notes\n");
    track(root.path());
    fs::remove_file(root.path().join("notes.md")).expect("remove tracked file");

    let (code, report) = run(&["check"], root.path());
    let findings = report["findings"].as_array().expect("findings array");
    assert_eq!(code, Some(3), "{report}");
    assert_eq!(findings.len(), 1, "{report}");
    assert_eq!(findings[0]["code"], "missing_tracked_path");
    assert_eq!(findings[0]["path"], "notes.md");
    assert_eq!(report["failures"], 1);

    write(root.path(), "notes.md", "# Notes\n");
    let (code, clean) = run(&["check"], root.path());
    assert_eq!(code, Some(0), "{clean}");
    assert_eq!(clean["findings"], serde_json::json!([]));
    assert_eq!(clean["failures"], 0);
}

/// A pipe in an exclusive checkout is ignored, while a pipe replacing a tracked file is reported missing.
///
/// # Panics
/// Panics only if the temporary checkout, pipe creation, or check command fails.
/// ´test:integration:exclusive-checkout-ignores-pipes-but-reports-replaced-files´
#[test]
fn exclusive_checkout_ignores_pipes_but_reports_replaced_files() {
    let root = tempfile::tempdir().expect("temporary directory");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\npartitions = [{ name = \"fixture\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &labels::syntax_only(&["PROJECTA"], ""),
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\nversion = [1, 0, 0]\nuniverse = \"tracked-exclusive\"\nignore = []\n",
    );
    write(root.path(), "notes.md", "# Notes\n");
    track(root.path());
    let pipe = root.path().join("untracked-pipe");
    assert!(
        Command::new("mkfifo")
            .arg(&pipe)
            .status()
            .expect("mkfifo")
            .success()
    );
    let (code, report) = run(&["check"], root.path());
    assert_eq!(code, Some(0), "{report}");
    std::os::unix::fs::symlink("notes.md", root.path().join("untracked-link"))
        .expect("untracked symlink");
    let (code, report) = run(&["check"], root.path());
    assert_eq!(code, Some(3), "{report}");
    assert!(report.to_string().contains("untracked_path"), "{report}");
    fs::remove_file(root.path().join("untracked-link")).expect("remove symlink");
    fs::remove_file(root.path().join("notes.md")).expect("remove tracked file");
    assert!(
        Command::new("mkfifo")
            .arg(root.path().join("notes.md"))
            .status()
            .expect("mkfifo")
            .success()
    );
    let (code, report) = run(&["check"], root.path());
    assert_eq!(code, Some(3), "{report}");
    assert!(
        report.to_string().contains("missing_tracked_path"),
        "{report}"
    );
    assert!(report.to_string().contains("notes.md"), "{report}");

    for kind in ["git-tracked", "as-written"] {
        write(
            root.path(),
            ".linter/shape.toml",
            &format!(
                "namespace = \"org.example.linter.shape\"\nversion = [1, 0, 0]\nuniverse = \"{kind}\"\nignore = []\n"
            ),
        );
        let published = tempfile::tempdir().expect("report directory");
        let stamp = published.path().join("stamp");
        let report = published.path().join("report.json");
        fs::write(&stamp, "previous").expect("previous success");
        let mut child = cli::linter()
            .args(["check", "--root"])
            .arg(root.path())
            .arg("--write-report")
            .arg(&report)
            .arg("--write-stamp")
            .arg(&stamp)
            .spawn()
            .expect("start check");
        let started = std::time::Instant::now();
        while child.try_wait().expect("check status").is_none() {
            if started.elapsed() > std::time::Duration::from_secs(10) {
                child.kill().expect("stop check");
                child.wait().expect("reap check");
                panic!("check blocked on the {kind} pipe");
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        let status = child.wait().expect("collect check");
        let answer = fs::read_to_string(report).expect("failure report");

        assert_eq!(status.code(), Some(3), "{answer}");
        assert_eq!(fs::read(stamp).expect("success stamp"), b"previous");
        assert!(answer.contains("notes.md"), "{answer}");
        assert!(answer.contains("regular file"), "{answer}");
    }
}

/// A declared census surface counts both tracked paths before and after one
/// leaves the checkout, while check reports the absent file once without
/// calling the surface vacuous.
///
/// # Panics
///
/// Panics only when the temporary fixture cannot be created, written, tracked, executed, inspected, or removed.
///
/// ´claim:cli:the-activation-reach-counts-a-missing-tracked-path´
/// ´test:integration:the-activation-reach-counts-a-missing-tracked-path´
#[test]
fn the_activation_reach_counts_a_missing_tracked_path() {
    let root = tempfile::tempdir().expect("temporary directory");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\n\
         partitions = [{ name = \"fixture\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\n\
         may_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        &labels::syntax_only(
            &["PROJECTA"],
            r#"{ owner = "PROJECTA", policy = "legacy.section-references" }"#,
        ),
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n\
         [PROJECTA.\"legacy.section-references\"]\npath_counts = []\n",
    );
    write(
        root.path(),
        ".linter/shape.toml",
        "namespace = \"org.example.linter.shape\"\nversion = [1, 0, 0]\n\nuniverse = \"tracked-exclusive\"\n\nignore = []\n",
    );
    write(
        root.path(),
        ".linter/policy-legacy-section-references.toml",
        "namespace = \"class.linter.policy.legacy.section-references\"\nversion = [1, 0, 0]\n\n[owners.PROJECTA]\nprose = '%s\"docs\" [ \"/\" *VCHAR ]'\n",
    );
    write(root.path(), "README.md", "# Fixture\n");
    write(root.path(), "docs/one.md", "# One\n");
    write(root.path(), "docs/two.md", "# Two\n");
    track(root.path());

    let reach = |report: &serde_json::Value| {
        report["configuration"]["activations"]
            .as_array()
            .expect("activation rows")
            .iter()
            .find(|entry| entry["policy"] == "legacy.section-references")
            .expect("census activation")["surface_paths"]
            .clone()
    };

    let (before_code, before) = run(&["check"], root.path());
    assert_eq!(before_code, Some(0), "{before}");
    assert_eq!(reach(&before), 2, "{before}");

    fs::remove_file(root.path().join("docs/two.md")).expect("remove tracked file");
    let (after_code, after) = run(&["check"], root.path());
    let findings = after["findings"].as_array().expect("findings array");
    assert_eq!(after_code, Some(3), "{after}");
    assert_eq!(reach(&after), reach(&before), "{after}");
    assert_eq!(findings.len(), 1, "{after}");
    assert_eq!(findings[0]["code"], "missing_tracked_path");
    assert_eq!(findings[0]["path"], "docs/two.md");
    assert!(
        !findings
            .iter()
            .any(|finding| finding["code"] == "vacuous_surface")
    );
    assert_eq!(after["failures"], 1);
    assert_eq!(after["warnings"], 0);
}

/// Each informational command refuses before dispatch over this deliberately
/// undeclared fixture.
///
/// ´claim:harness:informational-commands-have-independent-byte-oracles´
/// ´test:integration:characterizes-informational-bytes´
#[test]
fn characterizes_informational_bytes() {
    let root = characterization_prose_fixture();

    for (name, arguments) in [
        ("report", &["report"][..]),
        ("coverage", &["coverage"][..]),
        ("shape", &["shape"][..]),
    ] {
        let output = observable(root.path(), arguments);
        frozen_observable(
            name,
            &output,
            false,
            1,
            0,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
        );
    }
}

/// The burn report fixes its census rows and every surrounding report byte.
///
/// ´claim:harness:burn-fixes-census-rows-and-report-bytes´
/// ´test:integration:characterizes-burn-bytes´
#[test]
fn characterizes_burn_bytes() {
    let root = characterization_census_fixture();
    let output = observable(root.path(), &["burn"]);
    frozen_observable(
        "burn",
        &output,
        true,
        0,
        2586,
        "e4744f86824bde8b1a5245e3df0e7ee52cff65b48199087bb67d1acb9349327a",
    );

    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("burn JSON");
    let families = report["families"].as_array().expect("families");
    assert_eq!(families.len(), CENSUS_SURFACES.len());
    assert_eq!(
        families[0]["rows"][0]["path"],
        "packages/project-b/docs/debt.md"
    );
    assert_eq!(families[0]["rows"][0]["count"], 1);
}

/// The control response file and stdout are one frozen byte sequence.
///
/// ´claim:harness:control-audit-is-repeatable-and-read-only´
/// ´test:integration:characterizes-control-bytes´
#[test]
fn characterizes_control_bytes() {
    let root = characterization_census_fixture();
    let before = fs::read(root.path().join(".linter/lists.toml")).expect("list bytes");
    let output = observable(root.path(), &["burn", "--audit"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("audit JSON");
    assert_eq!(report["operation"], "audit");
    assert_eq!(report["before_lists_sha256"], report["after_lists_sha256"]);
    assert_eq!(
        fs::read(root.path().join(".linter/lists.toml")).expect("list bytes"),
        before
    );
    let repeated = observable(root.path(), &["burn", "--audit"]);
    assert_eq!(repeated.stdout, output.stdout);
}

/// A malformed byte outside a matrix leaves both prose and generated rows intact.
///
/// # Panics
/// Panics if the fixture fails or the command replaces authored bytes.
/// ´test:integration:an-unreadable-readme-preserves-authored-bytes´
#[test]
fn an_unreadable_readme_preserves_authored_bytes() {
    let root = characterization_projection_fixture();
    let relative = "packages/demo/src/tests/README.md";
    let path = root.path().join(relative);
    let sibling = root.path().join("packages/demo/src/maths/README.md");
    let (status, initial) = run(&["project", "--write"], root.path());
    assert_eq!(status, Some(0), "{initial}");
    let mut bytes = b"# Notes\n\nBefore.\n\n".to_vec();
    bytes.extend(fs::read(&path).expect("matrix"));
    bytes.extend_from_slice(b"\n## After\n\nUser text.\xff\n");
    fs::write(&path, &bytes).expect("annotate");
    fs::remove_file(&sibling).expect("remove independent matrix");
    let (status, report) = run(&["project", "--write"], root.path());
    assert_eq!(fs::read(&path).expect("original"), bytes);
    assert_eq!(status, Some(3), "{report}");
    assert!(sibling.is_file());
    assert_eq!(report["matrix"]["bootstrapped"], 1, "{report}");
    for command in ["check", "project"] {
        let (status, report) = run(&[command], root.path());
        assert_eq!(status, Some(3), "{report}");
        assert!(
            report["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .any(|finding| finding["code"] == "traversal_failure"
                    && finding["path"] == relative
                    && finding["reason"]
                        .as_str()
                        .is_some_and(|reason| !reason.is_empty())),
            "{report}"
        );
    }
}

/// A dangling folder link cannot authorize the creation of a different file.
///
/// # Panics
/// Panics if the fixture fails or the link creates its missing referent.
/// ´test:integration:a-dangling-readme-cannot-bootstrap´
#[cfg(unix)]
#[test]
fn a_dangling_readme_cannot_bootstrap() {
    let root = characterization_projection_fixture();
    let path = root.path().join("packages/demo/src/tests/README.md");
    let missing = root.path().join("unrelated.md");
    std::os::unix::fs::symlink(&missing, &path).expect("dangling readme");
    let (status, report) = run(&["project", "--write"], root.path());
    assert!(!missing.exists(), "{report}");
    assert_eq!(status, Some(3), "{report}");
    assert!(path.is_symlink());
}

/// A failed owner census cannot certify a unique Python name.
///
/// # Panics
/// Panics if the fixture fails or a sibling receives an unverified edit.
/// ´test:integration:python-repairs-need-a-complete-owner-census´
#[test]
fn python_repairs_need_a_complete_owner_census() {
    let root = carrier_fixture();
    let source = "def test_sibling():\n    pass\n";
    let readable = "ci/test_readable.py";
    let failed = root.path().join("ci/test_unknown.py");
    write(root.path(), readable, source);
    write(root.path(), "ci/test_unknown.py", source);
    track(root.path());
    fs::write(&failed, [255]).expect("interrupt read");
    let sibling_repair = || {
        let (_, report) = run(&["check"], root.path());
        report["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .find(|row| {
                row["location"]["path"] == readable && row["code"] == "missing_inventory_label"
            })
            .expect("unlabelled sibling")["repair"]
            .clone()
    };
    assert!(sibling_repair().get("argv").is_none());
    let repair = || {
        cli::linter()
            .args([
                "fix",
                "--profile",
                "test",
                "--write",
                "--allow-dirty",
                "--root",
            ])
            .arg(root.path())
            .output()
            .expect("fix")
    };
    let output = repair();
    assert_eq!(
        fs::read(root.path().join(readable)).expect("sibling"),
        source.as_bytes(),
        "{output:?}"
    );
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    fs::write(failed, "def test_another():\n    pass\n").expect("restore");
    assert!(sibling_repair()["preview_argv"].is_array());
    let retry = repair();
    assert_ne!(
        fs::read(root.path().join(readable)).expect("retry"),
        source.as_bytes(),
        "{retry:?}"
    );
}

/// A failed source census cannot turn a populated matrix into an empty one.
///
/// # Panics
/// Panics if the fixture fails or the comparison loses rows.
/// ´test:integration:a-matrix-needs-each-source-in-its-folder´
#[test]
fn a_matrix_needs_each_source_in_its_folder() {
    let root = characterization_projection_fixture();
    let folder = root.path().join("packages/demo/src/tests");
    let readme = folder.join("README.md");
    let (status, report) = run(&["project", "--write"], root.path());
    assert_eq!(status, Some(0), "{report}");
    let held = fs::read(&readme).expect("full matrix");
    fs::write(folder.join("resonance.rs"), [255]).expect("interrupt census");
    let (status, report) = run(&["project", "--write"], root.path());
    assert_eq!(status, Some(3), "{report}");
    assert_eq!(fs::read(&readme).expect("matrix"), held);
}

/// Growth remains visible when another selected source fails.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-complete-file-keeps-its-growth-verdict´
#[test]
fn a_complete_file_keeps_its_growth_verdict() {
    let root = tempfile::tempdir().expect("corpus");
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"EXAMPLE\"]\npartitions = [{ name = \"notes\", owner = \"EXAMPLE\", pattern = '%s\"docs/\" *PATHCHAR' }, { name = \"rest\", owner = \"PROJECTA\", pattern = '(\".\" / \"a\" / \"t\" / \"p\" / \"C\" / \"s\") *PATHCHAR'  }]\nmay_cite = []\n",
        "environments = []\n",
        "policies = [{ owner = \"EXAMPLE\", policy = \"legacy.section-references\" }, { owner = \"EXAMPLE\", policy = \"labels.mints-well-formed\" }]\n",
        "[EXAMPLE.\"legacy.section-references\"]\npath_counts = []\n[EXAMPLE.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    write(
        root.path(),
        ".linter/policy-legacy-section-references.toml",
        "namespace = \"class.linter.policy.legacy.section-references\"\nversion = [1, 0, 0]\n\n[owners.EXAMPLE]\nprose = '%s\"docs/note.md\" / %s\"docs/other.md\"'\n",
    );
    write(root.path(), "docs/note.md", "See § 12.3 for details.\n");
    write(root.path(), "docs/other.md", "plain");
    track(root.path());
    fs::write(root.path().join("docs/other.md"), [255]).expect("invalid");
    for command in ["check", "burn"] {
        let (_, report) = run(&[command], root.path());
        assert!(report.to_string().contains("burn_list_growth"), "{report}");
    }
}

/// A stale allowance remains comparable after a separate carrier read fails.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-stale-allowance-is-independent-of-a-path-read´
#[test]
fn a_stale_allowance_is_independent_of_a_path_read() {
    let root = comparison_fixture();
    let policy = "labels.citations-local-resolve";
    let _baseline = maintain_pair(root.path(), "--append", "EXAMPLE", policy);
    write(root.path(), "README.md", "Fixed.\n");
    fs::write(root.path().join("note.toml"), [255]).expect("invalid");
    let report = maintain_pair(root.path(), "--write", "EXAMPLE", policy);
    assert_eq!(report["targets"][0]["coverage"], "complete", "{report}");
}

/// A binary carrier stays opaque and a missing text file holds its pair.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-carrier-kind-precedes-a-file-read´
#[test]
fn a_carrier_kind_precedes_a_file_read() {
    let root = comparison_fixture();
    write(root.path(), "tests/image.png", "text");
    let lists = root.path().join(".linter/lists.toml");
    let original = fs::read_to_string(&lists).expect("lists");
    let opaque = original.replace(
        r#"[PROJECTA."references.file-paths-absent"]
path_counts = []"#,
        r#"[PROJECTA."references.file-paths-absent"]
path_counts = [{path="tests/image.png", maximum=1, kept="diagram"}]"#,
    );
    fs::write(&lists, &opaque).expect("list image");
    track(root.path());
    fs::write(root.path().join("tests/image.png"), [255]).expect("opaque");
    let (exit, report) = run(
        &[
            "burn",
            "--write",
            "--owner",
            "PROJECTA",
            "--policy",
            "references.file-paths-absent",
        ],
        root.path(),
    );
    assert_eq!(exit, Some(3), "{report}");
    assert!(report.to_string().contains("no reader"), "{report}");
    assert_eq!(fs::read_to_string(&lists).expect("held"), opaque);
    fs::write(lists, original).expect("restore list");
    fs::remove_file(root.path().join("note.toml")).expect("remove tracked path");
    let (_, report) = run(&["check"], root.path());
    assert!(
        report["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|row| row["code"] == "traversal_failure" && row["path"] == "note.toml"),
        "{report}"
    );
    let policy = "references.file-paths-absent";
    let audit = maintain_pair(root.path(), "--audit", "EXAMPLE", policy);
    assert_eq!(
        audit["targets"][0]["coverage"], "evaluation_failed",
        "{audit}"
    );
    fs::write(root.path().join(".git/index"), "truncated").expect("damage index");
    let failed = maintain_pair(root.path(), "--audit", "EXAMPLE", policy);
    assert_eq!(
        failed["targets"][0]["coverage"], "evaluation_failed",
        "{failed}"
    );
}

/// A path reader cannot refuse an independent matrix.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-policy-read-does-not-guard-a-projection´
#[test]
fn a_policy_read_does_not_guard_a_projection() {
    let root = comparison_fixture();
    fs::write(root.path().join("note.toml"), [255]).expect("invalid");
    let (status, report) = run(&["project", "--write"], root.path());
    assert_ne!(status, Some(1), "{report}");
    assert!(report["matrix"].is_object(), "{report}");
}

/// A missing member cannot certify a unique Python name.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-workspace-error-holds-python-edits´
#[test]
fn a_workspace_error_holds_python_edits() {
    let root = carrier_fixture();
    let source = "def test_sibling():\n    pass\n";
    let readable = "ci/test_readable.py";
    write(root.path(), readable, source);
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = [\".\", \"lost\"]\n[package]\nname = \"example-project-a\"\n",
    );
    write(root.path(), "lost/Cargo.toml", "[package\n");
    track(root.path());
    let repaired = cli::linter()
        .args([
            "fix",
            "--profile",
            "test",
            "--write",
            "--allow-dirty",
            "--root",
        ])
        .arg(root.path())
        .output()
        .expect("repair");
    assert_eq!(
        fs::read(root.path().join(readable)).expect("sibling"),
        source.as_bytes(),
        "{repaired:?}"
    );
}

/// A declared directory with a broken link cannot go dormant.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-dangling-parts-directory-is-active´
#[cfg(unix)]
#[test]
fn a_dangling_parts_directory_is_active() {
    let root = tempfile::tempdir().expect("directory");
    spec_fixture(root.path());
    track(root.path());
    let parts = root.path().join(SPEC_PARTS);
    fs::rename(&parts, root.path().join("held")).expect("move directory");
    std::os::unix::fs::symlink("missing", parts).expect("dangling link");
    let (code, report) = run(&["assemble", "--write"], root.path());
    assert_eq!(code, Some(3), "{report}");
    assert_eq!(report["assemblies"][0]["dormant"], false);
}

/// A malformed manifest row cannot shorten the publication.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-malformed-row-blocks-publication´
#[test]
fn a_malformed_row_blocks_publication() {
    let root = tempfile::tempdir().expect("directory");
    spec_fixture(root.path());
    let file = root.path().join(SPEC_PARTS).join("assembly.md");
    let text = fs::read_to_string(&file).expect("rows");
    fs::write(file, text.replace("beta.md", "../beta.md")).expect("invalid row");
    track(root.path());
    let (_, report) = run(&["assemble", "--write"], root.path());
    assert!(!root.path().join(SPEC_TARGET).exists(), "{report}");
}

/// A broken implementation file cannot erase the trait pins.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:pins-wait-for-the-package-implementations´
#[test]
fn pins_wait_for_the_package_implementations() {
    let root = characterization_projection_fixture();
    let trait_file = "packages/demo/src/width.rs";
    let other = "packages/demo/src/wide.rs";
    let acute = '\u{b4}';
    write(
        root.path(),
        trait_file,
        &format!(
            "trait Width {{\n    /// Bounded by the measurement ({acute}sec:demo:witness{acute}).\n    /// {acute}const:demo:coordinate-width{acute} ({acute}[PROJECTA-alg:const:impls]{acute})\n    const BITS: usize;\n}}\n"
        ),
    );
    write(
        root.path(),
        other,
        "impl Width for u32 { const BITS: usize = 32; }\n",
    );
    write(
        root.path(),
        "packages/demo/src/narrow.rs",
        "impl Width for u16 { const BITS: usize = 16; }\n",
    );
    track(root.path());
    let (_, first) = run(&["project", "--write"], root.path());
    let path = root.path().join(trait_file);
    let held = fs::read(&path).expect("pins");
    assert!(
        String::from_utf8_lossy(&held).contains("impls-u32-32"),
        "{first}"
    );
    assert!(String::from_utf8_lossy(&held).contains("impls-u16-16"));
    fs::write(root.path().join(other), "impl {").expect("break source");
    for command in ["check", "project"] {
        let (_, preview) = run(&[command], root.path());
        assert!(
            preview.to_string().contains("source_parse_failure"),
            "{preview}"
        );
        assert!(
            !preview.to_string().contains("unwarranted_constant_pin"),
            "{preview}"
        );
    }
    let (_, report) = run(&["project", "--write"], root.path());
    assert_eq!(report["constant"]["rewritten"], 0, "{report}");
    assert_eq!(report["constant"]["bootstrapped"], 0, "{report}");
    assert_eq!(fs::read(&path).expect("pins"), held, "{report}");
    write(
        root.path(),
        other,
        "impl Width for u32 { const BITS: usize = 64; }\n",
    );
    let (_, repaired) = run(&["project", "--write"], root.path());
    assert!(
        fs::read_to_string(path)
            .expect("updated pins")
            .contains("impls-u32-64"),
        "{repaired}"
    );
}

/// Two sparse sources keep their matrix and get one finding each.
///
/// # Panics
/// Panics if the checkout fails or a skipped file loses its row or receives write advice.
/// ´test:integration:two-sparse-sources-keep-their-matrix´
#[test]
fn two_sparse_sources_keep_their_matrix() {
    let root = characterization_projection_fixture();
    let folder = root.path().join("packages/demo/src/tests");
    let readme = folder.join("README.md");
    fs::write(folder.join("second.rs"), "#[test]\nfn another() {}\n").expect("second source");
    track(root.path());
    let (_, report) = run(&["project", "--write"], root.path());
    let held = fs::read(&readme).expect("matrix");
    assert!(
        String::from_utf8_lossy(&held).contains("another"),
        "{report}"
    );
    let sources = ["resonance.rs", "second.rs"];
    assert!(
        Command::new("git")
            .current_dir(&folder)
            .args(["update-index", "--skip-worktree", "--"])
            .args(sources)
            .status()
            .expect("mark")
            .success()
    );
    for name in sources {
        fs::remove_file(folder.join(name)).expect("omit");
    }
    let (_, report) = run(&["project", "--write"], root.path());
    assert_eq!(fs::read(readme).expect("held"), held);
    for name in sources {
        assert_eq!(
            report["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .filter(|row| row["message"].as_str().is_some_and(
                    |text| text.starts_with(&format!("packages/demo/src/tests/{name}:"))
                ))
                .count(),
            1,
            "{report}"
        );
    }
    let (_, check) = run(&["check"], root.path());
    assert!(!check.to_string().contains("project --write"), "{check}");
}

/// A partial census permits no stale matrix verdict.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-skipped-matrix-has-no-stale-verdict´
#[test]
fn a_skipped_matrix_has_no_stale_verdict() {
    let root = characterization_projection_fixture();
    let folder = root.path().join("packages/demo/src/tests");
    let _readme = folder.join("README.md");
    let (status, report) = run(&["project", "--write"], root.path());
    assert_eq!(status, Some(0), "{report}");
    fs::write(folder.join("resonance.rs"), [255]).expect("interrupt read");
    for command in ["project", "check"] {
        let (_, report) = run(&[command], root.path());
        assert!(
            !report.to_string().contains("stale_folder_matrix"),
            "{report}"
        );
    }
}

/// An unreadable Python sibling leaves the mixed matrix intact.
///
/// # Panics
/// Panics if the fixture fails or an incomplete input changes the result.
/// ´test:integration:a-failed-python-census-keeps-the-folder-rows´
#[test]
fn a_failed_python_census_keeps_the_folder_rows() {
    let root = characterization_projection_fixture();
    let folder = root.path().join("packages/demo/tests");
    write(
        root.path(),
        "packages/demo/tests/fixture.rs",
        "#[test]\nfn fixed() {}\n",
    );
    let readme = folder.join("README.md");
    let python = folder.join("test_mixed.py");
    fs::write(&python, "def test_companion():\n    pass\n").expect("python");
    track(root.path());
    let (status, report) = run(&["project", "--write"], root.path());
    assert!(readme.is_file(), "{status:?} {report}");
    let held = fs::read(&readme).expect("full matrix");
    fs::remove_file(&python).expect("omit tracked test");
    for command in ["check", "project"] {
        let (exit, report) = run(&[command], root.path());
        assert_eq!(exit, Some(3), "{report}");
        assert!(
            report
                .to_string()
                .contains("git rm -- packages/demo/tests/test_mixed.py"),
            "{report}"
        );
    }
    fs::write(python, [255]).expect("interrupt census");
    let (status, report) = run(&["project", "--write"], root.path());
    assert_eq!(status, Some(3), "{report}");
    assert!(String::from_utf8_lossy(&held).contains("companion"));
    assert_eq!(fs::read(&readme).expect("matrix"), held);
}

/// A failed publication comparison preserves the existing publication.
///
/// # Panics
/// Panics if the fixture fails or the writer overwrites the failed target.
/// ´test:integration:an-unreadable-publication-is-not-absent´
#[test]
fn an_unreadable_publication_is_not_absent() {
    let root = tempfile::tempdir().expect("temporary directory");
    spec_fixture(root.path());
    track(root.path());
    let path = root.path().join(SPEC_TARGET);
    let bytes = b"Author notes\xff\n";
    fs::write(&path, bytes).expect("invalid publication");
    let (status, report) = run(&["assemble", "--write"], root.path());
    assert_eq!(fs::read(&path).expect("preserved"), bytes);
    assert_eq!(status, Some(3), "{report}");
    assert_eq!(report["assemblies"][0]["written"], false);
}

#[cfg(unix)]
fn verify_local_document_alias() {
    use std::os::unix::fs::symlink;
    let root = comparison_fixture();
    let file = root.path().join("README.md");
    fs::rename(&file, root.path().join("content.md")).expect("move prose");
    symlink("content.md", &file).expect("local alias");
    track(root.path());
    assert_eq!(run(&["report"], root.path()).0, Some(0));
    fs::remove_file(&file).expect("unlink");
    symlink(".git/config", file).expect("metadata alias");
    assert_eq!(run(&["report"], root.path()).0, Some(1));
}

#[cfg(unix)]
/// Dangling Markdown links leave both the part inventory and the target unresolved.
///
/// # Panics
/// Panics if the fixture fails or a writer follows the link.
/// ´test:integration:assembly-requires-a-readable-directory-inventory´
#[test]
fn assembly_requires_a_readable_directory_inventory() {
    use std::os::unix::fs::symlink;
    let root = tempfile::tempdir().expect("temporary directory");
    spec_fixture(root.path());
    for name in ["parts", "target"] {
        let path = root
            .path()
            .join(".linter/policy-assembly-publications.toml");
        let held = fs::read_to_string(&path).expect("declaration");
        let declared = if name == "parts" {
            SPEC_PARTS
        } else {
            SPEC_TARGET
        };
        for escape in ["../document.md", "/document.md"] {
            fs::write(&path, held.replace(declared, escape)).expect("declaration");
            assert_eq!(run(&["assemble", "--write"], root.path()).0, Some(1));
        }
        fs::write(path, held).expect("restore declaration");
    }
    let hidden = root.path().join(".GiT/document.md");
    let policy = root
        .path()
        .join(".linter/policy-assembly-publications.toml");
    let original = fs::read_to_string(&policy).expect("declaration");
    fs::write(&policy, original.replace(SPEC_TARGET, ".GiT/document.md")).expect("target");
    track(root.path());
    assert_ne!(run(&["assemble", "--write"], root.path()).0, Some(0));
    assert!(!hidden.exists());
    fs::write(policy, original).expect("restore");
    let detached = root.path().join("held-parts");
    let parts = root.path().join(SPEC_PARTS);
    fs::rename(&parts, &detached).expect("hide parts");
    let output = tempfile::tempdir().expect("publication");
    let stamp = output.path().join("stamp");
    fs::write(&stamp, "old stamp").expect("prior stamp");
    let result = cli::linter()
        .args(["assemble", "--write-report"])
        .arg(output.path().join("report.json"))
        .arg("--write-stamp")
        .arg(&stamp)
        .arg("--root")
        .arg(root.path())
        .output()
        .expect("assemble");
    assert_eq!(result.status.code(), Some(3), "{result:?}");
    assert_eq!(fs::read(&stamp).expect("stamp"), b"old stamp");
    assert!(
        fs::read_to_string(output.path().join("report.json"))
            .expect("report")
            .contains("git rm -r")
    );
    fs::rename(detached, parts).expect("restore parts");
    let part = root.path().join(SPEC_PARTS).join("other.md");
    let target = root.path().join(SPEC_TARGET);
    let missing = root.path().join("missing.md");
    verify_local_document_alias();
    let outside = tempfile::tempdir().expect("another directory");
    let foreign = outside.path().join("document.md");
    fs::write(&foreign, "private").expect("original");
    let destination = target.parent().expect("publication directory");
    let original = root.path().join("held-directory");
    fs::rename(destination, &original).expect("move directory");
    symlink(outside.path(), destination).expect("directory link");
    let (exit, report) = run(&["assemble", "--write"], root.path());
    assert_ne!(exit, Some(0), "{report}");
    assert!(!outside.path().join("spec.md").exists());
    fs::remove_file(destination).expect("unlink");
    fs::rename(original, destination).expect("return directory");
    symlink(&foreign, &target).expect("linked target");
    let (status, report) = run(&["assemble", "--write"], root.path());
    assert_eq!(fs::read(&foreign).expect("untouched"), b"private");
    assert_ne!(status, Some(0), "{report}");
    assert!(report.to_string().contains("Replace the link"), "{report}");
    fs::remove_file(&target).expect("unlink target");
    let first = root.path().join(SPEC_PARTS).join("alpha.md");
    let held = fs::read(&first).expect("part");
    fs::remove_file(&first).expect("move part");
    symlink(&foreign, &first).expect("linked part");
    let (status, report) = run(&["assemble", "--write"], root.path());
    assert_ne!(status, Some(0), "{report}");
    assert!(!target.exists());
    fs::remove_file(&first).expect("unlink");
    fs::write(first, held).expect("restore part");
    symlink(&missing, &part).expect("dangling part");
    let (status, report) = run(&["assemble", "--write"], root.path());
    assert!(target.exists(), "{report}");
    assert_eq!(status, Some(0), "{report}");
    fs::remove_file(&target).expect("restore publication");
    fs::remove_file(part).expect("restore inventory");
    symlink(&missing, &target).expect("dangling publication");
    let (status, report) = run(&["assemble", "--write"], root.path());
    assert_eq!(status, Some(3), "{report}");
    assert!(!missing.exists());
}

#[cfg(unix)]
/// Exercise the same destination guard for existing leaves and directory links.
fn verify_linked_writers() {
    use std::os::unix::fs::symlink;
    for (path, args) in [
        (
            "src/lib.rs",
            &["fix", "--profile", "test", "--write", "--allow-dirty"][..],
        ),
        (
            "src/lib.rs",
            &["fix", "--profile", "todo", "--write", "--allow-dirty"],
        ),
        (
            "packages/demo/src/tests/resonance.rs",
            &["project", "--write"],
        ),
        ("packages/demo/src/tests/README.md", &["project", "--write"]),
        (".linter/lists.toml", &["burn", "--write"]),
        (".linter/lists.toml", &["burn", "--append"]),
        ("docs/page.md", &["fmt"]),
    ] {
        for parent in [false, true] {
            let root = match args[0] {
                "project" => characterization_projection_fixture(),
                "fix" => {
                    let root = tempfile::tempdir().expect("sweep fixture");
                    if args[2] == "test" {
                        fixture_workspace(root.path());
                        declare_fixture_profile(root.path(), "profile.tests-conform");
                    } else {
                        notice_workspace(root.path());
                        declare_fixture_profile(root.path(), "profile.todos-conform");
                    }
                    root
                }
                _ => comparison_fixture(),
            };
            let file = root.path().join(path);
            if !file.exists() {
                write(root.path(), path, "# Folder\n");
            }
            track(root.path());
            let other = tempfile::tempdir().expect("other checkout");
            let destination = if parent {
                file.parent().expect("parent")
            } else {
                file.as_path()
            };
            let external = other.path().join("held");
            fs::rename(destination, &external).expect("move original");
            symlink(&external, destination).expect("link");
            let saved = tree(other.path());
            let (exit, report) = if args[0] == "fmt" {
                let output = cli::linter()
                    .arg("fmt")
                    .arg(&file)
                    .output()
                    .expect("formatter");
                (output.status.code(), serde_json::Value::Null)
            } else {
                run(args, root.path())
            };
            assert_eq!(tree(other.path()), saved, "{path} {report}");
            if args[0] == "fmt" && parent {
                assert_eq!(exit, Some(0), "the caller supplied this ancestor");
            } else {
                assert_ne!(exit, Some(0), "{path} {report}");
            }
        }
    }
}

fn verify_projection_preview_guard(root: &Path) {
    write(root, "no owner.md", "Outside every partition.");
    track(root);
    let (_, blocked) = run(&["project"], root);
    assert!(blocked.to_string().contains("Run check first"), "{blocked}");
    fs::remove_file(root.join("no owner.md")).expect("remove stray");
    track(root);
}

/// Projection fixes the report and every file the writer owns.
///
/// ´claim:harness:projection-fixes-report-and-generated-file-bytes´
/// ´test:integration:characterizes-projection-bytes´
#[test]
fn characterizes_projection_bytes() {
    let root = characterization_projection_fixture();
    #[cfg(unix)]
    verify_linked_writers();
    let bootstrap = observable(root.path(), &["project", "--write"]);
    assert!(bootstrap.status.success(), "{bootstrap:?}");
    let test = "packages/demo/src/tests/resonance.rs";
    let source = fs::read_to_string(root.path().join(test)).expect("projected source");
    write(
        root.path(),
        test,
        &source.replace(
            "The widths are identical across the sweep.",
            "Compares the widths at the first sweep.",
        ),
    );
    verify_projection_preview_guard(root.path());
    let (_, stale) = run(&["project"], root.path());
    let command = stale["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .find(|row| row["repair"]["kind"] == "command")
        .unwrap_or_else(|| panic!("projection write: {stale}"));
    assert!(
        command["message"]
            .as_str()
            .expect("instruction")
            .contains("other generated")
    );
    let settled = follow(&command["repair"], "argv");
    assert_eq!(settled["failures"], 0, "{settled}");
    let (_, fresh) = run(&["project"], root.path());
    assert_eq!(fresh["failures"], 0);
    let root = characterization_projection_fixture();
    let output = observable(root.path(), &["project", "--write"]);
    frozen_observable(
        "projection",
        &output,
        true,
        0,
        267,
        "2949efc2ac292b94f923613417fccda0b65f6a4316dd6ecaa05d16cf04049ab3",
    );
    let write_observation = final_observation(&output);
    assert_eq!(write_observation["detail_complete"], true);
    assert_eq!(write_observation["loss"]["undeclared_counters"], 0);
    let report_output = observable(root.path(), &["report"]);
    assert_eq!(report_output.status.code(), Some(0), "{report_output:?}");
    let report_observation = final_observation(&report_output);
    assert_eq!(report_observation["detail_complete"], true);
    assert_eq!(report_observation["loss"]["undeclared_counters"], 0);

    for (relative, expected_len, expected_digest) in [
        (
            "packages/demo/src/tests/resonance.rs",
            568,
            "527194c916b8ff543391d3982e1b475112569ef6486b5d7cb46ad4f4bf33aee6",
        ),
        (
            "packages/demo/src/tests/README.md",
            309,
            "ee72112aaccd94989b66c265be8049ad3e8813d16bb8c55378aace38498315c2",
        ),
        (
            "packages/demo/src/maths/README.md",
            118,
            "74737039afad2661c146aa3d4408dfa9c4d526c5668d46a419197f509877bb58",
        ),
    ] {
        let bytes = fs::read(root.path().join(relative)).expect("generated projection");
        frozen_bytes(
            &format!("projection.{}", relative.replace('/', "-")),
            &bytes,
            expected_len,
            expected_digest,
        );
    }
}

/// The project command reports its wall time in the result object, matching the
/// judging commands that decide a corpus verdict.
///
/// # Panics
///
/// Panics only when the temporary fixture cannot be created, written, tracked,
/// executed, or parsed.
///
/// ´claim:cli:the-project-command-reports-elapsed-micros´
/// ´test:integration:the-project-command-reports-elapsed-micros´
#[test]
fn the_project_command_reports_elapsed_micros() {
    let root = characterization_projection_fixture();

    let (code, report) = run(&["project"], root.path());

    assert_eq!(
        code,
        Some(0),
        "the projection can bootstrap without findings: {report}"
    );
    assert_elapsed_micros(&report);
}

/// Assembly fixes both its report and the generated publication.
///
/// ´claim:harness:assembly-fixes-report-and-publication-bytes´
/// ´test:integration:characterizes-assembly-bytes´
#[test]
fn characterizes_assembly_bytes() {
    let root = tempfile::tempdir().expect("temporary directory");
    spec_fixture(root.path());
    track(root.path());

    let output = observable(root.path(), &["assemble", "--write"]);
    frozen_observable(
        "assembly",
        &output,
        true,
        0,
        291,
        "0500995d583f2c28dd0c00f392ce540510c222940db77a65ce953fe7bd875f89",
    );
    let publication = fs::read(root.path().join(SPEC_TARGET)).expect("assembled publication");
    frozen_bytes(
        "assembly.publication",
        &publication,
        340,
        "0f6a441935116f71ed010e0905682e94ed97853c6b3747d4648d851416b66d7b",
    );
}

/// Both fix profiles refuse before writing over deliberately undeclared
/// fixtures, freezing the refusal and the untouched sources.
///
/// ´claim:harness:fix-profiles-freeze-report-and-source-bytes´
/// ´test:integration:characterizes-fix-bytes´
#[test]
fn characterizes_fix_bytes() {
    let tests = tempfile::tempdir().expect("temporary directory");
    fixture_workspace(tests.path());
    track(tests.path());
    let test_output = observable(
        tests.path(),
        &["fix", "--profile", "test", "--write", "--allow-dirty"],
    );
    frozen_observable(
        "fix-test",
        &test_output,
        false,
        1,
        0,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    );

    for (relative, expected_len, expected_digest) in [
        (
            "src/lib.rs",
            82,
            "c2409ca5eca55ce77741376390328424d5f17546e2c2ab419f496dd38132948e",
        ),
        (
            "src/tests/mod.rs",
            68,
            "c42c104d924cf994a51d33764ddd86ff30881b50874ebf009cf097bc6689551f",
        ),
    ] {
        let bytes = fs::read(tests.path().join(relative)).expect("test profile output");
        frozen_bytes(
            &format!("fix-test.{}", relative.replace('/', "-")),
            &bytes,
            expected_len,
            expected_digest,
        );
    }

    let todos = tempfile::tempdir().expect("temporary directory");
    notice_workspace(todos.path());
    track(todos.path());
    let todo_output = observable(
        todos.path(),
        &["fix", "--profile", "todo", "--write", "--allow-dirty"],
    );
    frozen_observable(
        "fix-todo",
        &todo_output,
        false,
        1,
        0,
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
    );

    for (relative, expected_len, expected_digest) in [
        (
            "src/lib.rs",
            169,
            "7ea1704b5a2a094e27f646d562400ff652e17f03b85c091e8968188712cebfe8",
        ),
        (
            "src/tests/mod.rs",
            60,
            "abb3e4adc0ddf74d995de2335c31f840e0460037a9f5a79226d24f32955f603a",
        ),
    ] {
        let bytes = fs::read(todos.path().join(relative)).expect("todo profile output");
        frozen_bytes(
            &format!("fix-todo.{}", relative.replace('/', "-")),
            &bytes,
            expected_len,
            expected_digest,
        );
    }
}

/// The executable protocol preserves citations before the first mint and exposes no document text.
///
/// # Panics
/// Panics only if fixture IO fails or the command violates its versioned protocol.
/// ´claim:cli:citation-sites-preserve-resolved-addresses´
/// ´test:integration:citation-sites-preserve-resolved-addresses´
#[test]
fn citation_sites_preserve_resolved_addresses() {
    let root = tempfile::tempdir().expect("fixture");
    write(
        root.path(),
        "adr/fixture.md",
        "(`sec:fixture:one`)\n\n## One · `sec:fixture:one`\n",
    );
    ensure_fixture_surface(root.path());
    track(root.path());
    let output = cli::linter()
        .args(["citation-sites", "--root"])
        .arg(root.path())
        .output()
        .expect("citation sites");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).expect("protocol");
    let digest = identity::binary_digest(Path::new(env!("CARGO_BIN_EXE_superloop-lint")));
    identity::assert_image(&report["identity"], digest.as_deref());
    assert_eq!(
        report,
        serde_json::json!({
            "identity": report["identity"],
            "namespace":"class.linter.citation-sites", "version":[1,0,0],
            "sites":[{"citing_path":"adr/fixture.md", "target_path":"adr/fixture.md",
                      "surface":"document", "label":"sec:fixture:one", "owner":"PROJECTA", "path_class":null}]
        })
    );
}

/// An explicit upstream owner preserves malformed upstream prose and census coverage through the CLI.
///
/// # Panics
/// Panics only if fixture IO fails or the declaration bypasses ordinary owner admission.
/// ´claim:cli:non-participating-owner-keeps-upstream-bytes´
/// ´test:integration:non-participating-owner-keeps-upstream-bytes´
#[test]
fn non_participating_owner_keeps_upstream_bytes() {
    let root = build_mode_fixture("## One · `sec:fixture:one`\n");
    let upstream = "Unmodified upstream changelog with an unmatched ` delimiter.\n";
    write(root.path(), "vendor/CHANGELOG.md", upstream);
    let owners = DECLARED_OWNERS.replace("owners = [\"PROJECTA\"]", "owners = [\"PROJECTA\", \"PROJECTB\"]")
        .replace("partitions = [", "partitions = [{ name = \"upstream\", owner = \"PROJECTB\", pattern = '%s\"vendor/\" *VCHAR' }, ");
    let declared = format!(
        "{owners}non_participating = [{{ owner = \"PROJECTB\", reason = \"Unchanged fixture upstream archive\" }}]\n"
    );
    declare(
        root.path(),
        &declared,
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    track(root.path());
    let (code, report) = run(&["check"], root.path());
    assert_eq!(code, Some(0), "{report}");
    assert_eq!(report["configuration"]["partition"]["unaccounted"], 0);
    assert_eq!(
        report["configuration"]["non_participating"][0]["owner"],
        "PROJECTB"
    );
    assert_eq!(
        fs::read_to_string(root.path().join("vendor/CHANGELOG.md")).expect("upstream"),
        upstream
    );
    for policy in [
        "labels.mints-well-formed",
        "labels.citations-local-resolve",
        "labels.upstream-fixture",
    ] {
        let programme = if policy == "labels.upstream-fixture" {
            ", programme = { package = \"vendor\", binary = \"fixture-checker\" }"
        } else {
            ""
        };
        let policies = DECLARED_POLICIES.replacen(
            "policies = [",
            &format!("policies = [{{ owner = \"PROJECTB\", policy = {policy:?}{programme} }}, "),
            1,
        );
        let lists = format!("{DECLARED_LISTS}\n[PROJECTB.{policy:?}]\nallowances = []\n");
        declare(
            root.path(),
            &declared,
            FIXTURE_ENVIRONMENTS,
            &policies,
            &lists,
        );
        let config = superloop_lint::configuration(root.path());
        let errors = config.refusals();
        assert!(
            format!("{errors:?}").contains("owner must activate no labels.* policy"),
            "{errors:?}"
        );
    }
    declare(
        root.path(),
        &owners,
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    let (code, report) = run(&["check"], root.path());
    assert_eq!(code, Some(3), "{report}");
    assert!(
        report["findings"]
            .as_array()
            .expect("findings")
            .iter()
            .any(|finding| finding["code"] == "inactive_prose_owner")
    );
}

/// Nested roots require tracked ownership metadata and refuse foreign ownership or failed enumeration.
///
/// # Panics
/// Panics only if fixture IO fails or the binary violates the containment contract.
///
/// ´claim:cli:nested-root-containment-uses-tracked-paths´
/// ´test:integration:nested-root-containment-uses-tracked-paths´
#[test]
fn nested_root_containment_uses_tracked_paths() {
    let root = build_mode_fixture("## One · `sec:fixture:one`\n");
    declare(
        &root.path().join("nested"),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\npartitions = [{ name = \"all\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\", \"PROJECTB\"]\npartitions = [{ name = \"project-a\", owner = \"PROJECTA\", pattern = '( %s\".linter/\" / %s\"adr/\" / %s\"nested/.linter/\" ) *VCHAR / %s\".gitignore\"' }, { name = \"scratch\", owner = \"PROJECTB\", pattern = '%s\"nested/scratch/\" *VCHAR' }]\nmay_cite = []\nnested = [{ owner = \"PROJECTA\", root = \"nested\", reason = \"Checked independently\" }]\n",
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    write(root.path(), ".gitignore", "nested/scratch/\n");
    assert_programme_refusal(
        root.path(),
        "nested[1] (owner PROJECTA, root nested): root must hold a tracked .linter/owners.toml",
    );
    let child_owners = root.path().join("nested/.linter/owners.toml");
    let owners_bytes = fs::read(&child_owners).expect("child owners");
    fs::remove_file(&child_owners).expect("temporarily remove child owners");
    track(root.path());
    fs::write(&child_owners, owners_bytes).expect("restore untracked child owners");
    assert_programme_refusal(
        root.path(),
        "nested[1] (owner PROJECTA, root nested): root must hold a tracked .linter/owners.toml",
    );
    track(root.path());
    write(root.path(), "nested/scratch/editor.tmp", "untracked\n");
    let output = programme_command(root.path(), &["report"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    track(root.path());
    assert_programme_refusal(
        root.path(),
        "nested[1] (owner PROJECTA, root nested): root must be a normalized relative directory inside the owner's partitions",
    );
    fs::remove_dir_all(root.path().join(".git")).expect("remove checkout metadata");
    assert_programme_refusal(
        root.path(),
        "nested[1] (owner PROJECTA, root nested): cannot enumerate the repository's tracked paths for the nested root",
    );
}

/// A parent refuses a retired child import with its nested path.
///
/// # Panics
/// Panics only if the temporary fixture cannot be built or its snapshot cannot load.
///
/// ´test:integration:nested-retired-import-refuses-parent´
#[test]
fn nested_retired_import_refuses_parent() {
    let root = build_mode_fixture("## One · `sec:fixture:one`\n");
    declare(
        &root.path().join("nested"),
        "root_owner = \"LOCAL\"\nowners = [\"LOCAL\", \"PROJECTA\"]\npartitions = [{ name = \"all\", owner = \"LOCAL\", pattern = '*VCHAR' }]\nimports = [{ owner = \"PROJECTA\", registry = \".linter/imports/project-a.toml\" }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        "policies = [{ owner = \"LOCAL\", policy = \"labels.mints-well-formed\" }]\n",
        "[LOCAL.\"labels.mints-well-formed\"]\nallowances = [{ fingerprint = \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\", maximum = 1 }]\n",
    );
    write(
        &root.path().join("nested"),
        ".linter/imports/project-a.toml",
        &exported_fixture().render(),
    );
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\npartitions = [{ name = \"all\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\nmay_cite = []\nnested = [{ owner = \"PROJECTA\", root = \"nested\", reason = \"Checked independently\" }]\n",
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    track(root.path());
    let loaded = configuration(root.path());
    assert!(loaded.snapshot().is_none());
    let output = programme_command(root.path(), &["check"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(
        message.contains("nested/.linter/owners.toml")
            && message.contains("imports row 1")
            && message.contains("renames"),
        "{message}"
    );
    let refusals = loaded
        .refusals()
        .iter()
        .flat_map(superloop_lint::Refusal::leaves)
        .map(|(root, refusal)| refusal.render_at(&root))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(refusals.contains("replace the row with { registry = \".linter/imports/project-a.toml\", renames = { PROJECTA = \"PROJECTA\" } }"), "{refusals}");
}

/// Two nested roots preserve their outside-in declaration path and the authored registry value.
/// ´test:integration:two-level-nested-import-rewrite-keeps-registry-path´
#[test]
fn two_level_nested_import_rewrite_keeps_registry_path() {
    let root = build_mode_fixture("## One · `sec:fixture:one`\n");
    let middle = root.path().join("nested");
    let leaf = middle.join("child");
    declare(
        &leaf,
        "root_owner = \"LOCAL\"\nowners = [\"LOCAL\", \"PROJECTA\"]\npartitions = [{ name = \"all\", owner = \"LOCAL\", pattern = '*VCHAR' }]\nimports = [{ owner = \"PROJECTA\", registry = \".linter/owners.toml\" }]\nmay_cite = []\n",
        FIXTURE_ENVIRONMENTS,
        "policies = [{ owner = \"LOCAL\", policy = \"labels.mints-well-formed\" }]\n",
        "[LOCAL.\"labels.mints-well-formed\"]\nallowances = [{ fingerprint = \"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\", maximum = 1 }]\n",
    );
    write(
        &leaf,
        ".linter/imports/project-a.toml",
        &exported_fixture().render(),
    );
    declare(
        &middle,
        "root_owner = \"LOCAL\"\nowners = [\"LOCAL\"]\npartitions = [{ name = \"all\", owner = \"LOCAL\", pattern = '*VCHAR' }]\nmay_cite = []\nnested = [{ owner = \"LOCAL\", root = \"child\", reason = \"Checked independently\" }]\n",
        FIXTURE_ENVIRONMENTS,
        "policies = [{ owner = \"LOCAL\", policy = \"labels.mints-well-formed\" }]\n",
        "[LOCAL.\"labels.mints-well-formed\"]\nallowances = []\n",
    );
    declare(
        root.path(),
        "root_owner = \"PROJECTA\"\nowners = [\"PROJECTA\"]\npartitions = [{ name = \"all\", owner = \"PROJECTA\", pattern = '*VCHAR' }]\nmay_cite = []\nnested = [{ owner = \"PROJECTA\", root = \"nested\", reason = \"Checked independently\" }]\n",
        FIXTURE_ENVIRONMENTS,
        DECLARED_POLICIES,
        DECLARED_LISTS,
    );
    track(root.path());
    let refusals = configuration(root.path())
        .refusals()
        .iter()
        .flat_map(superloop_lint::Refusal::leaves)
        .map(|(root, refusal)| refusal.render_at(&root))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        refusals.contains("nested/child/.linter/owners.toml: imports row 1"),
        "{refusals}"
    );
    assert!(refusals.contains("replace the row with { registry = \".linter/owners.toml\", renames = { PROJECTA = \"PROJECTA\" } }"), "{refusals}");
    assert!(
        refusals.contains(
            "nested/child/.linter/lists.toml: LOCAL : labels.mints-well-formed: allowances row 1"
        ),
        "{refusals}"
    );
    let output = programme_command(root.path(), &["check"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let records: Vec<serde_json::Value> = String::from_utf8_lossy(&output.stderr)
        .lines()
        .filter_map(|line| serde_json::from_str(line).ok())
        .filter(|record: &serde_json::Value| {
            record["fields"]["kind"] == "the declared configuration is not a snapshot"
        })
        .collect();
    assert_eq!(records.len(), 2, "{records:?}");
    assert_eq!(
        records[0]["fields"]["file"],
        "nested/child/.linter/owners.toml"
    );
    assert_eq!(
        records[1]["fields"]["file"],
        "nested/child/.linter/lists.toml"
    );
}

/// Two malformed families produce two addressed command records.
/// ´test:integration:two-broken-list-families-have-two-records´
#[test]
fn two_broken_list_families_have_two_records() {
    let rows = "[PROJECTA.\"labels.mints-well-formed\".alpha]\nallowances = [{ finding = \"duplicate_mint\", label = \"sec:fixture:one\", maximum = 1 }]\n[PROJECTA.\"labels.mints-well-formed\".beta]\nallowances = [{ finding = \"duplicate_mint\", label = \"sec:fixture:one\", maximum = 1 }]\n";
    let root = programme_fixture("labels.mints-well-formed", None, rows);
    let output = programme_command(root.path(), &["check"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert_eq!(output.stdout, Vec::<u8>::new());
    let records = String::from_utf8_lossy(&output.stderr)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|record| record["fields"]["kind"] == "the declared configuration is not a snapshot")
        .collect::<Vec<_>>();
    assert_eq!(records.len(), 2, "{records:?}");
    for (record, family) in records.iter().zip(["alpha", "beta"]) {
        assert_eq!(record["fields"]["file"], ".linter/lists.toml");
        assert!(
            record["fields"]["message"]
                .as_str()
                .expect("message")
                .contains(&format!("family {family}")),
            "{record}"
        );
    }
}

/// Two deferred policy tables with bad shapes are reported independently.
/// ´test:integration:two-broken-deferred-lists-have-two-records´
#[test]
fn two_broken_deferred_lists_have_two_records() {
    let root = programme_fixture(LOCAL_POLICY, Some(LOCAL_PROGRAMME), "paths = []");
    let policies = root.path().join(".linter/policies.toml");
    let policy_text = fs::read_to_string(&policies).expect("policies");
    let activations = policy_text
        .lines()
        .find(|line| line.starts_with("policies = ["))
        .expect("policy row");
    let prefix = activations
        .strip_suffix(']')
        .expect("inline activation array");
    let policy_text = policy_text.replacen(activations, &format!("{prefix}, {{ owner = \"PROJECTA\", policy = \"labels.upstream-fixture\", programme = {{ package = \"packages/local-lint\", binary = \"local-lint\" }} }}]"), 1);
    fs::write(policies, policy_text).expect("two activations");
    let lists = root.path().join(".linter/lists.toml");
    let mut list_text = fs::read_to_string(&lists).expect("lists");
    list_text.push_str("\n[PROJECTA.\"labels.upstream-fixture\"]\npaths = []\n");
    fs::write(lists, list_text).expect("two deferred lists");
    let output = programme_command(root.path(), &["check"]);
    assert_eq!(output.status.code(), Some(1), "{output:?}");
    let records = String::from_utf8_lossy(&output.stderr)
        .lines()
        .filter_map(|line| serde_json::from_str::<serde_json::Value>(line).ok())
        .filter(|record| record["fields"]["kind"] == "the declared configuration is not a snapshot")
        .collect::<Vec<_>>();
    assert_eq!(records.len(), 2, "{records:?}");
    for (record, policy) in records
        .iter()
        .zip([LOCAL_POLICY, "labels.upstream-fixture"])
    {
        assert_eq!(record["fields"]["file"], ".linter/lists.toml");
        assert!(
            record["fields"]["message"]
                .as_str()
                .expect("message")
                .contains(policy)
        );
    }
}

/// Rewriting lists removes deactivated tables and preserves deferred content and position.
///
/// # Panics
/// Panics only if fixture IO fails or a rewrite changes opaque source.
///
/// ´claim:cli:deferred-list-rewrite-preserves-bytes-and-order´
/// ´test:integration:deferred-list-rewrite-preserves-bytes-and-order´
#[test]
fn deferred_list_rewrite_preserves_bytes_and_order() {
    let root = programme_fixture(LOCAL_POLICY, Some(LOCAL_PROGRAMME), "allowances = []");
    let owners = root.path().join(".linter/owners.toml");
    let text = fs::read_to_string(&owners).expect("owners");
    fs::write(
        &owners,
        text.replace(
            "owners = [\"PROJECTA\"]",
            "owners = [\"PROJECTA\", \"PROJECTB\"]",
        ),
    )
    .expect("second owner");
    let policies = root.path().join(".linter/policies.toml");
    let text = fs::read_to_string(&policies).expect("policies");
    fs::write(
        &policies,
        text.replacen(
            "policies = [",
            "policies = [{ owner = \"PROJECTB\", policy = \"labels.mints-well-formed\" }, ",
            1,
        )
        .replacen(
            "owners = [\"PROJECTA\"]",
            "owners = [\"PROJECTA\", \"PROJECTB\"]",
            1,
        ),
    )
    .expect("second catalogued policy");
    let deferred = format!(
        "# Repository programme owns the following bytes.\r\n[PROJECTA.'{LOCAL_POLICY}'] # keep this spelling\r\nallowances = [{{ local_identity = '''opaque\n[PROJECTB.\"labels.mints-well-formed\"]\n''', decision = 'kept' }}]\r\n\r\n"
    );
    let lists = format!(
        "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances=[]\n\n{deferred}[PROJECTB.\"labels.mints-well-formed\"]\nallowances=[]\n"
    );
    let path = root.path().join(".linter/lists.toml");
    fs::write(&path, &lists).expect("interleaved lists");
    let output = programme_command(root.path(), &["burn", "--write"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let maintenance: serde_json::Value =
        serde_json::from_slice(&output.stdout).expect("maintenance report");
    assert_eq!(maintenance["failures"], 0);
    assert!(
        maintenance["targets"]
            .as_array()
            .expect("targets")
            .iter()
            .any(|target| target["coverage"] == "unavailable"
                && target["reasons"]
                    .as_array()
                    .is_some_and(|reasons| reasons.iter().any(|reason| reason
                        .as_str()
                        .is_some_and(|text| text.contains("deferred"))))),
        "{maintenance}"
    );
    let rewritten = fs::read_to_string(&path).expect("rewritten lists");
    assert_eq!(rewritten, lists);
    assert!(rewritten.contains(&deferred));
    let empty = programme_command(
        root.path(),
        &[
            "burn",
            "--audit",
            "--owner",
            "PROJECTB",
            "--policy",
            LOCAL_POLICY,
        ],
    );
    assert_eq!(empty.status.code(), Some(2));
    let inline = lists
        .replace(
            "[PROJECTA.\"labels.mints-well-formed\"]\nallowances=[]",
            "[PROJECTA]\n\"labels.mints-well-formed\" = { allowances=[] }",
        )
        .replace(
            "[PROJECTB.\"labels.mints-well-formed\"]\nallowances=[]",
            "[PROJECTB]\n\"labels.mints-well-formed\" = { allowances=[] }",
        );
    fs::write(&path, &inline).expect("inline catalogued lists");
    let output = programme_command(root.path(), &["burn", "--write"]);
    assert_eq!(
        output.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(&path).expect("rewritten inline lists"),
        inline
    );
    assert_deactivated_lists_are_removed(root.path(), &policies, &lists, &inline);
}

/// Exercise the renderer against layouts that preflight would reject.
///
fn rendered_lists(plan: &ExecutionPlan) -> std::io::Result<String> {
    let snapshot = plan.snapshot();
    let source = fs::read(plan.root().join(".linter/lists.toml"))?;
    superloop_lint::rewrite_lists(snapshot, &source, &snapshot.list_keys(), snapshot.lists())
        .map_err(std::io::Error::other)
}

/// The shared writer prunes stale singleton and family layouts beside opaque rows.
///
/// # Panics
/// Panics only if fixture IO fails or the writer retains stale rows or changes opaque bytes.
fn assert_deactivated_lists_are_removed(root: &Path, policies: &Path, lists: &str, inline: &str) {
    let path = root.join(".linter/lists.toml");
    let text = fs::read_to_string(policies).expect("active policies");
    fs::write(
        policies,
        text.replacen(
            "{ owner = \"PROJECTB\", policy = \"labels.mints-well-formed\" }, ",
            "",
            1,
        )
        .replacen(
            "owners = [\"PROJECTA\", \"PROJECTB\"]",
            "owners = [\"PROJECTA\"]",
            1,
        ),
    )
    .expect("deactivate second catalogued policy");
    // CLI preflight refuses stale pairs. Compile the active snapshot first,
    // then exercise the shared writer against each stale source layout.
    fs::write(
        &path,
        lists.replace(
            "[PROJECTB.\"labels.mints-well-formed\"]\nallowances=[]\n",
            "",
        ),
    )
    .expect("active lists");
    let plan = ExecutionPlan::compile(root, configuration(root)).expect("active execution plan");
    let inline_owner = fs::read_to_string(&path).expect("active source").replacen(
        "[PROJECTA.",
        "PROJECTB = { \"labels.mints-unique\" = { allowances=[] }, \"labels.mints-well-formed\" = { allowances=[] } }\n[PROJECTA.",
        1,
    );
    let headed_family = lists.replace(
        "[PROJECTB.\"labels.mints-well-formed\"]\nallowances=[]",
        "[PROJECTB.\"labels.mints-well-formed\".retired]\nallowances=[]",
    );
    let inline_family = lists.replace(
        "[PROJECTB.\"labels.mints-well-formed\"]\nallowances=[]",
        "[PROJECTB.\"labels.mints-well-formed\"]\nretired = { allowances=[] }",
    );
    let dotted = inline_owner.replace("PROJECTB = { \"labels.mints-unique\" = { allowances=[] }, \"labels.mints-well-formed\" = { allowances=[] } }", "PROJECTB.\"labels.mints-well-formed\" = { allowances=[] }");
    for (name, held) in [
        ("stale-headed", lists),
        ("stale-inline", inline),
        ("stale-owner", &inline_owner),
        ("stale-headed-family", &headed_family),
        ("stale-inline-family", &inline_family),
        ("stale-dotted", &dotted),
    ] {
        fs::write(&path, held).expect("stale catalogued list");
        let rewritten = rendered_lists(&plan).expect("pruned lists");
        assert_eq!(rewritten, expected_list_rewrite(name), "{name}");
        fs::write(&path, &rewritten).expect("rendered lists");
        assert_eq!(rendered_lists(&plan).expect("repeat"), rewritten);
    }
}

/// Active family containers survive beside deferred bytes, while stale siblings
/// leave without overlapping the active family's replacement.
///
/// # Panics
/// Panics only if fixture IO fails or the writer violates the family contract.
///
/// ´claim:control:deferred-family-replacements-are-disjoint´
/// ´test:integration:deferred-family-replacements-are-disjoint´
#[test]
fn deferred_family_replacements_are_disjoint() {
    let root = programme_fixture(LOCAL_POLICY, Some(LOCAL_PROGRAMME), "allowances = []");
    let policy_path = root.path().join(".linter/policies.toml");
    let policies = fs::read_to_string(&policy_path).expect("policies");
    fs::write(
        &policy_path,
        policies.replacen(
            "\npolicies = [",
            "\npolicies = [{ owner = \"PROJECTA\", policy = \"references.prefix-numbers-absent\" }, ",
            1,
        ),
    )
    .expect("activate families");
    write(
        root.path(),
        ".linter/policy-fixture-numbers.toml",
        "namespace = \"class.linter.policy.references.fixture-numbers\"\nversion = [1, 0, 0]\n[set.prefix-numbers]\nactive = { prefix = \"QA-\", exact = [\"1\"] }\n",
    );
    track(root.path());
    let prefix = "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n";
    let deferred =
        format!("# keep position\r\n[PROJECTA.'{LOCAL_POLICY}']\r\nallowances = [] # opaque\r\n");
    let inline =
        "[PROJECTA.\"policy.references.fixture-numbers\"]\nactive = { path_counts=[] }\n\n";
    let headed = "[PROJECTA.\"policy.references.fixture-numbers\".active]\npath_counts=[]\n\n";
    let path = root.path().join(".linter/lists.toml");
    for (name, family) in [("active-inline", inline), ("active-headed", headed)] {
        let source = format!("{prefix}{family}{deferred}");
        fs::write(&path, &source).expect("family source");
        let output = programme_command(root.path(), &["burn", "--write"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        let rewritten = fs::read_to_string(&path).expect("family output");
        assert_eq!(rewritten, source, "{name}");
        let output = programme_command(root.path(), &["burn", "--write"]);
        assert_eq!(output.status.code(), Some(0), "{output:?}");
        assert_eq!(fs::read_to_string(&path).expect("repeat"), rewritten);
    }
    let plan =
        ExecutionPlan::compile(root.path(), configuration(root.path())).expect("family plan");
    for (name, family) in [
        (
            "stale-sibling",
            inline.replace("active =", "retired = { path_counts=[] }\nactive ="),
        ),
        (
            "stale-headed-sibling",
            format!(
                "[PROJECTA.\"policy.references.fixture-numbers\".retired]\npath_counts=[]\n\n{headed}"
            ),
        ),
    ] {
        fs::write(&path, format!("{prefix}{family}{deferred}")).expect("stale family");
        let rewritten = rendered_lists(&plan).expect("pruned family");
        assert_eq!(rewritten, expected_list_rewrite(name), "{name}");
        fs::write(&path, &rewritten).expect("rendered lists");
        assert_eq!(rendered_lists(&plan).expect("repeat"), rewritten);
    }
    for (name, dotted) in [
        (
            "dotted-family-owner",
            "[PROJECTA]\n\"policy.references.fixture-numbers\".retired = { path_counts=[] }\n",
        ),
        (
            "dotted-family-root",
            "PROJECTA.\"policy.references.fixture-numbers\".retired = { path_counts=[] }\n",
        ),
        (
            "dotted-singleton-owner",
            "[PROJECTB]\n\"labels.mints-well-formed\".allowances = []\n",
        ),
        (
            "dotted-singleton-root",
            "PROJECTB.\"labels.mints-well-formed\".allowances = []\n",
        ),
    ] {
        let envelope = "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n";
        let source = format!(
            "{envelope}{dotted}{}{headed}{deferred}",
            &prefix[envelope.len()..]
        );
        toml::from_str::<toml::Table>(&source).expect("valid dotted fixture");
        fs::write(&path, &source).expect("dotted source");
        let rewritten = rendered_lists(&plan).expect("dotted output");
        assert_eq!(rewritten, expected_list_rewrite(name), "{name}");
        toml::from_str::<toml::Table>(&rewritten).expect("valid dotted output");
        fs::write(&path, &rewritten).expect("rendered lists");
        assert_eq!(rendered_lists(&plan).expect("repeat"), rewritten);
    }
}

/// An active dotted singleton beside a deferred table is refused before the
/// writer can replace the source with duplicate TOML tables.
///
/// # Panics
/// Panics only if fixture IO fails or the writer changes refused bytes.
///
/// ´claim:control:invalid-rendered-lists-are-refused-unchanged´
/// ´test:integration:invalid-rendered-lists-are-refused-unchanged´
#[test]
fn invalid_rendered_lists_are_refused_unchanged() {
    let root = programme_fixture(LOCAL_POLICY, Some(LOCAL_PROGRAMME), "allowances = []");
    let path = root.path().join(".linter/lists.toml");
    let source = fs::read_to_string(&path).expect("lists").replace(
        "[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []",
        "[PROJECTA]\n\"labels.mints-well-formed\".allowances = []",
    );
    assert!(source.contains(".allowances"));
    fs::write(&path, &source).expect("dotted singleton");
    let plan =
        ExecutionPlan::compile(root.path(), configuration(root.path())).expect("valid input");
    let error = rendered_lists(&plan).expect_err("invalid output refused");

    assert!(
        error
            .to_string()
            .contains("refusing invalid rendered lists")
    );
    assert_eq!(fs::read_to_string(&path).expect("unchanged"), source);
    let output = programme_command(root.path(), &["burn", "--write"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert_eq!(fs::read_to_string(&path).expect("CLI unchanged"), source);
    fs::remove_file(&path).expect("remove lists");
    assert_eq!(
        rendered_lists(&plan).expect_err("missing source").kind(),
        std::io::ErrorKind::NotFound
    );
    assert!(!path.exists());
}

/// The shared envelope boundary rewrites inline owners without duplicating keys
/// even without deferred policies, and malformed source is refused unchanged.
///
/// # Panics
/// Panics only if fixture IO fails or the writer violates the envelope contract.
///
/// ´claim:control:nondeferred-inline-owner-rewrite-is-valid´
/// ´test:integration:nondeferred-inline-owner-rewrite-is-valid´
#[test]
fn nondeferred_inline_owner_rewrite_is_valid() {
    let root = programme_fixture("labels.mints-well-formed", None, "allowances = []");
    let path = root.path().join(".linter/lists.toml");
    fs::write(&path, "# retain envelope\nnamespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\nPROJECTA = { \"labels.mints-well-formed\" = { allowances=[] } }\n").expect("inline owner");
    let output = programme_command(root.path(), &["burn", "--write"]);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    let rewritten = fs::read_to_string(&path).expect("nondeferred output");
    assert!(rewritten.contains("PROJECTA = { \"labels.mints-well-formed\" = { allowances=[] } }"));
    let plan =
        ExecutionPlan::compile(root.path(), configuration(root.path())).expect("rewritten plan");
    let canonical = rendered_lists(&plan).expect("canonicalize nondeferred");
    assert_eq!(canonical, expected_list_rewrite("nondeferred"));
    fs::write(&path, &canonical).expect("canonical lists");
    assert_eq!(
        rendered_lists(&plan).expect("repeat nondeferred"),
        canonical
    );
    fs::write(&path, "namespace = [\n").expect("malformed source");
    assert!(rendered_lists(&plan).is_err());
    assert_eq!(
        fs::read_to_string(&path).expect("refused bytes"),
        "namespace = [\n"
    );
}

/// Expected tables after pruning each source layout.
///
/// # Panics
/// Panics only if a test asks for an unrecorded fixture.
fn expected_list_rewrite(name: &str) -> &'static str {
    match name {
        "active-inline" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"policy.references.fixture-numbers\"]\nactive = { path_counts = [] }\n\n# keep position\n[PROJECTA.'profile.notice-dispositions-conform']\nallowances = [] # opaque\n"
        }
        "nondeferred" => {
            "# retain envelope\nnamespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n"
        }
        "active-headed" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"policy.references.fixture-numbers\".\"active\"]\npath_counts = []\n\n# keep position\n[PROJECTA.'profile.notice-dispositions-conform']\nallowances = [] # opaque\n"
        }
        "stale-headed" | "stale-headed-family" | "stale-inline-family" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n# Repository programme owns the following bytes.\n[PROJECTA.'profile.notice-dispositions-conform'] # keep this spelling\nallowances = [{ local_identity = '''opaque\n[PROJECTB.\"labels.mints-well-formed\"]\n''', decision = 'kept' }]\n\n"
        }
        "stale-inline" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA]\n\"labels.mints-well-formed\" = { allowances = [] }\n\n# Repository programme owns the following bytes.\n[PROJECTA.'profile.notice-dispositions-conform'] # keep this spelling\nallowances = [{ local_identity = '''opaque\n[PROJECTB.\"labels.mints-well-formed\"]\n''', decision = 'kept' }]\n\n[PROJECTB]\n\n"
        }
        "stale-owner" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\nPROJECTB = {  }\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n# Repository programme owns the following bytes.\r\n[PROJECTA.'profile.notice-dispositions-conform'] # keep this spelling\r\nallowances = [{ local_identity = '''opaque\n[PROJECTB.\"labels.mints-well-formed\"]\n''', decision = 'kept' }]\r\n\r\n"
        }
        "stale-dotted" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n# Repository programme owns the following bytes.\r\n[PROJECTA.'profile.notice-dispositions-conform'] # keep this spelling\r\nallowances = [{ local_identity = '''opaque\n[PROJECTB.\"labels.mints-well-formed\"]\n''', decision = 'kept' }]\r\n\r\n"
        }
        "stale-sibling" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"policy.references.fixture-numbers\"]\n\nactive = { path_counts = [] }\n\n# keep position\r\n[PROJECTA.'profile.notice-dispositions-conform']\r\nallowances = [] # opaque\r\n"
        }
        "stale-headed-sibling" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n\n[PROJECTA.\"policy.references.fixture-numbers\".\"active\"]\npath_counts = []\n\n# keep position\r\n[PROJECTA.'profile.notice-dispositions-conform']\r\nallowances = [] # opaque\r\n"
        }
        "dotted-family-owner" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTA]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"policy.references.fixture-numbers\".\"active\"]\npath_counts = []\n\n# keep position\r\n[PROJECTA.'profile.notice-dispositions-conform']\r\nallowances = [] # opaque\r\n"
        }
        "dotted-family-root" | "dotted-singleton-root" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"policy.references.fixture-numbers\".\"active\"]\npath_counts = []\n\n# keep position\r\n[PROJECTA.'profile.notice-dispositions-conform']\r\nallowances = [] # opaque\r\n"
        }
        "dotted-singleton-owner" => {
            "namespace = \"class.linter.lists\"\nversion = [1, 0, 0]\n\n[PROJECTB]\n\n[PROJECTA.\"labels.mints-well-formed\"]\nallowances = []\n\n[PROJECTA.\"policy.references.fixture-numbers\".\"active\"]\npath_counts = []\n\n# keep position\r\n[PROJECTA.'profile.notice-dispositions-conform']\r\nallowances = [] # opaque\r\n"
        }
        _ => panic!("unrecorded list layout: {name}"),
    }
}

/// A programme outside Git names its row and its tracked-directory requirement.
///
/// # Panics
/// Panics only if fixture IO fails or the refusal loses its feature context.
///
/// ´claim:cli:programme-outside-checkout-names-tracked-directory-requirement´
/// ´test:integration:programme-outside-checkout-names-tracked-directory-requirement´
#[test]
fn programme_outside_checkout_names_tracked_directory_requirement() {
    let root = programme_fixture(LOCAL_POLICY, Some(LOCAL_PROGRAMME), "allowances = []");
    fs::remove_dir_all(root.path().join(".git")).expect("remove checkout metadata");
    let output = programme_command(root.path(), &["check"]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, [] as [u8; 0]);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let records: Vec<serde_json::Value> = stderr
        .lines()
        .map(|line| serde_json::from_str(line).expect("JSON refusal"))
        .collect();
    assert!(
        records.iter().any(|record| record["fields"]["message"]
            .as_str()
            .is_some_and(|message| message.contains(&format!(
                "PROJECTA : {LOCAL_POLICY}: programme package \"packages/local-lint\": cannot enumerate the repository's tracked paths required by the tracked-directory check"
            )))),
        "{stderr}"
    );
    assert!(
        records
            .iter()
            .filter(|record| record["kind"] != "observation")
            .all(|record| !record.to_string().contains("public-set")),
        "{stderr}"
    );
}

fn programme_command(root: &Path, arguments: &[&str]) -> std::process::Output {
    cli::linter()
        .env("RUST_LOG", "info")
        .args(arguments)
        .arg("--root")
        .arg(root)
        .output()
        .expect("run programme fixture")
}

/// A clean check outside a source tree would hide five independent defects.
///
/// # Panics
/// Panics if a reader loses a defect or parses the broken sample as a module.
/// ´test:integration:comments-reach-builds-examples-and-unlisted-packages´
#[test]
fn comments_reach_builds_examples_and_unlisted_packages() {
    let root = carrier_with(&[
        "profile.todos-conform",
        "profile.legacy-conform",
        "profile.constants-conform",
    ]);
    let root = root.path();
    write(root, "Cargo.toml", "[package]\nname='demo'\n");
    write(
        root,
        "inner/Cargo.toml",
        "[package]\nname='inner'\n[workspace]\n",
    );
    let sample = "// TODO ´todo:code:wrong´: old result\n// LEGACY ´legacy:code:wrong´: old result\n// See (´rule:demo:absent´).\n// ´rule:demo:stray´\n/// ´const:demo:limit´ (´alg:const:count´)\nconst LIMIT: usize = 1;\nfn unfinished(";
    let paths = ["build.rs", "examples/demo.rs", "inner/src/lib.rs"];
    for path in paths {
        write(root, path, sample);
    }
    track(root);
    let (status, report) = run(&["check"], root);
    assert_eq!(status, Some(3), "{report}");
    let findings = report["findings"].as_array().expect("findings");
    for path in paths {
        for label in [
            "todo:code:wrong",
            "legacy:code:wrong",
            "rule:demo:absent",
            "rule:demo:stray",
            "const:demo:limit",
        ] {
            assert!(
                findings.iter().any(|row| {
                    let message = row["message"].as_str().expect("message");
                    message.contains(path) && message.contains(label)
                }),
                "{path} {label}: {report}"
            );
        }
    }
}

/// A target path can omit the suffix. Losing the probe would silently
/// certify both its tests and their claims.
///
/// # Panics
/// Panics if either spelling escapes the omitted-test search.
/// ´test:integration:a-declared-test-needs-no-rust-suffix´
#[test]
fn a_declared_test_needs_no_rust_suffix() {
    for path in ["probe", "probe.rs"] {
        let root = carrier_fixture();
        let root = root.path();
        write(
            root,
            "Cargo.toml",
            &format!("[package]\nname='demo'\n[[test]]\nname='probe'\npath='{path}'\n"),
        );
        write(root, "src/lib.rs", "");
        write(root, path, "#[test]\nfn probe() {}");
        track(root);
        let (_, report) = run(&["check"], root);
        assert!(
            report["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .any(|row| row["code"] == "unread_tests" && row.to_string().contains(path)),
            "{report}"
        );
    }
}

/// A valid definition in an excluded package needs a membership repair.
/// Advice to erase it would break the package's own check.
///
/// # Panics
/// Panics if the finding loses the label or recommends its removal.
/// ´test:integration:excluded-definitions-keep-their-labels´
#[test]
fn excluded_definitions_keep_their_labels() {
    let root = carrier_with(&["profile.constants-conform"]);
    let root = root.path();
    for name in ["x", "y"] {
        write(
            root,
            &format!("crates/{name}/Cargo.toml"),
            &format!("[package]\nname='{name}'"),
        );
        write(root, &format!("crates/{name}/src/lib.rs"), "");
    }
    write(
        root,
        "crates/x/src/lib.rs",
        "/// ´claim:demo:adds´\n/// ´test:unit:adds´\n#[test]\nfn adds() {}\n/// ´const:demo:limit´\nconst LIMIT: usize = 1;",
    );
    for package in ["", "[package]\nname='demo'\n"] {
        write(
            root,
            "Cargo.toml",
            &format!("{package}[workspace]\nmembers=['crates/*']\nexclude=['crates/x']"),
        );
        write(root, "src/lib.rs", "");
        track(root);
        let (_, report) = run(&["check"], root);
        for label in ["claim:demo:adds", "test:unit:adds", "const:demo:limit"] {
            assert!(
                report["findings"]
                    .as_array()
                    .expect("findings")
                    .iter()
                    .any(|row| {
                        let message = row["message"].as_str().expect("message");
                        message.contains(label)
                            && message.contains("outside src/ and tests/")
                            && message.contains("keep")
                    }),
                "{report}"
            );
        }
    }
}
