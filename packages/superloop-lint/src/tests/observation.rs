// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`conflicting_root_refusals_are_loss`] | observation | Distinct refusal classes on one root row are flagged. |
//! | [`foreign_cache_rebuild_does_not_hide_library_stage`] | observation | Another thread rebuilding callsite interest cannot hide a library stage. A foreign thread can rebuild the global callsite cache during a capture. |
//! | [`redeclaration_seeds_the_merged_counter_scope`] | observation | A profile's shared-stage redeclaration seeds every declared counter. A redeclared shared stage seeds the same counters that its scope declares. |
//! | [`foreign_spans_do_not_mutate_observation_stages`] | observation | Foreign spans nested in a library stage do not take its fields or timer. A library caller's own spans cannot mutate observation stage state. |
//! | [`reentrant_diagnostic_writer_keeps_observation_isolated`] | observation | A diagnostic callback can re-enter tracing without changing the measured result. Diagnostic callbacks can re-enter tracing without judging a command. |
//! | [`poisoned_observation_lock_is_recovered`] | observation | A poisoned callback lock cannot panic into the measured computation. |
//! | [`captures_order_counts_and_inclusive_intervals`] | observation | Repeated stage entries aggregate without changing the returned value. |
//! | [`limits_account_for_invalid_dimensions_and_saturation`] | observation | Invalid dimensions and saturated counters are flagged. Malformed dimensions and overflow are observations, not command failures. |
//! | [`nested_and_threaded_captures_are_isolated`] | observation | Nested and parallel callers own separate capture contexts. |
//! | [`errors_and_unwinds_preserve_values_and_restore_context`] | observation | Capture leaves values and errors intact and restores context after unwind. Witnesses (´[TOOLS-inv:output:observation-never-judges]´). |
//! | [`retained_child_is_counted_once_at_freeze`] | observation | An exited retained span is loss. A retained clone is represented once when the operation freezes. |
//! | [`malformed_counter_is_loss_without_judgment`] | observation | Unknown counter metadata cannot change a command result. An unknown typed counter increments loss and preserves the original value. |
//! | [`oversized_rows_fold_to_fit`] | observation | Worst-case closed counts fold to a valid bounded payload. Dense rows fold into a bounded payload without erasing the root. |
//! | [`batched_flat_rows_match_sequential_fit`] | observation | Flat paired rows preserve the sequential fold result. |
//! | [`dimension_pairs_fold_after_thirty_two`] | observation | Excess stage attribution folds into one unattributed row. |
//! | [`undeclared_stage_and_counter_are_retained`] | observation | Out-of-profile work remains visible with loss flags. Unknown descriptors and misplaced known counters remain visible with loss. |

use crate::observation::*;

/// Distinct refusal classes on one root row are flagged.
///
///
/// # Panics
/// Panics only if the fixed capture loses a refusal or its loss count.
///
/// ´claim:observation:conflicting-root-refusals-are-loss´
/// ´test:crate:conflicting-root-refusals-are-loss´
#[test]
fn conflicting_root_refusals_are_loss() {
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |handle| {
            handle.refuse(FailureClass::Reader);
            handle.refuse(FailureClass::Publication);
            7
        },
    );
    assert_eq!(captured.value, 7);
    assert_eq!(captured.observation.loss.invalid_updates, 1);
    assert_eq!(
        captured.observation.stages[0].failures[&FailureClass::Reader],
        1
    );
    assert_eq!(
        captured.observation.stages[0].failures[&FailureClass::Publication],
        1
    );
}

/// Another thread rebuilding callsite interest cannot hide a library stage.
///
/// A foreign thread can rebuild the global callsite cache during a capture.
///
/// # Panics
/// Panics only if the capture loses its stage or the worker thread panics.
///
/// ´claim:observation:foreign-cache-rebuild-does-not-hide-library-stage´
/// ´test:crate:foreign-cache-rebuild-does-not-hide-library-stage´
#[test]
fn foreign_cache_rebuild_does_not_hide_library_stage() {
    const CHILD: &str = "SUPERLOOP_OBSERVATION_RACE_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe().expect("test executable"))
            .env(CHILD, "1")
            .args([
                "--exact",
                "tests::observation::foreign_cache_rebuild_does_not_hide_library_stage",
                "--test-threads=1",
            ])
            .output()
            .expect("isolated capture test");
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(String::from_utf8_lossy(&output.stdout).contains("1 passed"));
        return;
    }
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            let worker = std::thread::spawn(|| {
                for _ in 0..128 {
                    tracing::callsite::rebuild_interest_cache();
                    std::thread::yield_now();
                }
            });
            for _ in 0..128 {
                let _guard = crate::observation_span!("configuration.load").entered();
                let _reader = crate::observation_span!("labels.read").entered();
                add(WorkCounter::ReadAttempts, 1);
                std::thread::yield_now();
            }
            worker.join().expect("cache rebuild");
        },
    );
    assert!(
        captured
            .observation
            .stages
            .iter()
            .any(|row| row.name == "configuration.load")
    );
    assert_eq!(captured.observation.stages[1].invocations, 128);
    let reader = captured
        .observation
        .stages
        .iter()
        .find(|row| row.name == "labels.read")
        .expect("reader stage");
    assert_eq!(reader.counts[&WorkCounter::ReadAttempts], 128);
}

/// A profile's shared-stage redeclaration seeds every declared counter.
///
/// A redeclared shared stage seeds the same counters that its scope declares.
///
/// # Panics
/// Panics only if the fixed profile loses one of its declared zero counts.
///
/// ´claim:observation:redeclaration-seeds-the-merged-counter-scope´
/// ´test:crate:redeclaration-seeds-the-merged-counter-scope´
#[test]
fn redeclaration_seeds_the_merged_counter_scope() {
    const PROFILE: Profile = Profile {
        selector: "redeclaration",
        stages: &[StageDescriptor::new("labels.read", StageMode::Read)
            .with_counters(&[WorkCounter::ParseAttempts])],
    };
    let captured = record_operation(&PROFILE, Entry::LibraryRoot, |_| {
        let _guard = crate::observation_span!("labels.read").entered();
    });
    let counts = &captured.observation.stages[1].counts;
    assert_eq!(counts[&WorkCounter::ReadAttempts], 0);
    assert_eq!(counts[&WorkCounter::FilesRead], 0);
    assert_eq!(counts[&WorkCounter::ParseAttempts], 0);
    captured
        .observation
        .validate()
        .expect("merged counter scope");
}

/// Foreign spans nested in a library stage do not take its fields or timer.
///
/// A library caller's own spans cannot mutate observation stage state.
///
/// # Panics
/// Panics only if the fixed capture loses its stage or records foreign fields.
///
/// ´claim:observation:foreign-spans-do-not-mutate-observation-stages´
/// ´test:crate:foreign-spans-do-not-mutate-observation-stages´
#[test]
fn foreign_spans_do_not_mutate_observation_stages() {
    let captured = record_operation(
        crate::application::observation_profile("project-write"),
        Entry::LibraryRoot,
        |_| {
            let stage = crate::observation_span!("labels.read");
            let stage_guard = stage.enter();
            let foreign = tracing::span!(
                tracing::Level::INFO,
                "foreign",
                policy = "intruder",
                owner = "intruder",
                refusal = "usage"
            );
            let foreign_guard = foreign.enter();
            foreign.record("policy", "changed");
            drop(foreign_guard);
            drop(foreign);
            drop(stage_guard);
            drop(stage);
        },
    );
    assert_eq!(captured.observation.operation, "project");
    assert_eq!(captured.observation.loss.lifecycle_errors, 0);
    assert_eq!(captured.observation.stages[1].policy, None);
    assert_eq!(captured.observation.stages[1].owner, None);
    assert!(captured.observation.stages[1].failures.is_empty());
    captured
        .observation
        .validate()
        .expect("valid foreign-span capture");
}

/// A diagnostic callback can re-enter tracing without changing the measured result.
/// Diagnostic callbacks can re-enter tracing without judging a command.
///
///
/// # Panics
/// Panics only if the fixed re-entrant writer loses its counter or command value.
///
/// ´claim:observation:reentrant-diagnostic-writer-keeps-observation-isolated´
/// ´test:crate:reentrant-diagnostic-writer-keeps-observation-isolated´
#[test]
fn reentrant_diagnostic_writer_keeps_observation_isolated() {
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };
    use tracing_subscriber::{Layer, Registry, layer::Context, prelude::*};
    struct Writer(Arc<AtomicUsize>);
    impl<S: tracing::Subscriber> Layer<S> for Writer {
        fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
            if event.metadata().target() == "diagnostic" {
                self.0.fetch_add(1, Ordering::Relaxed);
                add(WorkCounter::ArtifactReadAttempts, 1);
            }
        }
    }
    let (capture, handle) = layer(Entry::LibraryRoot, std::time::Instant::now());
    let callbacks = Arc::new(AtomicUsize::new(0));
    let subscriber = Registry::default()
        .with(capture)
        .with(Writer(Arc::clone(&callbacks)));
    let value = tracing::subscriber::with_default(subscriber, || {
        let root = crate::observation_span!("operation");
        let root_guard = root.enter();
        let stage = crate::observation_span!("startup.identity");
        let stage_guard = stage.enter();
        tracing::info!(target: "diagnostic", "re-enter");
        drop(stage_guard);
        drop(stage);
        drop(root_guard);
        19
    });
    assert_eq!(value, 19);
    let record = handle.snapshot();
    assert_eq!(callbacks.load(Ordering::Relaxed), 1);
    record
        .validate()
        .expect("re-entrant callback kept capture valid");
}

/// A poisoned callback lock cannot panic into the measured computation.
///
/// # Panics
/// Panics only if the fixed poisoned capture cannot recover.
///
/// ´claim:observation:poisoned-observation-lock-is-recovered´
/// ´test:crate:poisoned-observation-lock-is-recovered´
#[test]
fn poisoned_observation_lock_is_recovered() {
    crate::observation::layer_tests::poisoned_observation_lock_is_recovered();
}

/// Repeated stage entries aggregate without changing the returned value.
///
/// # Panics
/// Panics only if the fixed capture violates its stage contract.
/// ´claim:observation:capture-retains-order-counts-and-time´
/// ´test:crate:captures-order-counts-and-inclusive-intervals´
#[test]
fn captures_order_counts_and_inclusive_intervals() {
    const MULTI: Profile = Profile {
        selector: "multi",
        stages: &[
            StageDescriptor::new("multi.first", StageMode::Read)
                .with_counters(&[WorkCounter::ReadAttempts]),
            StageDescriptor::new("multi.second", StageMode::Read)
                .with_counters(&[WorkCounter::ReadAttempts]),
        ],
    };
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            {
                let observation_span = crate::observation_span!("check.inventory.tests");
                crate::observation::apply_attribution(&observation_span, Attribution::clear());
                let observation_guard = observation_span.enter();
                let observation_scope =
                    crate::observation::StageScope::new(observation_span.clone());
                let observation_body = |_| {
                    add(WorkCounter::ChecksRun, 1);
                    7
                };
                let observation_value = observation_body(&observation_scope);
                drop(observation_guard);
                drop(observation_scope);
                drop(observation_span);
                observation_value
            };
            {
                let observation_span = crate::observation_span!("check.inventory.tests");
                crate::observation::apply_attribution(&observation_span, Attribution::clear());
                let observation_guard = observation_span.enter();
                let observation_scope =
                    crate::observation::StageScope::new(observation_span.clone());
                let observation_body = |_| {
                    add(WorkCounter::ChecksRun, 1);
                    9
                };
                let observation_value = observation_body(&observation_scope);
                drop(observation_guard);
                drop(observation_scope);
                drop(observation_span);
                observation_value
            }
        },
    );
    assert_eq!(captured.value, 9);
    let rows = &captured.observation.stages;
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1].name, "check.inventory.tests");
    assert_eq!(rows[1].invocations, 2);
    assert_eq!(rows[1].counts[&WorkCounter::ChecksRun], 2);
    assert!(rows[0].elapsed_ns >= rows[1].elapsed_ns);
    captured.observation.validate().expect("valid capture");
    let multi = record_operation(&MULTI, Entry::LibraryRoot, |_| {
        {
            let span = crate::observation_span!("multi.first");
            let guard = span.enter();
            add(WorkCounter::ReadAttempts, 1);
            drop(guard);
        }
        {
            let span = crate::observation_span!("multi.second");
            let guard = span.enter();
            add(WorkCounter::ReadAttempts, 1);
            drop(guard);
        }
    });
    assert_eq!(multi.observation.operation, "multi");
    assert_eq!(
        multi.observation.stages[1].counts[&WorkCounter::ReadAttempts],
        1
    );
    assert_eq!(
        multi.observation.stages[2].counts[&WorkCounter::ReadAttempts],
        1
    );
    multi
        .observation
        .validate()
        .expect("multi-stage counter scope");
}

/// Invalid dimensions and saturated counters are flagged.
///
/// Malformed dimensions and overflow are observations, not command failures.
///
/// # Panics
/// Panics only if the fixed capture loses its flags.
///
/// ´claim:observation:limits-account-for-invalid-dimensions-and-saturation´
/// ´test:crate:limits-account-for-invalid-dimensions-and-saturation´
#[test]
fn limits_account_for_invalid_dimensions_and_saturation() {
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            {
                let observation_span = crate::observation_span!("labels.read");
                crate::observation::apply_attribution(
                    &observation_span,
                    Attribution {
                        policy: Dimension::Name("invalid dimension!"),
                        owner: Dimension::Clear,
                    },
                );
                let observation_guard = observation_span.enter();
                let observation_scope =
                    crate::observation::StageScope::new(observation_span.clone());
                let observation_body = |_| {
                    add_work(WorkCounter::ReadAttempts, u64::MAX);
                    add_work(WorkCounter::ReadAttempts, 1);
                };
                observation_body(&observation_scope);
                drop(observation_guard);
                drop(observation_scope);
                drop(observation_span);
            };
        },
    );
    assert_eq!(captured.observation.loss.dimension_invocations, 1);
    assert!(captured.observation.saturated);
    assert_eq!(captured.observation.stages[1].policy, None);
}

/// Nested and parallel callers own separate capture contexts.
///
/// # Panics
/// Panics only if the fixed captures fail to remain isolated.
/// ´claim:observation:capture-contexts-are-isolated´
/// ´test:crate:nested-and-threaded-captures-are-isolated´
#[test]
fn nested_and_threaded_captures_are_isolated() {
    let outer = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            let inner = record_operation(
                crate::application::observation_profile("check"),
                Entry::LibraryPlan,
                |_| {
                    let observation_span = crate::observation_span!("plan.compile");
                    crate::observation::apply_attribution(&observation_span, Attribution::clear());
                    let observation_guard = observation_span.enter();
                    let observation_scope =
                        crate::observation::StageScope::new(observation_span.clone());
                    let observation_body = |_| 3;
                    let observation_value = observation_body(&observation_scope);
                    drop(observation_guard);
                    drop(observation_scope);
                    drop(observation_span);
                    observation_value
                },
            );
            assert_eq!(inner.value, 3);
            assert_eq!(inner.observation.stages.len(), 2);
            {
                let observation_span = crate::observation_span!("check.inventory.claims");
                crate::observation::apply_attribution(&observation_span, Attribution::clear());
                let observation_guard = observation_span.enter();
                let observation_scope =
                    crate::observation::StageScope::new(observation_span.clone());
                let observation_body = |_| 5;
                let observation_value = observation_body(&observation_scope);
                drop(observation_guard);
                drop(observation_scope);
                drop(observation_span);
                observation_value
            }
        },
    );
    assert_eq!(outer.value, 5);
    assert_eq!(outer.observation.stages.len(), 2);
    let threads: Vec<_> = (0..2)
        .map(|_| {
            std::thread::spawn(|| {
                record_operation(
                    crate::application::observation_profile("check"),
                    Entry::LibraryRoot,
                    |_| {
                        let observation_span =
                            crate::observation_span!("check.inventory.constants");
                        crate::observation::apply_attribution(
                            &observation_span,
                            Attribution::clear(),
                        );
                        let observation_guard = observation_span.enter();
                        let observation_scope =
                            crate::observation::StageScope::new(observation_span.clone());
                        let observation_body = |_| 1;
                        let observation_value = observation_body(&observation_scope);
                        drop(observation_guard);
                        drop(observation_scope);
                        drop(observation_span);
                        observation_value
                    },
                )
                .observation
                .stages
                .len()
            })
        })
        .collect();
    for thread in threads {
        assert_eq!(thread.join().expect("capture thread"), 2);
    }
}

/// Capture leaves values and errors intact and restores context after unwind. Witnesses (´[TOOLS-inv:output:observation-never-judges]´).
///
/// # Panics
/// Panics only if the fixed capture changes a value or error.
///
/// ´claim:observation:errors-and-unwinds-preserve-values-and-restore-context´
/// ´test:crate:errors-and-unwinds-preserve-values-and-restore-context´
#[test]
fn errors_and_unwinds_preserve_values_and_restore_context() {
    struct Error;
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            let error = {
                let observation_span = crate::observation_span!("plan.compile");
                crate::observation::apply_attribution(&observation_span, Attribution::clear());
                let observation_guard = observation_span.enter();
                let observation_body = || Err::<(), _>(Error);
                let observation_value = observation_body();
                if observation_value.is_err() {
                    crate::observation::refuse(&observation_span, FailureClass::Plan);
                }
                drop(observation_guard);
                drop(observation_span);
                observation_value
            };
            assert!(error.is_err());
            drop(std::panic::catch_unwind(|| {
                {
                    let observation_span = crate::observation_span!("analysis.labels");
                    crate::observation::apply_attribution(&observation_span, Attribution::clear());
                    let _observation_guard = observation_span.enter();
                    panic!("child");
                };
            }));
            {
                let observation_span = crate::observation_span!("check.result.construct");
                crate::observation::apply_attribution(&observation_span, Attribution::clear());
                let observation_guard = observation_span.enter();
                let observation_scope =
                    crate::observation::StageScope::new(observation_span.clone());
                let observation_body = |_| 11;
                let observation_value = observation_body(&observation_scope);
                drop(observation_guard);
                drop(observation_scope);
                drop(observation_span);
                observation_value
            }
        },
    );
    assert_eq!(captured.value, 11);
    let rows = &captured.observation.stages;
    assert_eq!(rows[1].outcomes[&StageOutcome::Refused], 1);
    assert_eq!(rows[2].outcomes[&StageOutcome::Unwound], 1);
    assert_eq!(rows[3].outcomes[&StageOutcome::Completed], 1);
    let escaped = std::panic::catch_unwind(|| {
        record_operation(
            crate::application::observation_profile("check"),
            Entry::LibraryRoot,
            |_| panic!("capture itself unwinds"),
        );
    });
    assert!(escaped.is_err());
    let after = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| 13,
    );
    assert_eq!(after.value, 13);
}

/// An exited retained span is loss.
///
/// A retained clone is represented once when the operation freezes.
///
/// # Panics
/// Panics only if the fixed span lifecycle is miscounted.
///
/// ´claim:observation:retained-child-is-counted-once-at-freeze´
/// ´test:crate:retained-child-is-counted-once-at-freeze´
#[test]
fn retained_child_is_counted_once_at_freeze() {
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            let span = crate::observation_span!("labels.read");
            let guard = span.enter();
            let clone = span.clone();
            drop(guard);
            clone
        },
    );
    assert_eq!(captured.observation.loss.open_invocations, 1);
    assert_eq!(captured.observation.stages[1].invocations, 1);
    assert!(captured.observation.stages[1].outcomes.is_empty());
    captured
        .observation
        .validate()
        .expect("bounded open capture");
    drop(captured.value);
}

/// Unknown counter metadata cannot change a command result.
///
/// An unknown typed counter increments loss and preserves the original value.
///
/// # Panics
/// Panics only if malformed metadata affects the fixed value.
///
/// ´claim:observation:malformed-counter-is-loss-without-judgment´
/// ´test:crate:malformed-counter-is-loss-without-judgment´
#[test]
fn malformed_counter_is_loss_without_judgment() {
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            let observation_span = crate::observation_span!("labels.read");
            crate::observation::apply_attribution(&observation_span, Attribution::clear());
            let observation_guard = observation_span.enter();
            let observation_scope = crate::observation::StageScope::new(observation_span.clone());
            let observation_body = |_| {
                tracing::event!(target: crate::observation::TARGET, tracing::Level::TRACE, counter = "unlisted", amount = 5_u64);
                73
            };
            let observation_value = observation_body(&observation_scope);
            drop(observation_guard);
            drop(observation_scope);
            drop(observation_span);
            observation_value
        },
    );
    assert_eq!(captured.value, 73);
    assert_eq!(captured.observation.loss.invalid_updates, 1);
}

/// Worst-case closed counts fold to a valid bounded payload.
///
/// Dense rows fold into a bounded payload without erasing the root.
///
/// # Panics
/// Panics only if the synthetic bounded tree cannot be encoded.
///
/// ´claim:observation:oversized-rows-fold-to-fit´
/// ´test:crate:oversized-rows-fold-to-fit´
#[test]
fn oversized_rows_fold_to_fit() {
    let mut observation = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| (),
    )
    .observation;
    for index in 0..1_023 {
        observation.stages.push(StageObservation {
            parent: Some(0),
            name: format!("stage{index}"),
            mode: StageMode::Verify,
            elapsed_ns: 7,
            invocations: 1,
            outcomes: [(StageOutcome::Completed, 1)].into(),
            failures: std::collections::BTreeMap::default(),
            counts: WorkCounter::ALL
                .into_iter()
                .map(|counter| (counter, u64::MAX))
                .collect(),
            policy: None,
            owner: None,
            attribution_lost: false,
            counts_collapsed: false,
        });
    }
    let attributed = 1;
    observation.stages[attributed].policy = Some(String::from("P"));
    observation.stages[attributed].owner = Some(String::from("O"));
    let sibling = observation.stages.len();
    let mut plain = observation.stages[attributed].clone();
    plain.policy = None;
    plain.owner = None;
    observation.stages.push(plain);
    for parent in [attributed, sibling] {
        let mut child = observation.stages[attributed].clone();
        child.parent = Some(parent);
        child.name = String::from("same-child");
        child.policy = None;
        child.owner = None;
        child.counts.clear();
        observation.stages.push(child);
    }
    let mut reference = observation.clone();
    crate::observation::fit_sequential_reference(&mut reference);
    crate::observation::fit(&mut observation);
    assert_eq!(
        observation, reference,
        "batched fit must preserve fold result"
    );
    assert!(observation.loss.attribution_folds > 0);
    assert_eq!(observation.stages[0].name, "check");
    observation.validate().expect("folded payload valid");
}

/// Flat paired rows preserve the sequential fold result.
///
///
/// # Panics
/// Panics only if the fixed oversized record cannot be folded equivalently.
///
/// ´claim:observation:batched-flat-rows-match-sequential-fit´
/// ´test:crate:batched-flat-rows-match-sequential-fit´
#[test]
fn batched_flat_rows_match_sequential_fit() {
    let mut observation = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| (),
    )
    .observation;
    for index in 0..1_022 {
        observation.stages.push(StageObservation {
            parent: Some(0),
            name: format!("pair{}", index / 2),
            mode: StageMode::Verify,
            elapsed_ns: 7,
            invocations: 1,
            outcomes: [(StageOutcome::Completed, 1)].into(),
            failures: std::collections::BTreeMap::default(),
            counts: WorkCounter::ALL
                .into_iter()
                .map(|counter| (counter, u64::MAX))
                .collect(),
            policy: (index % 2 == 0).then(|| String::from("P")),
            owner: (index % 2 == 0).then(|| String::from("O")),
            attribution_lost: false,
            counts_collapsed: false,
        });
    }
    assert!(
        serde_json::to_vec(&observation)
            .expect("encode fixture")
            .len()
            > 524_288
    );
    let mut reference = observation.clone();
    crate::observation::fit_sequential_reference(&mut reference);
    crate::observation::fit(&mut observation);
    assert_eq!(observation, reference);
    observation.validate().expect("batched payload valid");
}

/// Excess stage attribution folds into one unattributed row.
///
///
/// # Panics
/// Panics only if the fixed pair limit changes.
///
/// ´claim:observation:dimension-pairs-fold-after-thirty-two´
/// ´test:crate:dimension-pairs-fold-after-thirty-two´
#[test]
fn dimension_pairs_fold_after_thirty_two() {
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            for index in 0..33 {
                let policy = format!("p{index}");
                {
                    let observation_span = crate::observation_span!("labels.read");
                    crate::observation::apply_attribution(
                        &observation_span,
                        Attribution {
                            policy: Dimension::Name(&policy),
                            owner: Dimension::Clear,
                        },
                    );
                    let observation_guard = observation_span.enter();
                    let observation_scope =
                        crate::observation::StageScope::new(observation_span.clone());
                    let observation_body = |_| ();
                    observation_body(&observation_scope);
                    drop(observation_guard);
                    drop(observation_scope);
                    drop(observation_span);
                };
            }
        },
    );
    assert_eq!(captured.observation.stages.len(), 34);
    assert_eq!(captured.observation.loss.dimension_invocations, 1);
    assert!(
        captured
            .observation
            .stages
            .iter()
            .any(|row| row.name == "labels.read" && row.policy.is_none() && row.attribution_lost)
    );
    captured.observation.validate().expect("folded dimensions");
}

/// Out-of-profile work remains visible with loss flags.
///
/// Unknown descriptors and misplaced known counters remain visible with loss.
///
/// # Panics
/// Panics only if the fixed capture hides unlisted input.
///
/// ´claim:observation:undeclared-stage-and-counter-are-retained´
/// ´test:crate:undeclared-stage-and-counter-are-retained´
#[test]
fn undeclared_stage_and_counter_are_retained() {
    let captured = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            {
                let observation_span = crate::observation_span!("unlisted.stage");
                crate::observation::apply_attribution(&observation_span, Attribution::clear());
                let observation_guard = observation_span.enter();
                let observation_scope =
                    crate::observation::StageScope::new(observation_span.clone());
                let observation_body = |_| {
                    add_work(WorkCounter::ArtifactReadAttempts, 1);
                };
                observation_body(&observation_scope);
                drop(observation_guard);
                drop(observation_scope);
                drop(observation_span);
            };
        },
    );
    assert_eq!(captured.observation.loss.undeclared_stages, 1);
    assert_eq!(captured.observation.loss.undeclared_counters, 1);
    assert_eq!(captured.observation.stages[1].mode, StageMode::Unknown);
    let invalid = record_operation(
        crate::application::observation_profile("check"),
        Entry::LibraryRoot,
        |_| {
            let span = crate::observation_span!("invalid stage name!");
            let guard = span.enter();
            drop(guard);
        },
    );
    assert_eq!(invalid.observation.loss.undeclared_stages, 1);
    assert_eq!(
        captured.observation.stages[1].counts[&WorkCounter::ArtifactReadAttempts],
        1
    );
}
