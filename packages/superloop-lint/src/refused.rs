// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Lexical refusals in selected owners' participating Markdown prose.
//!
//! # Test index
//!
//! | Test | Area | Claim |
//! |------|------|-------|
//! | [`recognizer_table`] | refused | Selected structural and declared lexical forms report their exact subjects; documented false negatives remain empty. |
//! | [`carrier_table`] | refused | Participating Markdown regions and destinations yield findings while display and label spans do not. Participating prose, code text and destinations preserve their carrier boundaries. |

use regex::Regex;
use std::collections::BTreeMap;
use std::sync::OnceLock;

use crate::carrier::Source;
use crate::declaration::RefusedEntry;
use crate::finding::{Finding, Location};
use crate::occurrence::{Reading, read_span};
use crate::pattern::{BytePath, path_bytes};
use crate::plan::PartitionPlan;
use crate::prose::is_parenthesized;
use crate::token::{
    Region, Role, is_complete_glob, markdown_code_spans, markdown_destinations, markdown_regions,
};

/// Observe only sources attributed to owners that activated this policy.
pub fn analyze(
    sources: &[Source],
    partition: &PartitionPlan,
    selected: &BTreeMap<String, RefusedEntry>,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    for source in sources {
        if !source
            .path()
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
        {
            continue;
        }
        let Some(bytes) = path_bytes(source.path()) else {
            continue;
        };
        let Ok(path) = BytePath::from_bytes(bytes) else {
            continue;
        };
        let Some(config) = partition.owner(&path).and_then(|owner| selected.get(owner)) else {
            continue;
        };
        analyze_source(source, config, &mut findings);
    }
    findings
}

fn analyze_source(source: &Source, config: &RefusedEntry, findings: &mut Vec<Finding>) {
    let text = source.text();
    for region in markdown_regions(text) {
        scan_region(source, config, &region, false, findings);
    }
    for region in markdown_destinations(text) {
        if region.is_email_autolink() {
            continue;
        }
        scan_region(source, config, &region, true, findings);
    }
    for span in markdown_code_spans(text) {
        if span.displayed() {
            continue;
        }
        if !matches!(
            read_span(
                span.interior(),
                is_parenthesized(text, span.offset(), span.end_offset())
            ),
            Reading::Text
        ) {
            continue;
        }
        let region =
            Region::from_source(span.interior_offset(), span.interior()).in_role(Role::Span);
        scan_region(source, config, &region, false, findings);
    }
}

fn scan_region(
    source: &Source,
    config: &RefusedEntry,
    region: &Region,
    destination: bool,
    findings: &mut Vec<Finding>,
) {
    let text = region.text();
    if destination {
        if config.classes.contains("relative-link") && is_relative_link(text) {
            findings.push(Finding::RefusedRelativeLink {
                text: text.to_owned(),
                location: Location::new(source.path(), source.text(), region.source_offset(0)),
            });
        } else if config.classes.contains("path") && !is_url(text) {
            let path = text.split(['?', '#']).next().unwrap_or(text);
            if let Some(subject) = path_subject(path, config) {
                findings.push(Finding::RefusedPath {
                    text: subject.to_owned(),
                    location: Location::new(source.path(), source.text(), region.source_offset(0)),
                });
            }
        }
        return;
    }
    let logical = region.logical_whitespace();
    scan_words(source, config, &logical, findings);
    scan_patterns(source, config, region, findings);
    let mut structural = Vec::new();
    scan_dates(source, config, &logical, &mut structural);
    scan_commits(source, config, region, &mut structural);
    scan_paths(source, config, region, &mut structural);
    resolve_structural(structural, findings);
}

fn resolve_structural(mut candidates: Vec<Finding>, findings: &mut Vec<Finding>) {
    fn span(finding: &Finding) -> (usize, usize, u8) {
        let start = finding.primary_location().map_or(0, Location::offset);
        let (length, priority) = match finding {
            Finding::RefusedDate { text, .. } => (text.len(), 0),
            Finding::RefusedCommitId { text, .. } => (text.len(), 1),
            Finding::RefusedPath { text, .. } => (text.len(), 2),
            _ => (0, 3),
        };
        (start, start + length, priority)
    }
    candidates.sort_by_key(|finding| {
        let (start, end, priority) = span(finding);
        (std::cmp::Reverse(end - start), priority, start)
    });
    let mut chosen = Vec::new();
    for candidate in candidates {
        let (start, end, _) = span(&candidate);
        if chosen.iter().all(|other| {
            let (other_start, other_end, _) = span(other);
            end <= other_start || other_end <= start
        }) {
            chosen.push(candidate);
        }
    }
    chosen.sort_by_key(|finding| finding.primary_location().map_or(0, Location::offset));
    findings.extend(chosen);
}

fn emit(
    source: &Source,
    region: &Region,
    at: usize,
    finding: impl FnOnce(Location) -> Finding,
) -> Finding {
    finding(Location::new(
        source.path(),
        source.text(),
        region.source_offset(at),
    ))
}

fn word_char(ch: char) -> bool {
    ch.is_alphanumeric() || ch == '_'
}

fn month_number(text: &str) -> Option<u32> {
    [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ]
    .iter()
    .position(|month| *month == text || month.get(..3) == Some(text))
    .and_then(|index| u32::try_from(index).ok().map(|value| value + 1))
}

fn calendar_day(year: Option<u32>, month: u32, day: u32) -> bool {
    let leap = year.is_none_or(|year| year % 4 == 0 && (year % 100 != 0 || year % 400 == 0));
    let limit = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        _ => return false,
    };
    day >= 1 && day <= limit
}

fn clock(text: &str) -> bool {
    let Some(value) = text.strip_suffix('Z') else {
        return false;
    };
    let mut parts = value.split(':');
    let hour = parts.next().and_then(|part| part.parse::<u32>().ok());
    let minute = parts.next().and_then(|part| part.parse::<u32>().ok());
    let second = parts
        .next()
        .and_then(|part| part.split('.').next())
        .and_then(|part| part.parse::<u32>().ok());
    hour.is_some_and(|hour| hour < 24)
        && minute.is_some_and(|minute| minute < 60)
        && second.is_none_or(|second| second < 60)
}

fn valid_date(candidate: &str) -> bool {
    if candidate.ends_with('Z') {
        if let Some((date, time)) = candidate.split_once('T') {
            return valid_date(date) && clock(time);
        }
        return clock(candidate);
    }
    let iso: Vec<_> = candidate.split('-').collect();
    if iso.len() == 3 && iso[0].len() == 4 && iso[1].len() == 2 && iso[2].len() == 2 {
        return iso[0]
            .parse::<u32>()
            .ok()
            .zip(iso[1].parse::<u32>().ok())
            .zip(iso[2].parse::<u32>().ok())
            .is_some_and(|((year, month), day)| calendar_day(Some(year), month, day));
    }
    let words: Vec<_> = candidate.trim_end_matches(',').split_whitespace().collect();
    match words.as_slice() {
        [day, month] if month_number(month).is_some() => day
            .parse::<u32>()
            .ok()
            .zip(month_number(month))
            .is_some_and(|(day, month)| calendar_day(None, month, day)),
        [day, month, year] if month_number(month).is_some() && year.len() == 4 => day
            .parse::<u32>()
            .ok()
            .zip(month_number(month))
            .zip(year.parse::<u32>().ok())
            .is_some_and(|((day, month), year)| calendar_day(Some(year), month, day)),
        [month, year] if year.len() == 4 => {
            month_number(month).is_some() && year.parse::<u32>().is_ok()
        }
        [month, day] => month_number(month)
            .zip(day.trim_end_matches(',').parse::<u32>().ok())
            .is_some_and(|(month, day)| calendar_day(None, month, day)),
        [month, day, year] => month_number(month)
            .zip(day.trim_end_matches(',').parse::<u32>().ok())
            .zip(year.parse::<u32>().ok())
            .is_some_and(|((month, day), year)| calendar_day(Some(year), month, day)),
        _ => false,
    }
}

fn scan_dates(
    source: &Source,
    config: &RefusedEntry,
    region: &Region,
    findings: &mut Vec<Finding>,
) {
    static PATTERNS: OnceLock<Vec<Regex>> = OnceLock::new();
    if !config.classes.contains("date") {
        return;
    }
    let patterns = PATTERNS.get_or_init(|| {
        let month = "(?:January|February|March|April|May|June|July|August|September|October|November|December|Jan|Feb|Mar|Apr|Jun|Jul|Aug|Sep|Oct|Nov|Dec)";
        [
            String::from(r"[0-9]{4}-[0-9]{2}-[0-9]{2}(?:T[0-9]{2}:[0-9]{2}(?::[0-9]{2}(?:\.[0-9]+)?)?Z)?"),
            String::from(r"[0-9]{2}:[0-9]{2}(?::[0-9]{2}(?:\.[0-9]+)?)?Z"),
            format!(r"[0-9]{{1,2}} {month}(?: [0-9]{{4}})?"),
            format!(r"{month}(?: [0-9]{{4}}| [0-9]{{1,2}}(?:,? [0-9]{{4}})?)"),
        ]
        .into_iter()
        .map(|pattern| Regex::new(&pattern).expect("fixed date expression"))
        .collect()
    });
    let text = region.text();
    let mut matches = Vec::new();
    for (index, regex) in patterns.iter().enumerate() {
        for found in regex.find_iter(text) {
            let at = found.start();
            let end = found.end();
            let preceded_by_day = index == 3
                && text[..at].ends_with(' ')
                && text[..at]
                    .split_whitespace()
                    .last()
                    .is_some_and(|word| word.len() <= 2 && word.parse::<u32>().is_ok());
            let dotted_abbreviation =
                found
                    .as_str()
                    .split_whitespace()
                    .last()
                    .is_some_and(|part| {
                        part.len() == 3 && part != "May" && month_number(part).is_some()
                    })
                    && text[end..].starts_with('.');
            if boundary(text, at, end)
                && !text[..at].ends_with('-')
                && !text[end..].starts_with('-')
                && !preceded_by_day
                && !dotted_abbreviation
                && valid_date(found.as_str())
            {
                matches.push((at, end));
            }
        }
    }
    matches.sort_by_key(|(at, end)| (*at, std::cmp::Reverse(end - at)));
    let mut last_end = 0;
    for (at, end) in matches {
        if at < last_end {
            continue;
        }
        let candidate = &text[at..end];
        findings.push(emit(source, region, at, |location| Finding::RefusedDate {
            text: candidate.to_owned(),
            location,
        }));
        last_end = end;
    }
}

fn boundary(text: &str, at: usize, end: usize) -> bool {
    !text[..at].chars().next_back().is_some_and(word_char)
        && !text[end..].chars().next().is_some_and(word_char)
}

fn scan_words(
    source: &Source,
    config: &RefusedEntry,
    region: &Region,
    findings: &mut Vec<Finding>,
) {
    let text = region.text();
    let mut words: Vec<_> = config.words.iter().collect();
    words.sort_by_key(|word| std::cmp::Reverse(word.len()));
    let mut at = 0;
    while at < text.len() {
        if let Some(word) = words.iter().find(|word| {
            text[at..].starts_with(word.as_str()) && boundary(text, at, at + word.len())
        }) {
            findings.push(emit(source, region, at, |location| Finding::RefusedWord {
                text: (*word).clone(),
                location,
            }));
            at += word.len();
        } else {
            at += text[at..].chars().next().map_or(1, char::len_utf8);
        }
    }
}

fn scan_patterns(
    source: &Source,
    config: &RefusedEntry,
    region: &Region,
    findings: &mut Vec<Finding>,
) {
    let text = region.text();
    let mut start = None;
    for (at, ch) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        if word_char(ch) {
            start.get_or_insert(at);
        } else if let Some(from) = start.take() {
            let candidate = &text[from..at];
            for (name, pattern) in &config.patterns {
                if pattern.admits(candidate) {
                    findings.push(emit(source, region, from, |location| {
                        Finding::RefusedPattern {
                            pattern: name.clone(),
                            text: candidate.to_owned(),
                            location,
                        }
                    }));
                }
            }
        }
    }
}

fn commit_id(text: &str) -> bool {
    (7..=40).contains(&text.len())
        && text
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        && text.bytes().any(|byte| (b'a'..=b'f').contains(&byte))
        && !matches!(
            text.as_bytes(),
            [b'1'..=b'9', b'e', rest @ ..] if rest.iter().all(u8::is_ascii_digit)
        )
}

fn scan_commits(
    source: &Source,
    config: &RefusedEntry,
    region: &Region,
    findings: &mut Vec<Finding>,
) {
    if !config.classes.contains("commit-id") {
        return;
    }
    let text = region.text();
    if region.role() == Role::Span && commit_id(text) {
        findings.push(emit(source, region, 0, |location| {
            Finding::RefusedCommitId {
                text: text.to_owned(),
                location,
            }
        }));
        return;
    }
    for (at, token) in tokens(text, |ch| ch.is_ascii_hexdigit()) {
        if token.len() == 40 && commit_id(token) && boundary(text, at, at + token.len()) {
            findings.push(emit(source, region, at, |location| {
                Finding::RefusedCommitId {
                    text: token.to_owned(),
                    location,
                }
            }));
        }
    }
}

fn is_url(text: &str) -> bool {
    text.starts_with("//")
        || text.find(':').is_some_and(|at| {
            at > 0
                && text.as_bytes()[0].is_ascii_alphabetic()
                && text[..at]
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'+' | b'-' | b'.'))
        })
}

fn is_relative_link(text: &str) -> bool {
    !text.is_empty() && !text.starts_with('#') && !is_url(text)
}

fn tokens(text: &str, include: impl Fn(char) -> bool) -> Vec<(usize, &str)> {
    let mut found = Vec::new();
    let mut start = None;
    for (at, ch) in text
        .char_indices()
        .chain(std::iter::once((text.len(), ' ')))
    {
        if include(ch) {
            start.get_or_insert(at);
        } else if let Some(from) = start.take() {
            found.push((from, &text[from..at]));
        }
    }
    found
}

fn path_subject<'a>(token: &'a str, config: &RefusedEntry) -> Option<&'a str> {
    let mut token = token;
    loop {
        let trimmed = token
            .trim_start_matches(['"', '\'', '(', '[', '<'])
            .trim_end_matches(|ch: char| {
                matches!(
                    ch,
                    '"' | '\'' | ')' | ']' | '>' | ',' | ';' | '!' | '.' | ':' | '?'
                )
            });
        if trimmed == token {
            break;
        }
        token = trimmed;
    }
    let token = token
        .rsplit_once(':')
        .filter(|(_, suffix)| {
            !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
        })
        .map_or(token, |(path, _)| path);
    let token = token
        .rsplit_once(':')
        .filter(|(_, suffix)| {
            !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
        })
        .map_or(token, |(path, _)| path);
    let mut stripped = token;
    while let Some(rest) = stripped
        .strip_prefix("../")
        .or_else(|| stripped.strip_prefix("./"))
    {
        stripped = rest;
    }
    if stripped.is_empty()
        || stripped.starts_with('/')
        || is_url(stripped)
        || (!stripped.contains('/')
            && (stripped.contains('*') || stripped.contains('?'))
            && is_complete_glob(stripped))
    {
        return None;
    }
    let first = stripped.split('/').next().unwrap_or(stripped);
    if stripped.contains('/') && config.path_roots.contains(first) {
        return Some(token);
    }
    let final_component = stripped.rsplit('/').next().unwrap_or(stripped);
    if !stripped.contains('/')
        && final_component.split('.').count() >= 3
        && final_component
            .split('.')
            .all(|part| !part.is_empty() && part.chars().all(word_char))
        && !token.starts_with("./")
        && !token.starts_with("../")
    {
        return None;
    }
    let (stem, suffix) = final_component.rsplit_once('.')?;
    if stem.is_empty() {
        return None;
    }
    config.file_suffixes.contains(suffix).then_some(token)
}

fn scan_paths(
    source: &Source,
    config: &RefusedEntry,
    region: &Region,
    findings: &mut Vec<Finding>,
) {
    if !config.classes.contains("path") {
        return;
    }
    let text = region.text();
    for (at, token) in tokens(text, |ch| !ch.is_whitespace()) {
        if let Some(subject) = path_subject(token, config) {
            findings.push(emit(
                source,
                region,
                at + token.find(subject).unwrap_or(0),
                |location| Finding::RefusedPath {
                    text: subject.to_owned(),
                    location,
                },
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{RefusedEntry, Region, Source, analyze_source, scan_region};
    use crate::declaration::AbnfPattern;
    use crate::finding::Finding;
    use crate::token::Role;
    use std::collections::BTreeMap;

    fn config() -> RefusedEntry {
        RefusedEntry {
            classes: ["date", "commit-id", "path", "relative-link"]
                .map(str::to_owned)
                .into(),
            path_roots: ["src", "docs", "target"].map(str::to_owned).into(),
            file_suffixes: ["rs", "md", "toml"].map(str::to_owned).into(),
            words: [
                "release branch",
                "branch",
                "backport",
                "cargo",
                "workspace",
                "upstream",
                "ArenaBox",
            ]
            .map(str::to_owned)
            .into(),
            patterns: BTreeMap::from([(
                "compiler-code".to_owned(),
                AbnfPattern::parse("%s\"E0\" 3DIGIT").expect("valid fixture pattern"),
            )]),
        }
    }

    /// Selected structural and declared lexical forms report their exact subjects; documented false negatives remain empty.
    ///
    ///
    /// ´claim:refused:recognizer-table´
    /// ´test:unit:recognizer-table´
    #[test]
    fn recognizer_table() {
        let config = config();
        let rows: &[(&str, &[&str])] = &[
            ("2024-02-29", &["refused_date"]),
            ("2023-02-29", &[]),
            ("0001-02-03", &["refused_date"]),
            ("29 Feb", &["refused_date"]),
            ("Feb 29", &["refused_date"]),
            ("29 February", &["refused_date"]),
            ("February 30", &[]),
            ("October 2021", &["refused_date"]),
            ("October 10, 2021", &["refused_date"]),
            ("10 Oct 2021", &["refused_date"]),
            ("Oct 10", &["refused_date"]),
            ("3 May 2024.", &["refused_date"]),
            ("3 May.", &["refused_date"]),
            ("in May 2024.", &["refused_date"]),
            ("10 Oct 2021.", &["refused_date"]),
            ("Oct 2021.", &["refused_date"]),
            ("Oct 10.", &["refused_date"]),
            ("3 Jan.", &[]),
            ("2024-01-01T10:20Z", &["refused_date"]),
            ("2024-01-01T10:20:30.123Z", &["refused_date"]),
            ("12:30:45.123Z", &["refused_date"]),
            ("2024-01-01T24:00Z", &[]),
            ("Jan. 1", &[]),
            ("october 2021", &[]),
            ("20211102173700", &[]),
            ("Section 3 may", &[]),
            ("0001-02-03-04", &[]),
            ("2024-01-01-02", &[]),
            ("29 February 2023", &[]),
            ("32 January 2024", &[]),
            ("3 Jan. 2021", &[]),
            ("3 Jan.", &[]),
            ("12:30Z", &["refused_date"]),
            ("release branch", &["refused_word"]),
            ("release\tbranch", &["refused_word"]),
            ("branch backport", &["refused_word", "refused_word"]),
            ("cargo workspace upstream ArenaBox", &["refused_word"; 4]),
            ("October\t2021", &["refused_date"]),
            ("error[E0123]", &["refused_pattern"]),
            ("E0123/E0456", &["refused_pattern", "refused_pattern"]),
            ("io.example.transport.cddl", &[]),
            ("config.local.toml", &[]),
            ("foo.v2.md", &[]),
            ("docs/foo.v2.md", &["refused_path"]),
            ("./config.local.toml", &["refused_path"]),
            ("../src/lib.rs", &["refused_path"]),
            ("crates/foo/Cargo.toml", &["refused_path"]),
            ("docs/", &["refused_path"]),
            ("../../src/lib.rs:12", &["refused_path"]),
            ("docs/spec.md:12:3", &["refused_path"]),
            ("(docs/spec.md).", &["refused_path"]),
            ("[src/lib.rs].", &["refused_path"]),
            ("\"Cargo.toml\".", &["refused_path"]),
            ("(docs/spec.md:12).", &["refused_path"]),
            ("Cargo.toml:", &["refused_path"]),
            ("Cargo.toml?", &["refused_path"]),
            ("src/lib.rs:", &["refused_path"]),
            ("src/lib.rs?", &["refused_path"]),
            (".rs", &[]),
            (".md", &[]),
            (".toml", &[]),
            ("*.md", &[]),
            ("*.rs", &[]),
            ("foo[1].rs", &["refused_path"]),
            ("./../src/lib.rs", &["refused_path"]),
            ("(docs/2024-02-29.md).", &["refused_path"]),
            (
                "src/abcdef1234567890abcdef1234567890abcdef12.rs",
                &["refused_path"],
            ),
            ("docs/2024-02-29.md", &["refused_path"]),
            ("target/name", &["refused_path"]),
            ("foo/bar", &[]),
            ("/absolute/file.rs", &[]),
            (".hidden", &[]),
            ("//example.test/a.md", &[]),
            ("https://example.test/a.md", &[]),
            ("944b90be..1033ad3", &[]),
            ("abcdefa", &[]),
            ("ABCDEF1", &[]),
            ("1000000", &[]),
            ("4294967295", &[]),
            ("The repository is ready for release.", &[]),
            (
                "abcdef1234567890abcdef1234567890abcdef12",
                &["refused_commit_id"],
            ),
        ];
        for (text, expected) in rows {
            let source = Source::new("docs/a.md", *text);
            let region = Region::from_source(0, text);
            let mut found = Vec::new();
            scan_region(&source, &config, &region, false, &mut found);
            let codes: Vec<_> = found.iter().map(crate::finding::Finding::code).collect();
            assert_eq!(codes, *expected, "{text}");
        }
        recognizer_context_rows(&config);
        recognizer_bare_commit_numeral_rows(&config);
    }

    fn recognizer_bare_commit_numeral_rows(config: &RefusedEntry) {
        for (text, expected) in [
            ("1e00000000000000000000000000000000000000", &[][..]),
            (
                "0e00000000000000000000000000000000000000",
                &["refused_commit_id"][..],
            ),
            (
                "12e0000000000000000000000000000000000000",
                &["refused_commit_id"][..],
            ),
            (
                "1e0000000000000000000000000000000000000a",
                &["refused_commit_id"][..],
            ),
        ] {
            let source = Source::new("docs/a.md", text);
            let region = Region::from_source(0, text);
            let mut found = Vec::new();
            scan_region(&source, config, &region, false, &mut found);
            assert_eq!(
                found
                    .iter()
                    .map(crate::finding::Finding::code)
                    .collect::<Vec<_>>(),
                expected,
                "bare {text}"
            );
        }
    }

    fn recognizer_context_rows(config: &RefusedEntry) {
        for (text, expected) in [
            ("abcdefa", &["refused_commit_id"][..]),
            ("1000000", &[][..]),
            ("20211102173700", &[][..]),
            ("1e1000000", &[][..]),
            ("9e999999", &[][..]),
            ("1e10000", &[][..]),
            ("12e34567", &["refused_commit_id"][..]),
            ("00415e3", &["refused_commit_id"][..]),
            ("0e123456", &["refused_commit_id"][..]),
            ("10e12345", &["refused_commit_id"][..]),
            ("1e00000000000000000000000000000000000000", &[][..]),
            ("1e100000a", &["refused_commit_id"][..]),
            ("1ee100000", &["refused_commit_id"][..]),
            ("1a1000000", &["refused_commit_id"][..]),
            ("ABCDEF1", &[][..]),
            ("944b90be..1033ad3", &[][..]),
            ("io.example.transport.cddl", &[][..]),
            ("config.local.toml", &[][..]),
        ] {
            let source = Source::new("docs/a.md", text);
            let region = Region::from_source(0, text).in_role(Role::Span);
            let mut found = Vec::new();
            scan_region(&source, config, &region, false, &mut found);
            assert_eq!(
                found
                    .iter()
                    .map(crate::finding::Finding::code)
                    .collect::<Vec<_>>(),
                expected,
                "code span {text}"
            );
        }
        let source = Source::new("docs/a.md", "(docs/spec.md). and Cargo.toml:");
        let region = Region::from_source(0, source.text());
        let mut found = Vec::new();
        scan_region(&source, config, &region, false, &mut found);
        assert!(found.iter().any(|finding| matches!(
            finding,
            crate::finding::Finding::RefusedPath { text, .. } if text == "docs/spec.md"
        )));
        assert!(found.iter().any(|finding| matches!(
            finding,
            crate::finding::Finding::RefusedPath { text, .. } if text == "Cargo.toml"
        )));
        for (prose, code, subject) in [
            ("See docs/spec.md:12:3.", "refused_path", "docs/spec.md"),
            ("(\"Cargo.toml\").", "refused_path", "Cargo.toml"),
            ("In October\n2021.", "refused_date", "October 2021"),
            (
                "At abcdef1234567890abcdef1234567890abcdef12.",
                "refused_commit_id",
                "abcdef1234567890abcdef1234567890abcdef12",
            ),
        ] {
            let source = Source::new("docs/a.md", prose);
            let region = Region::from_source(0, prose);
            let mut found = Vec::new();
            scan_region(&source, config, &region, false, &mut found);
            let match_found = found
                .iter()
                .find(|finding| finding.code() == code)
                .expect(prose);
            let (Finding::RefusedPath { text: actual, .. }
            | Finding::RefusedDate { text: actual, .. }
            | Finding::RefusedCommitId { text: actual, .. }) = match_found
            else {
                panic!("unexpected finding: {match_found:?}");
            };
            assert_eq!(actual, subject, "{prose}");
            assert_eq!(
                match_found.primary_location().expect("location").offset(),
                prose
                    .find(subject.split_whitespace().next().expect("subject part"))
                    .expect("source position")
            );
        }
    }

    /// Participating Markdown regions and destinations yield findings while display and label spans do not.
    ///
    /// Participating prose, code text and destinations preserve their carrier boundaries.
    ///
    /// ´claim:refused:carrier-table´
    /// ´test:unit:carrier-table´
    #[test]
    fn carrier_table() {
        let text = "cargo here.\n\n| term | note |\n|---|---|\n| cargo | kept |\n\n> cargo quoted.\n\n`cargo` and `abcdefa` and `rule:demo:cargo` and `[CI-DESIGN-rule:demo:cargo]` and (`[CI-DESIGN-rule:demo:cargo]`) and (`rule:demo:cargo`).\n\n```text\ncargo\n```\n\n``cargo``\n\n[src/lib.rs] and src/foo[1].rs and escaped\\_name.md.\n\n[doc](docs/spec.md#framing) ![image](LICENSE-CODE)\n";
        let source = Source::new("docs/a.md", text);
        let mut findings = Vec::new();
        analyze_source(&source, &config(), &mut findings);
        let codes: Vec<_> = findings.iter().map(crate::finding::Finding::code).collect();
        assert_eq!(
            codes.iter().filter(|code| **code == "refused_word").count(),
            4,
            "{findings:?}"
        );
        assert_eq!(
            codes
                .iter()
                .filter(|code| **code == "refused_commit_id")
                .count(),
            1
        );
        assert_eq!(
            codes
                .iter()
                .filter(|code| **code == "refused_relative_link")
                .count(),
            2
        );
        for finding in &findings {
            let location = finding.primary_location().expect("mapped finding");
            assert_eq!(location.path(), source.path());
        }
        assert!(findings.iter().any(|finding| matches!(
            finding,
            crate::finding::Finding::RefusedPath { text: subject, location }
                if subject == "src/lib.rs" && location.offset() == text.find("src/lib.rs").expect("fixture path")
        )));
        for expected in ["| cargo | kept |", "> cargo quoted."] {
            let start = text.find(expected).expect("carrier row") + 2;
            assert!(
                findings.iter().any(|finding| matches!(
                    finding,
                    Finding::RefusedWord { text, location }
                        if text == "cargo" && location.offset() == start
                )),
                "{expected}: {findings:?}"
            );
        }
        let mut without_links = config();
        without_links.classes.remove("relative-link");
        let mut fallback = Vec::new();
        analyze_source(&source, &without_links, &mut fallback);
        assert_eq!(
            fallback
                .iter()
                .filter(|finding| finding.code() == "refused_path")
                .count(),
            4
        );
        assert!(fallback.iter().any(|finding| matches!(
            finding,
            crate::finding::Finding::RefusedPath { text, .. } if text == "escaped_name.md"
        )));
        let email = Source::new(
            "docs/a.md",
            "<someone@example.org> [mail](someone@example.org) [doc](spec.md?view#part)",
        );
        let mut email_findings = Vec::new();
        analyze_source(&email, &config(), &mut email_findings);
        let links: Vec<_> = email_findings
            .iter()
            .filter_map(|finding| match finding {
                Finding::RefusedRelativeLink { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(links, ["someone@example.org", "spec.md?view#part"]);
    }
}
