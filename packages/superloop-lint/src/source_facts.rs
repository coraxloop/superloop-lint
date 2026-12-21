// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Current-input Rust facts shared by the planned readers in one evaluation.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use crate::census::{TestFunction, scan_parsed_source};
use crate::constant::{ConstantDeclaration, scan_parsed_constants};
use crate::plan::ProfileSource;

type Key = (PathBuf, String);

struct Record {
    text: String,
    parse_error: Option<String>,
    tests: Option<Result<Vec<TestFunction>, String>>,
    constants: Option<Vec<ConstantDeclaration>>,
}

#[derive(Default)]
pub struct SourceFacts {
    tests: BTreeSet<Key>,
    constants: BTreeSet<Key>,
    records: BTreeMap<Key, Record>,
    #[cfg(test)]
    parses: usize,
}

impl SourceFacts {
    pub(crate) fn new(tests: &[ProfileSource], constants: &[ProfileSource]) -> Self {
        Self {
            tests: tests.iter().map(key).collect(),
            constants: constants.iter().map(key).collect(),
            ..Self::default()
        }
    }

    fn prepare(&mut self, package: &str, path: &Path, text: &str) -> &Record {
        let key = (path.to_path_buf(), package.to_owned());
        let stale = self
            .records
            .get(&key)
            .is_none_or(|record| record.text != text);
        if stale {
            use crate::observation::{WorkCounter as Counter, add_work};
            let parsed = {
                let _stage = crate::observation_span!("reader.rust").entered();
                add_work(Counter::ParseAttempts, 1);
                add_work(Counter::ParseRustAttempts, 1);
                #[cfg(test)]
                {
                    self.parses += 1;
                }
                syn::parse_file(text).inspect_err(|_| {
                    add_work(Counter::ParseFailures, 1);
                    add_work(Counter::ParseRustFailures, 1);
                })
            };
            let record = match parsed {
                Ok(file) => Record {
                    text: text.to_owned(),
                    parse_error: None,
                    tests: self
                        .tests
                        .contains(&key)
                        .then(|| scan_parsed_source(package, path, text, &file)),
                    constants: self
                        .constants
                        .contains(&key)
                        .then(|| scan_parsed_constants(package, path, text, &file)),
                },
                Err(error) => Record {
                    text: text.to_owned(),
                    parse_error: Some(error.to_string()),
                    tests: None,
                    constants: None,
                },
            };
            self.records.insert(key.clone(), record);
        }
        &self.records[&key]
    }

    pub(crate) fn tests(
        &mut self,
        package: &str,
        path: &Path,
        text: &str,
    ) -> Result<Vec<TestFunction>, String> {
        if crate::python::is_python(path) {
            return crate::census::scan_source(package, path, text);
        }
        let record = self.prepare(package, path, text);
        if let Some(error) = &record.parse_error {
            return Err(error.clone());
        }
        record.tests.clone().unwrap_or_else(|| {
            #[cfg(test)]
            {
                self.parses += 1;
            }
            crate::census::scan_source(package, path, text)
        })
    }

    pub(crate) fn constants(
        &mut self,
        package: &str,
        path: &Path,
        text: &str,
    ) -> Result<Vec<ConstantDeclaration>, String> {
        let record = self.prepare(package, path, text);
        if let Some(error) = &record.parse_error {
            return Err(error.clone());
        }
        record.constants.clone().map_or_else(
            || {
                #[cfg(test)]
                {
                    self.parses += 1;
                }
                crate::constant::scan_constants(package, path, text)
            },
            Ok,
        )
    }

    #[cfg(test)]
    pub(crate) const fn parse_count(&self) -> usize {
        self.parses
    }
}

fn key(source: &ProfileSource) -> Key {
    (source.path().to_path_buf(), source.package().to_owned())
}
