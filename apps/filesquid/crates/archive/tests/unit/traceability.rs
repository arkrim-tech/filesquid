//! Feature files and the crate SRS stay in step: every scenario is tagged
//! with at least one `AR-S-` row, and every tag names a row of
//! `resources/srs.md`.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Most feature files read (AGENTS.md section 22).
const MAX_FEATURE_FILES: usize = 256;

/// The crate directory.
fn crate_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// Every `AR-S-NNN` ID that starts a requirement row of the crate SRS.
fn srs_rows() -> BTreeSet<String> {
    let srs = fs::read_to_string(crate_dir().join("resources/srs.md")).expect("srs.md");
    srs.lines()
        .filter_map(|line| line.strip_prefix("| AR-S-"))
        .map(|rest| format!("AR-S-{}", &rest[..3]))
        .collect()
}

/// `(file name, text)` of every feature file, sorted by name.
fn feature_files() -> Vec<(String, String)> {
    let dir = crate_dir().join("tests/features");
    let mut entries = fs::read_dir(dir).expect("tests/features");
    let mut files = Vec::new();
    for _ in 0..MAX_FEATURE_FILES {
        let Some(entry) = entries.next() else {
            files.sort();
            return files;
        };
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|ext| ext == "feature") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .to_string();
            files.push((name, fs::read_to_string(&path).expect("feature")));
        }
    }
    assert!(
        entries.next().is_none(),
        "more than {MAX_FEATURE_FILES} entries in tests/features; raise MAX_FEATURE_FILES after review"
    );
    files.sort();
    files
}

/// The `AR-S-` tags on a tag line such as `  @AR-S-001 @AR-S-002`.
fn tags_of(line: &str) -> Vec<String> {
    line.split_whitespace()
        .filter_map(|word| word.strip_prefix('@'))
        .filter(|tag| tag.starts_with("AR-S-"))
        .map(str::to_string)
        .collect()
}

/// Every tag used in `text`, and the scenarios that carry no `AR-S-` tag.
fn tags_and_untagged(text: &str) -> (BTreeSet<String>, Vec<String>) {
    let mut tags = BTreeSet::new();
    let mut untagged = Vec::new();
    let mut previous = "";
    for line in text.lines().map(str::trim) {
        if line.starts_with("Scenario") {
            let found = tags_of(previous);
            if found.is_empty() {
                untagged.push(line.to_string());
            }
            tags.extend(found);
        }
        if !line.is_empty() {
            previous = line;
        }
    }
    (tags, untagged)
}

#[test]
fn every_scenario_is_tagged_with_a_row_of_the_srs() {
    let rows = srs_rows();
    assert_eq!(rows.len(), 63, "the SRS has 63 rows");
    for (name, text) in feature_files() {
        let (tags, untagged) = tags_and_untagged(&text);
        assert!(untagged.is_empty(), "{name}: untagged {untagged:?}");
        for tag in tags {
            assert!(rows.contains(&tag), "{name}: {tag} is not a row of the SRS");
        }
    }
}

#[test]
fn every_feature_file_names_its_requirements() {
    let files = feature_files();
    assert!(!files.is_empty());
    for (name, text) in files {
        let parent = ["F-068", "F-069", "F-070", "F-071", "F-072", "F-073"]
            .iter()
            .any(|id| name.ends_with(&format!("_{id}.feature")));
        assert!(
            parent,
            "{name}: the file name must end with its PRD requirement"
        );
        assert!(text.starts_with("# F-0"), "{name}: no PRD header");
        assert!(text.contains("\n# AR-S-"), "{name}: no AR-S header");
        assert!(text.contains("\n  # Source\n"), "{name}: no Source block");
    }
}

#[test]
fn an_untagged_scenario_and_an_unknown_tag_are_found() {
    let text =
        "Feature: x\n\n  Scenario: no tag\n\n  @AR-S-999 @slow\n  Scenario Outline: tagged\n";
    let (tags, untagged) = tags_and_untagged(text);
    assert_eq!(untagged, ["Scenario: no tag"]);
    assert_eq!(tags.into_iter().collect::<Vec<_>>(), ["AR-S-999"]);
    assert!(!srs_rows().contains("AR-S-999"));
}
