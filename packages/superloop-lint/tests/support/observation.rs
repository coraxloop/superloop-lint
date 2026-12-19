// SPDX-License-Identifier: GPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Torrust project contributors

//! Shared assertions for command observation records.

pub fn stderr_records(output: &std::process::Output) -> Vec<serde_json::Value> {
    output
        .stderr
        .split(|byte| *byte == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| serde_json::from_slice(line).expect("JSON stderr record"))
        .collect()
}

pub fn final_observation(output: &std::process::Output) -> serde_json::Value {
    let records = stderr_records(output);
    let observations: Vec<_> = records
        .iter()
        .filter(|record| record["kind"] == "observation")
        .collect();
    assert_eq!(observations.len(), 1, "{:?}", output.stderr);
    assert_eq!(records.last(), Some(observations[0]));
    observations[0]["fields"]["observation"].clone()
}

pub fn stage_by_path<'a>(payload: &'a serde_json::Value, path: &[&str]) -> &'a serde_json::Value {
    let stages = payload["stages"].as_array().expect("observation stages");
    let mut parent = None;
    let mut selected = None;
    for name in path {
        let (index, row) = stages
            .iter()
            .enumerate()
            .find(|(_, row)| {
                row["name"] == *name
                    && row["parent"]
                        .as_u64()
                        .and_then(|value| usize::try_from(value).ok())
                        == parent
            })
            .expect("stage path");
        parent = Some(index);
        selected = Some(row);
    }
    selected.expect("nonempty stage path")
}

pub fn assert_observation_records(
    output: &std::process::Output,
    expected_operation: &str,
    expected_schema: u64,
    expected_count: usize,
) {
    let records = stderr_records(output);
    let observations: Vec<_> = records
        .iter()
        .filter(|record| record["kind"] == "observation")
        .collect();
    assert_eq!(observations.len(), expected_count);
    assert_eq!(
        records.last(),
        observations.last().copied(),
        "observation must be last"
    );
    for record in observations {
        let payload = &record["fields"]["observation"];
        assert_eq!(payload["operation"], expected_operation);
        assert_eq!(payload["schema"], expected_schema);
    }
}

pub fn assert_check_refusal_records(output: &std::process::Output) {
    let records = stderr_records(output);
    assert_eq!(
        records.len(),
        1,
        "check refusal must emit one stderr record"
    );
    assert_eq!(
        records[0]["kind"], "observation",
        "observation must be last"
    );
}
