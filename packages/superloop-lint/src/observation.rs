// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Bounded execution observations. Measurements never affect command results.
//!
//! Embedders compose [`ObservationLayer`] with their own `tracing-subscriber`
//! registry and a fixed filter for [`TARGET`]. The binary composes that layer
//! with the shared JSON diagnostic layer before it acquires executable identity.

pub mod analysis;
pub mod destination;
pub mod readers;

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;
use tracing::{Event, Id, Level, Span, Subscriber, field::Visit};
use tracing_subscriber::{Layer, Registry, layer::Context, prelude::*, registry::LookupSpan};

pub const TARGET: &str = "superloop-lint-observation";
const MAX_ROWS: usize = 1_024;
const MAX_PAYLOAD: usize = 524_288;

/// A command-owned provisional measurement declaration.
pub struct Profile {
    pub selector: &'static str,
    pub stages: &'static [StageDescriptor],
}
pub type OperationProfile = Profile;
pub type Counter = WorkCounter;
#[derive(Clone, Copy)]
pub struct StageDescriptor {
    pub name: &'static str,
    pub mode: StageMode,
    pub counters: &'static [WorkCounter],
}
impl StageDescriptor {
    #[must_use]
    pub const fn new(name: &'static str, mode: StageMode) -> Self {
        Self {
            name,
            mode,
            counters: &[],
        }
    }
    #[must_use]
    pub const fn with_counters(self, counters: &'static [WorkCounter]) -> Self {
        Self { counters, ..self }
    }
}
const STARTUP_STAGES: &[StageDescriptor] = &[
    StageDescriptor::new("startup.identity", StageMode::Read).with_counters(&[
        WorkCounter::ArtifactReadAttempts,
        WorkCounter::ArtifactBytesRead,
    ]),
    StageDescriptor::new("admission.arguments", StageMode::Admit),
    StageDescriptor::new("admission.setup", StageMode::Admit),
    StageDescriptor::new("admission.output", StageMode::Admit),
    StageDescriptor::new("publication.result", StageMode::Publish),
];
pub const UNADMITTED_PROFILE: Profile = Profile {
    selector: "unadmitted",
    stages: &[],
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Entry {
    Cli,
    LibraryRoot,
    LibraryConfiguration,
    LibraryPlan,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CoverageEnd {
    SemanticPublication,
    LibraryReturn,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Schedule {
    Serial,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coverage {
    pub entry: Entry,
    pub end: CoverageEnd,
    pub schedule: Schedule,
    pub profile: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Output {
    Direct,
    Build,
    None,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Publication {
    NotAttempted,
    Complete,
    Failed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StageMode {
    Admit,
    Read,
    Evaluate,
    Verify,
    Publish,
    Unknown,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StageOutcome {
    Completed,
    Refused,
    Unwound,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FailureClass {
    Usage,
    Terminal,
    Configuration,
    Plan,
    Reader,
    Admission,
    Verification,
    Mutation,
    Publication,
}
impl FailureClass {
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::Usage => "usage",
            Self::Terminal => "terminal",
            Self::Configuration => "configuration",
            Self::Plan => "plan",
            Self::Reader => "reader",
            Self::Admission => "admission",
            Self::Verification => "verification",
            Self::Mutation => "mutation",
            Self::Publication => "publication",
        }
    }
    fn parse(value: &str) -> Option<Self> {
        match value {
            "usage" => Some(Self::Usage),
            "terminal" => Some(Self::Terminal),
            "configuration" => Some(Self::Configuration),
            "plan" => Some(Self::Plan),
            "reader" => Some(Self::Reader),
            "admission" => Some(Self::Admission),
            "verification" => Some(Self::Verification),
            "mutation" => Some(Self::Mutation),
            "publication" => Some(Self::Publication),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkCounter {
    ArtifactReadAttempts,
    ArtifactBytesRead,
    ReadAttempts,
    FilesRead,
    BytesRead,
    ReadFailures,
    ReadConfigurationAttempts,
    ReadConfigurationBytes,
    ReadOriginalAttempts,
    ReadOriginalBytes,
    ReadDestinationAttempts,
    ReadDestinationBytes,
    ParseAttempts,
    ParseFailures,
    ParseRustAttempts,
    ParseRustFailures,
    ParsePythonAttempts,
    ParsePythonFailures,
    ParseMarkdownAttempts,
    ParseMarkdownFailures,
    ParseTomlAttempts,
    ParseTomlFailures,
    ParseAbnfAttempts,
    ParseAbnfFailures,
    ReaderLaunchAttempts,
    ReaderLaunches,
    ReaderProbes,
    ResolutionRequests,
    ResolutionFailures,
    CacheRequests,
    CacheHits,
    CacheMisses,
    ChecksRun,
    ItemsInspected,
    DestinationsCompared,
    DestinationsWritten,
    BytesWritten,
    DestinationModeRepairs,
}
impl WorkCounter {
    pub const ALL: [Self; 38] = [
        Self::ArtifactReadAttempts,
        Self::ArtifactBytesRead,
        Self::ReadAttempts,
        Self::FilesRead,
        Self::BytesRead,
        Self::ReadFailures,
        Self::ReadConfigurationAttempts,
        Self::ReadConfigurationBytes,
        Self::ReadOriginalAttempts,
        Self::ReadOriginalBytes,
        Self::ReadDestinationAttempts,
        Self::ReadDestinationBytes,
        Self::ParseAttempts,
        Self::ParseFailures,
        Self::ParseRustAttempts,
        Self::ParseRustFailures,
        Self::ParsePythonAttempts,
        Self::ParsePythonFailures,
        Self::ParseMarkdownAttempts,
        Self::ParseMarkdownFailures,
        Self::ParseTomlAttempts,
        Self::ParseTomlFailures,
        Self::ParseAbnfAttempts,
        Self::ParseAbnfFailures,
        Self::ReaderLaunchAttempts,
        Self::ReaderLaunches,
        Self::ReaderProbes,
        Self::ResolutionRequests,
        Self::ResolutionFailures,
        Self::CacheRequests,
        Self::CacheHits,
        Self::CacheMisses,
        Self::ChecksRun,
        Self::ItemsInspected,
        Self::DestinationsCompared,
        Self::DestinationsWritten,
        Self::BytesWritten,
        Self::DestinationModeRepairs,
    ];
    #[must_use]
    pub const fn wire(self) -> &'static str {
        match self {
            Self::ArtifactReadAttempts => "artifact_read_attempts",
            Self::ArtifactBytesRead => "artifact_bytes_read",
            Self::ReadAttempts => "read_attempts",
            Self::FilesRead => "files_read",
            Self::BytesRead => "bytes_read",
            Self::ReadFailures => "read_failures",
            Self::ReadConfigurationAttempts => "read_configuration_attempts",
            Self::ReadConfigurationBytes => "read_configuration_bytes",
            Self::ReadOriginalAttempts => "read_original_attempts",
            Self::ReadOriginalBytes => "read_original_bytes",
            Self::ReadDestinationAttempts => "read_destination_attempts",
            Self::ReadDestinationBytes => "read_destination_bytes",
            Self::ParseAttempts => "parse_attempts",
            Self::ParseFailures => "parse_failures",
            Self::ParseRustAttempts => "parse_rust_attempts",
            Self::ParseRustFailures => "parse_rust_failures",
            Self::ParsePythonAttempts => "parse_python_attempts",
            Self::ParsePythonFailures => "parse_python_failures",
            Self::ParseMarkdownAttempts => "parse_markdown_attempts",
            Self::ParseMarkdownFailures => "parse_markdown_failures",
            Self::ParseTomlAttempts => "parse_toml_attempts",
            Self::ParseTomlFailures => "parse_toml_failures",
            Self::ParseAbnfAttempts => "parse_abnf_attempts",
            Self::ParseAbnfFailures => "parse_abnf_failures",
            Self::ReaderLaunchAttempts => "reader_launch_attempts",
            Self::ReaderLaunches => "reader_launches",
            Self::ReaderProbes => "reader_probes",
            Self::ResolutionRequests => "resolution_requests",
            Self::ResolutionFailures => "resolution_failures",
            Self::CacheRequests => "cache_requests",
            Self::CacheHits => "cache_hits",
            Self::CacheMisses => "cache_misses",
            Self::ChecksRun => "checks_run",
            Self::ItemsInspected => "items_inspected",
            Self::DestinationsCompared => "destinations_compared",
            Self::DestinationsWritten => "destinations_written",
            Self::BytesWritten => "bytes_written",
            Self::DestinationModeRepairs => "destination_mode_repairs",
        }
    }
    fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|item| item.wire() == value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct CounterScope(pub BTreeMap<WorkCounter, Vec<String>>);
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Loss {
    pub dimension_invocations: u64,
    pub bucket_invocations: u64,
    pub invalid_updates: u64,
    pub undeclared_stages: u64,
    pub undeclared_counters: u64,
    pub lifecycle_errors: u64,
    pub open_invocations: u64,
    pub attribution_folds: u64,
    pub parent_folds: u64,
    pub omitted_invocations: u64,
    pub omitted_outcomes: BTreeMap<StageOutcome, u64>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageObservation {
    pub parent: Option<usize>,
    pub name: String,
    pub mode: StageMode,
    pub elapsed_ns: u64,
    pub invocations: u64,
    pub outcomes: BTreeMap<StageOutcome, u64>,
    pub failures: BTreeMap<FailureClass, u64>,
    pub counts: BTreeMap<WorkCounter, u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub policy: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    pub attribution_lost: bool,
    pub counts_collapsed: bool,
}
impl StageObservation {
    fn new(
        parent: Option<usize>,
        name: &str,
        mode: StageMode,
        policy: Option<String>,
        owner: Option<String>,
    ) -> Self {
        Self {
            parent,
            name: name.to_owned(),
            mode,
            elapsed_ns: 0,
            invocations: 0,
            outcomes: BTreeMap::new(),
            failures: BTreeMap::new(),
            counts: BTreeMap::new(),
            policy,
            owner,
            attribution_lost: false,
            counts_collapsed: false,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OperationObservation {
    pub schema: u32,
    pub operation: String,
    pub coverage: Coverage,
    pub output: Output,
    pub exit_code: Option<u8>,
    pub publication: Publication,
    pub detail_complete: bool,
    pub saturated: bool,
    pub counter_scope: CounterScope,
    pub unmeasured: Vec<WorkCounter>,
    pub loss: Loss,
    pub stages: Vec<StageObservation>,
}
fn token(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'-'))
}
fn invalid() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "invalid observation payload")
}
impl OperationObservation {
    /// Validate the schema and bounded tree before publication.
    ///
    /// # Errors
    /// Returns invalid-data for a malformed payload.
    pub fn validate(&self) -> io::Result<()> {
        if self.schema != 2
            || !token(&self.operation)
            || !token(&self.coverage.profile)
            || self.stages.is_empty()
            || self.stages.len() > MAX_ROWS
            || self.stages[0].parent.is_some()
            || self.stages[0].name != self.operation
        {
            return Err(invalid());
        }
        if self.stages[0].invocations != 1
            || self.unmeasured.len() > WorkCounter::ALL.len()
            || self
                .counter_scope
                .0
                .values()
                .any(|scopes| scopes.is_empty() || scopes.iter().any(|scope| !token(scope)))
            || WorkCounter::ALL.into_iter().any(|counter| {
                self.counter_scope.0.contains_key(&counter) == self.unmeasured.contains(&counter)
            })
            || self.loss.omitted_outcomes.values().any(|count| *count == 0)
        {
            return Err(invalid());
        }
        let mut keys = BTreeSet::new();
        let mut open_deficit = 0_u64;
        for (index, row) in self.stages.iter().enumerate() {
            if index > 0 && row.parent.is_none_or(|parent| parent >= index) {
                return Err(invalid());
            }
            if !token(&row.name)
                || row.policy.as_deref().is_some_and(|s| !token(s))
                || row.owner.as_deref().is_some_and(|s| !token(s))
            {
                return Err(invalid());
            }
            if !keys.insert((
                row.parent,
                row.name.as_str(),
                row.policy.as_deref(),
                row.owner.as_deref(),
            )) {
                return Err(invalid());
            }
            if row.outcomes.values().any(|count| *count == 0)
                || row.failures.values().any(|count| *count == 0)
            {
                return Err(invalid());
            }
            if row.counts.len() > WorkCounter::ALL.len() {
                return Err(invalid());
            }
            if !self.saturated {
                let outcomes = row
                    .outcomes
                    .values()
                    .try_fold(0_u64, |sum, count| sum.checked_add(*count))
                    .ok_or_else(invalid)?;
                if outcomes > row.invocations {
                    return Err(invalid());
                }
                open_deficit = open_deficit.saturating_add(row.invocations - outcomes);
            }
        }
        if !self.saturated && open_deficit > self.loss.open_invocations {
            return Err(invalid());
        }
        if self.stages.iter().any(|row| row.attribution_lost)
            && self.loss.dimension_invocations == 0
            && self.loss.attribution_folds == 0
        {
            return Err(invalid());
        }
        if self.stages.iter().any(|row| row.counts_collapsed)
            && self.loss.bucket_invocations == 0
            && self.loss.parent_folds == 0
        {
            return Err(invalid());
        }
        if serde_json::to_vec(self)?.len() > MAX_PAYLOAD {
            return Err(invalid());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub enum Dimension<'a> {
    #[default]
    Clear,
    Name(&'a str),
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Attribution<'a> {
    pub policy: Dimension<'a>,
    pub owner: Dimension<'a>,
}
impl Attribution<'_> {
    #[must_use]
    pub const fn clear() -> Self {
        Self {
            policy: Dimension::Clear,
            owner: Dimension::Clear,
        }
    }
}

/// A captured value with independent observation data.
pub struct Recorded<T> {
    pub value: T,
    pub observation: OperationObservation,
}

#[derive(Default)]
struct Fields {
    policy: Option<String>,
    owner: Option<String>,
    refusal: Option<FailureClass>,
    counter: Option<String>,
    amount: Option<u64>,
    malformed: bool,
}
impl Visit for Fields {
    fn record_str(&mut self, field: &tracing::field::Field, value: &str) {
        match field.name() {
            "policy" => self.policy = Some(value.to_owned()),
            "owner" => self.owner = Some(value.to_owned()),
            "refusal" => {
                self.refusal = FailureClass::parse(value);
                self.malformed |= self.refusal.is_none();
            }
            "counter" => self.counter = Some(value.to_owned()),
            _ => {}
        }
    }
    fn record_u64(&mut self, field: &tracing::field::Field, value: u64) {
        if field.name() == "amount" {
            self.amount = Some(value);
        }
    }
    fn record_debug(&mut self, field: &tracing::field::Field, _value: &dyn std::fmt::Debug) {
        if matches!(
            field.name(),
            "policy" | "owner" | "refusal" | "counter" | "amount"
        ) {
            self.malformed = true;
        }
    }
}
#[expect(
    clippy::struct_excessive_bools,
    reason = "live span flags describe independent lifecycle losses"
)]
struct Live {
    row: Option<usize>,
    parent: Option<usize>,
    suppressed: bool,
    entered: bool,
    start: Option<Instant>,
    refusal: Option<FailureClass>,
    policy: Option<String>,
    owner: Option<String>,
    unwound: bool,
    closed: bool,
}
struct Aggregate {
    record: OperationObservation,
    live: BTreeMap<u64, Arc<Mutex<Live>>>,
    frozen: bool,
    root_start: Instant,
    profile: &'static Profile,
}
fn locked<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
macro_rules! plus {
    ($value:expr, $delta:expr, $saturated:expr) => {{
        let target = $value;
        let (sum, overflow) = target.overflowing_add($delta);
        *target = if overflow { u64::MAX } else { sum };
        *$saturated |= overflow;
    }};
}
fn nanos(start: Instant, saturated: &mut bool) -> u64 {
    u64::try_from(start.elapsed().as_nanos()).unwrap_or_else(|_| {
        *saturated = true;
        u64::MAX
    })
}

/// An observation subscriber layer. Each clone shares a bounded operation aggregate.
#[derive(Clone)]
pub struct ObservationLayer {
    state: Arc<Mutex<Aggregate>>,
}
/// Command-owned handle used to select the profile and freeze a snapshot.
#[derive(Clone)]
pub struct OperationHandle {
    state: Arc<Mutex<Aggregate>>,
}
pub type ObservationHandle = OperationHandle;
pub type OperationScope = OperationHandle;
pub struct StageScope {
    span: Span,
}
impl StageScope {
    pub fn refuse(&self, class: FailureClass) {
        refuse(&self.span, class);
    }
}

fn declared_counters(profile: &Profile) -> CounterScope {
    let mut scopes = BTreeMap::<WorkCounter, Vec<String>>::new();
    for descriptor in STARTUP_STAGES
        .iter()
        .chain(analysis::STAGES)
        .chain(readers::STAGES)
        .chain(profile.stages)
        .chain(maintenance_check_stages(profile))
        .chain(destination_stages(profile))
    {
        for counter in descriptor.counters {
            let names = scopes.entry(*counter).or_default();
            if !names.iter().any(|name| name == descriptor.name) {
                names.push(descriptor.name.to_owned());
            }
        }
    }
    CounterScope(scopes)
}

fn destination_stages(profile: &Profile) -> &'static [StageDescriptor] {
    match profile.selector {
        "check" | "fmt-check" | "fmt-write" | "project-preview" | "project-write"
        | "fix-test-write" | "fix-todo-write" | "assemble-verify" | "assemble-write"
        | "burn-write" | "burn-maintenance" | "census" | "export" | "citation-sites" => {
            destination::STAGES
        }
        _ => &[],
    }
}

fn profile_token(profile: &Profile) -> String {
    let version = match profile.selector {
        "burn-maintenance" | "burn-write" => 3,
        _ => 2,
    };
    format!("{}-spans-v{version}", profile.selector)
}

fn initial(
    profile: &'static Profile,
    entry: Entry,
    start: Instant,
) -> (ObservationLayer, OperationHandle) {
    let operation = if entry == Entry::Cli {
        "unadmitted"
    } else {
        operation_token(profile.selector)
    };
    let counter_scope = declared_counters(profile);
    let unmeasured = WorkCounter::ALL
        .into_iter()
        .filter(|counter| !counter_scope.0.contains_key(counter))
        .collect();
    let record = OperationObservation {
        schema: 2,
        operation: operation.to_owned(),
        coverage: Coverage {
            entry,
            end: if entry == Entry::Cli {
                CoverageEnd::SemanticPublication
            } else {
                CoverageEnd::LibraryReturn
            },
            schedule: Schedule::Serial,
            profile: profile_token(profile),
        },
        output: Output::None,
        exit_code: None,
        publication: Publication::NotAttempted,
        detail_complete: true,
        saturated: false,
        counter_scope,
        unmeasured,
        loss: Loss::default(),
        stages: vec![StageObservation::new(
            None,
            operation,
            StageMode::Verify,
            None,
            None,
        )],
    };
    let state = Arc::new(Mutex::new(Aggregate {
        record,
        live: BTreeMap::new(),
        frozen: false,
        root_start: start,
        profile,
    }));
    (
        ObservationLayer {
            state: Arc::clone(&state),
        },
        OperationHandle { state },
    )
}
/// Create a fresh layer and operation handle before application setup.
#[must_use]
pub fn layer(entry: Entry, start: Instant) -> (ObservationLayer, OperationHandle) {
    initial(&UNADMITTED_PROFILE, entry, start)
}

impl OperationHandle {
    pub fn admitted(&self, operation: &str, profile: &'static Profile, output: Output) {
        let mut state = locked(&self.state);
        if state.frozen {
            return;
        }
        operation.clone_into(&mut state.record.operation);
        state.record.coverage.profile = profile_token(profile);
        state.record.counter_scope = declared_counters(profile);
        state.record.unmeasured = WorkCounter::ALL
            .into_iter()
            .filter(|counter| !state.record.counter_scope.0.contains_key(counter))
            .collect();
        state.profile = profile;
        state.record.output = output;
        operation.clone_into(&mut state.record.stages[0].name);
    }
    pub fn refuse(&self, class: FailureClass) {
        let mut state = locked(&self.state);
        if state.frozen {
            return;
        }
        let root = &mut state.record.stages[0];
        let conflict = root.failures.keys().any(|existing| *existing != class);
        let count = root.failures.entry(class).or_default();
        *count = count.saturating_add(1);
        root.outcomes.clear();
        root.outcomes.insert(StageOutcome::Refused, 1);
        if conflict {
            state.record.loss.invalid_updates = state.record.loss.invalid_updates.saturating_add(1);
        }
        drop(state);
    }
    pub fn finish_cli(&self, exit_code: u8, publication: Publication) {
        let mut state = locked(&self.state);
        state.record.exit_code = Some(exit_code);
        state.record.publication = publication;
    }
    pub fn finish_exit(&self, exit_code: u8) {
        let mut state = locked(&self.state);
        state.record.exit_code = Some(exit_code);
        drop(state);
    }
    pub fn publication_attempted(&self, success: bool) {
        let mut state = locked(&self.state);
        if !state.frozen {
            state.record.publication = if success {
                Publication::Complete
            } else {
                Publication::Failed
            };
        }
    }
    #[must_use]
    pub fn snapshot(&self) -> OperationObservation {
        let (mut record, live, root_start) = {
            let mut state = locked(&self.state);
            state.frozen = true;
            (
                state.record.clone(),
                state.live.values().cloned().collect::<Vec<_>>(),
                state.root_start,
            )
        };
        for span in live {
            let span = locked(&span);
            if span.entered && !span.closed && (span.row != Some(0) || span.suppressed) {
                plus!(&mut record.loss.open_invocations, 1, &mut record.saturated);
                plus!(&mut record.loss.lifecycle_errors, 1, &mut record.saturated);
                if let (Some(row), Some(start)) = (span.row, span.start) {
                    let delta = nanos(start, &mut record.saturated);
                    plus!(
                        &mut record.stages[row].elapsed_ns,
                        delta,
                        &mut record.saturated
                    );
                }
            }
        }
        if record.stages[0].invocations == 0 {
            record.stages[0].invocations = 1;
        }
        record.stages[0].elapsed_ns = nanos(root_start, &mut record.saturated);
        if record.stages[0].outcomes.is_empty() {
            record.stages[0].outcomes.insert(StageOutcome::Completed, 1);
        }
        fit(&mut record);
        record
    }
}

fn stage_descriptor(profile: &Profile, name: &str) -> Option<StageDescriptor> {
    profile
        .stages
        .iter()
        .chain(STARTUP_STAGES)
        .chain(analysis::STAGES)
        .chain(readers::STAGES)
        .chain(maintenance_check_stages(profile))
        .chain(destination_stages(profile))
        .find(|stage| stage.name == name)
        .copied()
}

fn maintenance_check_stages(profile: &Profile) -> &'static [StageDescriptor] {
    if matches!(profile.selector, "burn-maintenance" | "burn-write") {
        crate::application::observation_profile("check").stages
    } else {
        &[]
    }
}
fn operation_token(selector: &str) -> &str {
    for token in ["assemble", "burn", "fix", "fmt", "project"] {
        if selector.starts_with(token) && selector.as_bytes().get(token.len()) == Some(&b'-') {
            return token;
        }
    }
    selector
}
fn own<S: Subscriber + for<'a> LookupSpan<'a>>(
    id: &Id,
    ctx: &Context<'_, S>,
) -> Option<Arc<Mutex<Live>>> {
    ctx.span(id)
        .and_then(|span| span.extensions().get::<Arc<Mutex<Live>>>().cloned())
}
fn stage_mode(profile: &Profile, name: &str) -> Option<StageMode> {
    stage_descriptor(profile, name).map(|stage| stage.mode)
}
fn row_for(
    record: &mut OperationObservation,
    parent: usize,
    name: &str,
    mut policy: Option<String>,
    mut owner: Option<String>,
    mode: StageMode,
) -> (usize, bool) {
    if let Some(index) = record.stages.iter().position(|row| {
        row.parent == Some(parent) && row.name == name && row.policy == policy && row.owner == owner
    }) {
        return (index, false);
    }
    let pairs = record
        .stages
        .iter()
        .filter(|row| {
            row.parent == Some(parent)
                && row.name == name
                && (row.policy.is_some() || row.owner.is_some())
        })
        .count();
    let folded = (policy.is_some() || owner.is_some()) && pairs >= 32;
    if folded {
        policy = None;
        owner = None;
        plus!(
            &mut record.loss.dimension_invocations,
            1,
            &mut record.saturated
        );
        record.detail_complete = false;
        if let Some(index) = record.stages.iter().position(|row| {
            row.parent == Some(parent)
                && row.name == name
                && row.policy.is_none()
                && row.owner.is_none()
        }) {
            record.stages[index].attribution_lost = true;
            return (index, false);
        }
    }
    if record.stages.len() >= MAX_ROWS {
        plus!(
            &mut record.loss.bucket_invocations,
            1,
            &mut record.saturated
        );
        record.detail_complete = false;
        record.stages[parent].counts_collapsed = true;
        return (parent, true);
    }
    let row = record.stages.len();
    record.stages.push(StageObservation::new(
        Some(parent),
        name,
        mode,
        policy,
        owner,
    ));
    if folded {
        record.stages[row].attribution_lost = true;
    }
    (row, false)
}
fn nearest<S: Subscriber + for<'a> LookupSpan<'a>>(
    id: &Id,
    ctx: &Context<'_, S>,
) -> Option<Arc<Mutex<Live>>> {
    let mut span = ctx.span(id);
    while let Some(current) = span {
        if let Some(live) = current.extensions().get::<Arc<Mutex<Live>>>() {
            return Some(Arc::clone(live));
        }
        span = current.parent();
    }
    None
}
impl<S> Layer<S> for ObservationLayer
where
    S: Subscriber + for<'a> LookupSpan<'a>,
{
    fn on_new_span(&self, attrs: &tracing::span::Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        if attrs.metadata().target() != TARGET {
            return;
        }
        let mut fields = Fields::default();
        attrs.record(&mut fields);
        let parent = attrs
            .parent()
            .and_then(|parent| nearest(parent, &ctx))
            .or_else(|| {
                ctx.lookup_current()
                    .and_then(|span| nearest(&span.id(), &ctx))
            });
        let (parent, suppressed) = parent.map_or((None, false), |span| {
            let span = locked(&span);
            (span.row, span.suppressed)
        });
        let live = Arc::new(Mutex::new(Live {
            row: None,
            parent,
            suppressed,
            entered: false,
            start: None,
            refusal: fields.refusal,
            policy: fields.policy,
            owner: fields.owner,
            unwound: false,
            closed: false,
        }));
        if let Some(span) = ctx.span(id) {
            span.extensions_mut().insert(Arc::clone(&live));
        }
        let mut state = locked(&self.state);
        if fields.malformed {
            plus!(
                &mut state.record.loss.invalid_updates,
                1,
                &mut state.record.saturated
            );
        }
        state.live.insert(id.into_u64(), live);
    }
    fn on_record(&self, id: &Id, values: &tracing::span::Record<'_>, ctx: Context<'_, S>) {
        let Some(live) = own(id, &ctx) else {
            return;
        };
        let mut fields = Fields::default();
        values.record(&mut fields);
        if let Some(refusal) = fields.refusal {
            let mut span = locked(&live);
            let conflict = span.refusal.is_some() && span.refusal != Some(refusal);
            if span.refusal.is_none() {
                span.refusal = Some(refusal);
            }
            drop(span);
            if conflict {
                let mut state = locked(&self.state);
                plus!(
                    &mut state.record.loss.invalid_updates,
                    1,
                    &mut state.record.saturated
                );
            }
        }
        if fields.policy.is_some() || fields.owner.is_some() {
            let mut span = locked(&live);
            if let Some(policy) = fields.policy {
                span.policy = Some(policy);
            }
            if let Some(owner) = fields.owner {
                span.owner = Some(owner);
            }
        }
        if fields.malformed {
            let mut state = locked(&self.state);
            plus!(
                &mut state.record.loss.invalid_updates,
                1,
                &mut state.record.saturated
            );
        }
    }
    fn on_enter(&self, id: &Id, ctx: Context<'_, S>) {
        let Some(span) = ctx.span(id) else {
            return;
        };
        if span.metadata().target() != TARGET {
            return;
        }
        let Some(live) = nearest(id, &ctx) else {
            return;
        };
        let mut item = locked(&live);
        let mut state = locked(&self.state);
        if state.frozen {
            return;
        }
        if item.entered {
            plus!(
                &mut state.record.loss.lifecycle_errors,
                1,
                &mut state.record.saturated
            );
            return;
        }
        item.entered = true;
        item.start = Some(Instant::now());
        if span.metadata().name() == "operation" {
            item.row = Some(0);
            state.record.stages[0].invocations = 1;
            return;
        }
        if item.suppressed {
            item.row = item.parent;
            item.start = None;
            plus!(
                &mut state.record.loss.bucket_invocations,
                1,
                &mut state.record.saturated
            );
            return;
        }
        let parent = item.parent.unwrap_or(0);
        let name = span.metadata().name();
        let valid_name = token(name);
        let name = if valid_name { name } else { "unknown" };
        let declared_mode = stage_mode(state.profile, name);
        let declared = declared_mode.is_some();
        if !declared {
            plus!(
                &mut state.record.loss.undeclared_stages,
                1,
                &mut state.record.saturated
            );
            state.record.detail_complete = false;
        }
        let invalid_dimension = item.policy.as_deref().is_some_and(|value| !token(value))
            || item.owner.as_deref().is_some_and(|value| !token(value));
        if invalid_dimension {
            plus!(
                &mut state.record.loss.dimension_invocations,
                1,
                &mut state.record.saturated
            );
            state.record.detail_complete = false;
        }
        let policy = item.policy.take().filter(|value| token(value));
        let owner = item.owner.take().filter(|value| token(value));
        let stage_mode = declared_mode.unwrap_or(StageMode::Unknown);
        let (row, suppressed) = row_for(&mut state.record, parent, name, policy, owner, stage_mode);
        if invalid_dimension && !suppressed {
            state.record.stages[row].attribution_lost = true;
        }
        item.row = Some(row);
        item.suppressed = suppressed;
        if suppressed {
            item.start = None;
        }
        drop(item);
        if !suppressed {
            plus!(
                &mut state.record.stages[row].invocations,
                1,
                &mut state.record.saturated
            );
            if let Some(descriptor) = stage_descriptor(state.profile, name) {
                let declared = state
                    .record
                    .counter_scope
                    .0
                    .iter()
                    .filter_map(|(counter, names)| {
                        names
                            .iter()
                            .any(|name| name == descriptor.name)
                            .then_some(*counter)
                    })
                    .collect::<Vec<_>>();
                for counter in declared {
                    state.record.stages[row].counts.entry(counter).or_default();
                }
            }
        }
    }
    fn on_exit(&self, id: &Id, ctx: Context<'_, S>) {
        let Some(live) = own(id, &ctx) else {
            return;
        };
        let mut item = locked(&live);
        if item.suppressed {
            item.unwound |= std::thread::panicking();
            return;
        }
        let mut state = locked(&self.state);
        if state.frozen {
            return;
        }
        let Some(start) = item.start.take() else {
            plus!(
                &mut state.record.loss.lifecycle_errors,
                1,
                &mut state.record.saturated
            );
            return;
        };
        item.unwound |= std::thread::panicking();
        if let Some(row) = item.row {
            let delta = nanos(start, &mut state.record.saturated);
            plus!(
                &mut state.record.stages[row].elapsed_ns,
                delta,
                &mut state.record.saturated
            );
        }
    }
    fn on_close(&self, id: Id, _ctx: Context<'_, S>) {
        let live = locked(&self.state).live.remove(&id.into_u64());
        let Some(live) = live else {
            return;
        };
        let mut item = locked(&live);
        let mut state = locked(&self.state);
        if state.frozen {
            return;
        }
        item.closed = true;
        if !item.entered {
            return;
        }
        if item.suppressed {
            let outcome = if item.unwound {
                StageOutcome::Unwound
            } else if item.refusal.is_some() {
                StageOutcome::Refused
            } else {
                StageOutcome::Completed
            };
            plus!(
                &mut state.record.loss.omitted_invocations,
                1,
                &mut state.record.saturated
            );
            let count = state
                .record
                .loss
                .omitted_outcomes
                .entry(outcome)
                .or_default();
            plus!(count, 1, &mut state.record.saturated);
            return;
        }
        if item.start.is_some() {
            plus!(
                &mut state.record.loss.lifecycle_errors,
                1,
                &mut state.record.saturated
            );
            item.unwound |= std::thread::panicking();
        }
        let Some(row) = item.row else {
            return;
        };
        let outcome = if item.unwound {
            StageOutcome::Unwound
        } else if item.refusal.is_some() {
            StageOutcome::Refused
        } else {
            StageOutcome::Completed
        };
        if row == 0 && !state.record.stages[0].outcomes.is_empty() {
            return;
        }
        let count = state.record.stages[row]
            .outcomes
            .entry(outcome)
            .or_default();
        plus!(count, 1, &mut state.record.saturated);
        if let Some(class) = item.refusal {
            let count = state.record.stages[row].failures.entry(class).or_default();
            plus!(count, 1, &mut state.record.saturated);
        }
    }
    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        if event.metadata().target() != TARGET {
            return;
        }
        let mut fields = Fields::default();
        event.record(&mut fields);
        let Some(id) = ctx.event_span(event).map(|span| span.id()) else {
            return;
        };
        let Some(live) = nearest(&id, &ctx) else {
            return;
        };
        let item = locked(&live);
        let row = item.row;
        let suppressed = item.suppressed;
        drop(item);
        let Some(row) = row else {
            return;
        };
        let mut state = locked(&self.state);
        if state.frozen {
            return;
        }
        if fields.malformed
            || fields.amount.is_none()
            || fields
                .counter
                .as_deref()
                .and_then(WorkCounter::parse)
                .is_none()
        {
            plus!(
                &mut state.record.loss.invalid_updates,
                1,
                &mut state.record.saturated
            );
            return;
        }
        let counter = fields
            .counter
            .as_deref()
            .and_then(WorkCounter::parse)
            .unwrap_or(WorkCounter::ChecksRun);
        let declared = state
            .record
            .counter_scope
            .0
            .get(&counter)
            .is_some_and(|scopes| {
                scopes
                    .iter()
                    .any(|scope| scope == &state.record.stages[row].name)
            });
        if !declared {
            plus!(
                &mut state.record.loss.undeclared_counters,
                1,
                &mut state.record.saturated
            );
            state.record.detail_complete = false;
        }
        let count = state.record.stages[row].counts.entry(counter).or_default();
        plus!(
            count,
            fields.amount.unwrap_or(0),
            &mut state.record.saturated
        );
        if suppressed {
            state.record.stages[row].counts_collapsed = true;
        }
    }
}

fn merge_rows(record: &mut OperationObservation, keep: usize, remove: usize) {
    let removed = record.stages.remove(remove);
    for row in &mut record.stages {
        if let Some(parent) = row.parent {
            row.parent = Some(match parent.cmp(&remove) {
                std::cmp::Ordering::Equal => keep,
                std::cmp::Ordering::Greater => parent - 1,
                std::cmp::Ordering::Less => parent,
            });
        }
    }
    let target = &mut record.stages[keep];
    plus!(
        &mut target.elapsed_ns,
        removed.elapsed_ns,
        &mut record.saturated
    );
    plus!(
        &mut target.invocations,
        removed.invocations,
        &mut record.saturated
    );
    for (outcome, amount) in removed.outcomes {
        let count = target.outcomes.entry(outcome).or_default();
        plus!(count, amount, &mut record.saturated);
    }
    for (failure, amount) in removed.failures {
        let count = target.failures.entry(failure).or_default();
        plus!(count, amount, &mut record.saturated);
    }
    for (counter, amount) in removed.counts {
        let count = target.counts.entry(counter).or_default();
        plus!(count, amount, &mut record.saturated);
    }
    target.attribution_lost = true;
    target.counts_collapsed |= removed.counts_collapsed;
    record.detail_complete = false;
    plus!(&mut record.loss.attribution_folds, 1, &mut record.saturated);
}
fn coalesce_paths(record: &mut OperationObservation) {
    loop {
        let duplicate = (1..record.stages.len()).find_map(|later| {
            let row = &record.stages[later];
            (0..later)
                .find(|earlier| {
                    let prior = &record.stages[*earlier];
                    prior.parent == row.parent
                        && prior.name == row.name
                        && prior.policy == row.policy
                        && prior.owner == row.owner
                })
                .map(|earlier| (earlier, later))
        });
        let Some((keep, remove)) = duplicate else {
            break;
        };
        merge_rows(record, keep, remove);
    }
}
fn fold_attribution(record: &mut OperationObservation) -> bool {
    let Some(index) = (1..record.stages.len()).find(|index| {
        let row = &record.stages[*index];
        row.policy.is_some() || row.owner.is_some()
    }) else {
        return false;
    };
    let row = &record.stages[index];
    let sibling = (1..record.stages.len()).find(|candidate| {
        let other = &record.stages[*candidate];
        other.parent == row.parent
            && other.name == row.name
            && other.policy.is_none()
            && other.owner.is_none()
    });
    plus!(
        &mut record.loss.dimension_invocations,
        row.invocations,
        &mut record.saturated
    );
    match sibling {
        Some(sibling) if sibling < index => merge_rows(record, sibling, index),
        Some(sibling) => {
            record.stages[index].policy = None;
            record.stages[index].owner = None;
            merge_rows(record, index, sibling);
        }
        None => {
            record.stages[index].policy = None;
            record.stages[index].owner = None;
            record.stages[index].attribution_lost = true;
            record.detail_complete = false;
            plus!(&mut record.loss.attribution_folds, 1, &mut record.saturated);
        }
    }
    true
}
fn fold_parent(record: &mut OperationObservation) {
    let mut depths = vec![0_usize; record.stages.len()];
    for index in 1..record.stages.len() {
        depths[index] = record.stages[index]
            .parent
            .and_then(|parent| depths.get(parent).copied())
            .unwrap_or(0)
            .saturating_add(1);
    }
    let Some(index) = (1..record.stages.len()).max_by_key(|index| (depths[*index], *index)) else {
        return;
    };
    let row = record.stages.remove(index);
    let parent = row.parent.unwrap_or(0);
    for child in &mut record.stages {
        if let Some(old_parent) = child.parent {
            child.parent = Some(match old_parent.cmp(&index) {
                std::cmp::Ordering::Equal => parent,
                std::cmp::Ordering::Greater => old_parent - 1,
                std::cmp::Ordering::Less => old_parent,
            });
        }
    }
    for (counter, amount) in row.counts {
        let count = record.stages[parent].counts.entry(counter).or_default();
        plus!(count, amount, &mut record.saturated);
    }
    for (class, amount) in row.failures {
        let count = record.stages[parent].failures.entry(class).or_default();
        plus!(count, amount, &mut record.saturated);
    }
    record.stages[parent].counts_collapsed = true;
    plus!(&mut record.loss.parent_folds, 1, &mut record.saturated);
    plus!(
        &mut record.loss.omitted_invocations,
        row.invocations,
        &mut record.saturated
    );
    for (outcome, amount) in row.outcomes {
        let count = record.loss.omitted_outcomes.entry(outcome).or_default();
        plus!(count, amount, &mut record.saturated);
    }
    record.detail_complete = false;
}
pub(crate) fn fit(record: &mut OperationObservation) {
    let nested = record
        .stages
        .iter()
        .any(|row| row.parent.is_some_and(|parent| parent != 0));
    let unpaired_attribution = record.stages.iter().enumerate().any(|(index, row)| {
        index != 0
            && (row.policy.is_some() || row.owner.is_some())
            && !record
                .stages
                .iter()
                .enumerate()
                .any(|(other_index, other)| {
                    other_index != index
                        && other.parent == row.parent
                        && other.name == row.name
                        && other.policy.is_none()
                        && other.owner.is_none()
                })
    });
    // Descendant coalescing changes later fold candidates. An unpaired
    // attribution may grow the JSON when cleared, so batch-end size cannot
    // prove that no earlier fold was the first one to fit.
    if nested || unpaired_attribution {
        fit_sequential(record);
        return;
    }
    while serde_json::to_vec(&*record).is_ok_and(|bytes| bytes.len() > MAX_PAYLOAD) {
        let before = record.clone();
        let batch = (record.stages.len() / 8).max(16);
        let mut folded = 0;
        for _ in 0..batch {
            if !fold_attribution(record) {
                if record.stages.len() <= 1 {
                    break;
                }
                fold_parent(record);
            }
            folded += 1;
        }
        if folded == 0 {
            break;
        }
        if serde_json::to_vec(&*record).is_ok_and(|bytes| bytes.len() <= MAX_PAYLOAD) {
            *record = before;
            for _ in 0..folded {
                if !fold_attribution(record) {
                    fold_parent(record);
                }
                if serde_json::to_vec(&*record).is_ok_and(|bytes| bytes.len() <= MAX_PAYLOAD) {
                    break;
                }
            }
            break;
        }
    }
}

fn fit_sequential(record: &mut OperationObservation) {
    while serde_json::to_vec(&*record).is_ok_and(|bytes| bytes.len() > MAX_PAYLOAD) {
        if fold_attribution(record) {
            coalesce_paths(record);
            continue;
        }
        if record.stages.len() <= 1 {
            break;
        }
        fold_parent(record);
    }
}
#[cfg(test)]
pub(crate) fn fit_sequential_reference(record: &mut OperationObservation) {
    fit_sequential(record);
}

/// Mark a typed refusal on the declared span field.
pub fn refuse(span: &Span, class: FailureClass) {
    span.record("refusal", class.wire());
}
/// Emit one typed counter update for a primitive call.
pub fn add(counter: WorkCounter, amount: u64) {
    use tracing::callsite::Callsite as _;
    let callsite = tracing::callsite!(
        name: "event packages/superloop-lint/src/observation.rs: counter",
        kind: tracing::metadata::Kind::EVENT,
        target: TARGET,
        level: Level::TRACE,
        fields: counter, amount
    );
    let meta = callsite.metadata();
    if tracing::dispatcher::get_default(|dispatch| dispatch.enabled(meta)) {
        let counter_name = counter.wire();
        let values: [Option<&dyn tracing::field::Value>; 2] = [Some(&counter_name), Some(&amount)];
        tracing::Event::dispatch(meta, &meta.fields().value_set_all(&values));
    }
}
pub use add as add_work;

/// Capture a library computation without changing its returned value.
pub fn record_operation<T>(
    profile: &'static OperationProfile,
    entry: Entry,
    body: impl FnOnce(&ObservationHandle) -> T,
) -> Recorded<T> {
    record_operation_at(profile, entry, Instant::now(), body)
}
/// Capture a CLI computation with its earliest clock sample.
pub fn record_operation_at<T>(
    profile: &'static OperationProfile,
    entry: Entry,
    start: Instant,
    body: impl FnOnce(&OperationScope) -> T,
) -> Recorded<T> {
    let (layer, handle) = initial(profile, entry, start);
    let subscriber = Registry::default().with(layer);
    let value = tracing::subscriber::with_default(subscriber, || {
        let root = crate::observation_span!("operation");
        let guard = root.enter();
        let value = body(&handle);
        drop(guard);
        value
    });
    Recorded {
        value,
        observation: handle.snapshot(),
    }
}

/// Span macro for observation stages. Names are static and dimensions explicit.
///
/// Construct through the current dispatcher so another thread's stale global
/// callsite-interest cache cannot discard a library capture's span.
#[macro_export]
macro_rules! observation_span {
    ($name:literal) => {{
        use tracing::callsite::Callsite as _;
        let callsite = tracing::callsite!(
            name: $name,
            kind: tracing::metadata::Kind::SPAN,
            target: $crate::observation::TARGET,
            level: tracing::Level::INFO,
            fields: policy, owner, refusal
        );
        let meta = callsite.metadata();
        let values: [Option<&dyn tracing::field::Value>; 3] = [None; 3];
        if tracing::dispatcher::get_default(|dispatch| dispatch.enabled(meta)) {
            tracing::Span::new(meta, &meta.fields().value_set_all(&values))
        } else {
            tracing::Span::none()
        }
    }};
}

impl StageScope {
    #[must_use]
    pub const fn new(span: Span) -> Self {
        Self { span }
    }
}
pub fn apply_attribution(span: &Span, attribution: Attribution<'_>) {
    if let Dimension::Name(value) = attribution.policy {
        span.record("policy", value);
    }
    if let Dimension::Name(value) = attribution.owner {
        span.record("owner", value);
    }
}

#[cfg(test)]
pub(crate) mod layer_tests {
    use super::*;

    /// Poisoning a callback lock cannot panic into the measured computation.
    ///
    /// # Panics
    /// Panics only if the fixed poisoned capture cannot recover.
    pub fn poisoned_observation_lock_is_recovered() {
        let (layer, handle) = layer(Entry::LibraryRoot, Instant::now());
        let state = Arc::clone(&handle.state);
        let poisoned = std::thread::spawn(move || {
            let _guard = locked(&state);
            panic!("poison the observation lock");
        });
        assert!(poisoned.join().is_err());
        tracing::subscriber::with_default(Registry::default().with(layer), || {
            let root = tracing::span!(target: TARGET, Level::INFO, "operation", refusal = tracing::field::Empty);
            let root_guard = root.enter();
            let stage_span = crate::observation_span!("labels.read");
            let stage_guard = stage_span.enter();
            add(WorkCounter::ReadAttempts, 1);
            drop(stage_guard);
            drop(stage_span);
            drop(root_guard);
        });
        let record = handle.snapshot();
        assert_eq!(record.stages[1].counts[&WorkCounter::ReadAttempts], 1);
        record.validate().expect("recovered record");
    }
}
