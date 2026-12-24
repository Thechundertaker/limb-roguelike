//! Census snapshots: values that only record "what the data holds today"
//! (counts, lists of species or parts, the fingerprint hashes) live in
//! `src/tests/snapshots.txt` instead of as constants in the tests, so a
//! creature batch re-pins them with one command instead of hand edits.
//!
//! `snapshot(key, value)` compares `value` with the file's entry for
//! `key`. With `UPDATE_SNAPSHOTS=1` set it writes the entry instead:
//! `UPDATE_SNAPSHOTS=1 cargo test --release <test>`, then read
//! `git diff src/tests/snapshots.txt` and explain the change in the PR.
//!
//! File format: comment lines starting with `#` at the top, then one
//! entry per key, sorted by key: a `[key]` line, the value's lines, and
//! a blank line.

use std::collections::BTreeMap;
use std::sync::Mutex;

/// Serialises every read-modify-write of the file (tests run in parallel).
static LOCK: Mutex<()> = Mutex::new(());

fn path() -> String {
    format!("{}/src/tests/snapshots.txt", env!("CARGO_MANIFEST_DIR"))
}

/// The file's leading comment and its entries.
fn parse(text: &str) -> (Vec<String>, BTreeMap<String, Vec<String>>) {
    let mut head = Vec::new();
    let mut entries: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut current: Option<String> = None;
    for line in text.lines() {
        if let Some(key) = header(line) {
            current = Some(key.to_string());
            entries.entry(key.to_string()).or_default();
        } else if let Some(k) = &current {
            entries.get_mut(k).unwrap().push(line.to_string());
        } else {
            head.push(line.to_string());
        }
    }
    for lines in entries.values_mut() {
        while lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
    }
    while head.last().is_some_and(|l| l.is_empty()) {
        head.pop();
    }
    (head, entries)
}

fn header(line: &str) -> Option<&str> {
    line.strip_prefix('[')?.strip_suffix(']')
}

fn render(head: &[String], entries: &BTreeMap<String, Vec<String>>) -> String {
    let mut out = String::new();
    for l in head {
        out.push_str(l);
        out.push('\n');
    }
    for (k, lines) in entries {
        out.push('\n');
        out.push_str(&format!("[{k}]\n"));
        for l in lines {
            out.push_str(l);
            out.push('\n');
        }
    }
    out
}

/// The lines that differ, as `-` (expected) and `+` (actual) lines, from a
/// longest-common-subsequence match of the two.
fn diff(want: &[String], got: &[String]) -> String {
    let (n, m) = (want.len(), got.len());
    let mut lcs = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if want[i] == got[j] { lcs[i + 1][j + 1] + 1 } else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut out = String::new();
    while i < n || j < m {
        if i < n && j < m && want[i] == got[j] {
            i += 1;
            j += 1;
        } else if i < n && (j == m || lcs[i + 1][j] >= lcs[i][j + 1]) {
            out.push_str(&format!("  - line {:>4}: {}\n", i + 1, want[i]));
            i += 1;
        } else {
            out.push_str(&format!("  + line {:>4}: {}\n", j + 1, got[j]));
            j += 1;
        }
    }
    out
}

/// Check `value` against the snapshot entry `key` (or write it, with
/// `UPDATE_SNAPSHOTS=1`). Keys are short names such as
/// `fingerprint.floors`; values are plain text, one item per line.
pub fn snapshot(key: &str, value: &str) {
    assert!(!key.is_empty() && !key.contains(['[', ']', '\n']), "bad snapshot key {key:?}");
    let got: Vec<String> = value.trim_end_matches('\n').lines().map(|l| l.trim_end().to_string()).collect();
    for l in &got {
        assert!(header(l).is_none(), "snapshot {key}: a value line may not look like a [key] header: {l:?}");
    }
    let update = std::env::var("UPDATE_SNAPSHOTS").is_ok_and(|v| v == "1");
    let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let text = std::fs::read_to_string(path()).unwrap_or_default();
    let (head, mut entries) = parse(&text);
    let want = entries.get(key);
    if want == Some(&got) {
        return;
    }
    if update {
        entries.insert(key.to_string(), got);
        std::fs::write(path(), render(&head, &entries)).expect("write snapshots.txt");
        println!("snapshot [{key}] updated");
        return;
    }
    let hint = "run `UPDATE_SNAPSHOTS=1 cargo test --release <test>` and explain the diff in the PR";
    match want {
        None => panic!("no snapshot [{key}] in src/tests/snapshots.txt; {hint}"),
        Some(want) => panic!("snapshot [{key}] changed (- expected, + actual):\n{}{hint}", diff(want, &got)),
    }
}

#[test]
fn the_snapshot_file_is_sorted_and_round_trips() {
    let text = {
        let _guard = LOCK.lock().unwrap_or_else(|e| e.into_inner());
        std::fs::read_to_string(path()).expect("src/tests/snapshots.txt")
    };
    let (head, entries) = parse(&text);
    assert_eq!(
        render(&head, &entries),
        text,
        "snapshots.txt is not in its written form (sorted keys, one blank line between)"
    );
}

#[test]
fn the_diff_shows_only_changed_lines() {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    let d = diff(&s(&["a", "b", "c"]), &s(&["a", "x", "c", "d"]));
    assert_eq!(d, "  - line    2: b\n  + line    2: x\n  + line    4: d\n");
}
