//! AR-S-006: the archive layer's command table, as `filesquid-cli` routes it.

use filesquid_archive::{run, COMMANDS, GROUP, USAGE};

/// Build an owned argument vector from string literals.
fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_group_is_archive_with_deposit_and_sync() {
    assert_eq!(GROUP, "archive");
    assert_eq!(COMMANDS, ["deposit", "sync"]);
}

#[test]
fn the_group_name_is_not_a_command() {
    assert!(!COMMANDS.contains(&GROUP));
}

#[test]
fn no_arguments_and_help_print_usage_and_succeed() {
    for argv in [args(&[]), args(&["help"]), args(&["--help"]), args(&["-h"])] {
        assert_eq!(run(&argv), Ok(0), "{argv:?}");
    }
}

#[test]
fn usage_names_both_forms_of_each_command() {
    for command in COMMANDS {
        assert!(USAGE.contains(&format!("fsquid {command}")), "{command}");
        assert!(
            USAGE.contains(&format!("fsquid archive {command}")),
            "{command}"
        );
    }
}

#[test]
fn a_command_that_is_not_built_fails_and_says_so() {
    for command in COMMANDS {
        let err = run(&args(&[command])).expect_err("not built");
        assert!(err.contains(command), "{err}");
        assert!(err.contains("not built"), "{err}");
    }
}

#[test]
fn an_unknown_archive_command_is_an_error_that_repeats_no_input() {
    let err = run(&args(&["replicate-now"])).expect_err("unknown");
    assert!(err.contains("unknown archive command"), "{err}");
    assert!(!err.contains("replicate-now"), "{err}");
}

#[test]
fn usage_makes_no_claim_the_vision_forbids() {
    let lower = USAGE.to_lowercase();
    for banned in ["the only", "the first", "certified", "sovereign software"] {
        assert!(!lower.contains(banned), "{banned}");
    }
    assert!(lower.contains("not built"));
}
