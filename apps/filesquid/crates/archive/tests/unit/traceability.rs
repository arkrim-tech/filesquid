//! Feature files and the crate SRS stay in step: every scenario is tagged
//! with at least one `AR-S-` row, every tag names a row of `resources/srs.md`,
//! and every row either has a scenario or is listed in [`LATER`] with the
//! reason. Adding a row therefore forces a scenario or an explicit entry.

use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

/// Rows with no scenario yet: the `fsquid deposit` client, holdings lists and
/// their sealing, replication, audit and repair, node rebuild and exit,
/// recovery custodians, removal, and sync. Their feature files are written by
/// the tasks that build the archive network and the `sync` specification.
const LATER: &[&str] = &[
    "AR-S-035", "AR-S-039", "AR-S-040", "AR-S-041", "AR-S-042", "AR-S-043", "AR-S-045", "AR-S-046",
    "AR-S-047", "AR-S-049", "AR-S-051", "AR-S-054", "AR-S-055", "AR-S-056", "AR-S-057", "AR-S-058",
    "AR-S-059", "AR-S-060", "AR-S-061",
];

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
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)
        .expect("tests/features")
        .take(MAX_FEATURE_FILES)
    {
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
fn every_row_has_a_scenario_or_is_listed_as_later() {
    let mut tagged = BTreeSet::new();
    for (_, text) in feature_files() {
        tagged.extend(tags_and_untagged(&text).0);
    }
    let later: BTreeSet<String> = LATER.iter().map(|id| id.to_string()).collect();
    let both: Vec<&String> = tagged.intersection(&later).collect();
    assert!(
        both.is_empty(),
        "listed as later but has a scenario: {both:?}"
    );
    let covered: BTreeSet<String> = tagged.union(&later).cloned().collect();
    assert_eq!(
        covered,
        srs_rows(),
        "rows without a scenario and not in LATER"
    );
}

#[test]
fn every_feature_file_names_its_requirements() {
    let files = feature_files();
    assert!(files.len() >= 11, "{}", files.len());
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
