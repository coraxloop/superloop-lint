// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Test owners that read labels for syntax alone.

/// Activate syntax for each named owner alongside the fixture's other programmes.
pub fn syntax_only(owners: &[&str], extra: &str) -> String {
    let rows = owners
        .iter()
        .map(|owner| format!("{{ owner = {owner:?}, policy = \"labels.mints-well-formed\" }}"))
        .collect::<Vec<_>>()
        .join(", ");
    let separator = if extra.is_empty() { "" } else { ", " };
    format!(
        "policies = [{extra}{separator}{rows}]\n{}",
        omissions(owners, &[])
    )
}

/// Keep partial label policies explicit in declarations used by more than one test.
pub fn omissions(owners: &[&str], enabled: &[&str]) -> String {
    let checks = [
        "labels.mints-unique",
        "labels.mints-kind-conform",
        "labels.citations-local-resolve",
        "labels.citations-import-form",
        "labels.citations-imported-resolve",
        "labels.citations-layer-conform",
        "labels.generated-regions-conform",
    ];
    let off: Vec<_> = checks
        .into_iter()
        .filter(|name| !enabled.contains(name))
        .collect();
    format!("omitted_label_checks = [{{ owners = {owners:?}, policies = {off:?} }}]\n")
}
