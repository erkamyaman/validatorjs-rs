//! Replays every case recorded from validator.js against the Rust crate, without Node.
//!
//! `cases/cases.jsonl.gz` holds one call per line: the function, its arguments, and what
//! validator.js returned (`ok`) or threw (`error_type`, `error`). A case listed in
//! `cases/known-diffs.jsonl` may differ (strings with lone surrogates, which a Rust `&str` cannot
//! hold); every other case must match exactly, error messages included.
//!
//! `CASES_FN=isEmail,isURL` limits the run to those functions; `CASES_SHOW=20` prints more
//! mismatches per function.

use std::collections::{BTreeMap, HashSet};
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

use serde_json::Value;
use validatorjs_verify::dispatch;

fn cases_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../cases")
}

fn read_lines(name: &str) -> Vec<String> {
    let path = cases_dir().join(name);
    let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    if name.ends_with(".gz") {
        BufReader::new(flate2::read::GzDecoder::new(file))
            .lines()
            .map(Result::unwrap)
            .collect()
    } else {
        BufReader::new(file).lines().map(Result::unwrap).collect()
    }
}

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => {
            x.len() == y.len() && x.iter().zip(y).all(|(a, b)| same(a, b))
        }
        (Value::Object(x), Value::Object(y)) => {
            x.len() == y.len() && x.iter().all(|(k, v)| y.get(k).is_some_and(|w| same(v, w)))
        }
        _ => a == b,
    }
}

#[test]
fn every_recorded_case_matches() {
    let only: Option<HashSet<String>> = std::env::var("CASES_FN")
        .ok()
        .map(|s| s.split(',').map(str::to_string).collect());
    let show: usize = std::env::var("CASES_SHOW")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let known: HashSet<String> = if cases_dir().join("known-diffs.jsonl").exists() {
        read_lines("known-diffs.jsonl")
            .into_iter()
            .map(|l| {
                let v: Value = serde_json::from_str(&l).unwrap();
                serde_json::to_string(&serde_json::json!({ "fn": v["fn"], "args": v["args"] }))
                    .unwrap()
            })
            .collect()
    } else {
        HashSet::new()
    };

    let mut total = 0usize;
    let mut matched = 0usize;
    let mut known_hit = 0usize;
    let mut failures: BTreeMap<String, (usize, Vec<String>)> = BTreeMap::new();
    for line in read_lines("cases.jsonl.gz") {
        let case: Value = serde_json::from_str(&line).unwrap();
        let name = case["fn"].as_str().unwrap().to_string();
        if only.as_ref().is_some_and(|o| !o.contains(&name)) {
            continue;
        }
        total += 1;
        let args = case["args"].as_array().cloned().unwrap_or_default();
        let got = std::panic::catch_unwind(|| dispatch::call(&name, &args))
            .unwrap_or_else(|p| {
                let msg = p
                    .downcast_ref::<String>()
                    .cloned()
                    .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                    .unwrap_or_default();
                Some(Err(format!("panic: {msg}")))
            })
            .unwrap_or_else(|| Err(format!("unknown function {name}")));
        let ok = match (&got, case.get("ok"), case.get("error")) {
            (Ok(v), Some(want), None) => same(v, want),
            (Err(e), None, Some(msg)) => {
                let msg = msg.as_str().unwrap_or_default();
                let want = match case["error_type"].as_str().unwrap_or("Error") {
                    "Error" => msg.to_string(),
                    class => format!("{class}: {msg}"),
                };
                *e == want
            }
            _ => false,
        };
        if ok {
            matched += 1;
            continue;
        }
        let key =
            serde_json::to_string(&serde_json::json!({ "fn": case["fn"], "args": case["args"] }))
                .unwrap();
        if known.contains(&key) {
            known_hit += 1;
            continue;
        }
        let entry = failures.entry(name).or_default();
        entry.0 += 1;
        if entry.1.len() < show {
            let want = case
                .get("ok")
                .map(|v| format!("ok {v}"))
                .unwrap_or_else(|| format!("{}: {}", case["error_type"], case["error"]));
            entry.1.push(format!(
                "    args {}\n      want {want}\n      got  {got:?}",
                serde_json::to_string(&case["args"]).unwrap()
            ));
        }
    }
    let failed: usize = failures.values().map(|f| f.0).sum();
    println!("{matched}/{total} cases match, {known_hit} known differences, {failed} mismatches");
    for (name, (count, examples)) in &failures {
        println!("  {name}: {count} mismatches");
        for e in examples {
            println!("{e}");
        }
    }
    assert!(total > 0, "no cases selected");
    assert_eq!(
        failed, 0,
        "{failed} of {total} cases differ from validator.js"
    );
}
