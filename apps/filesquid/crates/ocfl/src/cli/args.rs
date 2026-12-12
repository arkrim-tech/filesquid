//! Argument parsing for the OCFL commands: positional arguments and the
//! flags of [`FLAGS`]. Pure: nothing here reads or writes.

/// One flag: its spelling, the name it is stored under, and how many values
/// follow it.
struct Flag {
    /// The spelling on the command line.
    spelling: &'static str,
    /// The name the values are stored under.
    name: &'static str,
    /// The number of values that follow the flag.
    values: usize,
}

/// Every flag an OCFL command takes.
const FLAGS: &[Flag] = &[
    flag("--object", "--object", 1),
    flag("--id", "--id", 1),
    flag("--root", "--root", 1),
    flag("-m", "--message", 1),
    flag("--message", "--message", 1),
    flag("--user-name", "--user-name", 1),
    flag("--user-address", "--user-address", 1),
    flag("--version", "--version", 1),
    flag("--file", "--file", 1),
    flag("--path", "--path", 1),
    flag("--remove", "--remove", 1),
    flag("--rename", "--rename", 2),
    flag("--reset", "--reset", 0),
];

/// A [`Flag`].
const fn flag(spelling: &'static str, name: &'static str, values: usize) -> Flag {
    Flag {
        spelling,
        name,
        values,
    }
}

/// The flag spelled `spelling`, when there is one.
fn known(spelling: &str) -> Option<&'static Flag> {
    FLAGS.iter().find(|flag| flag.spelling == spelling)
}

/// The arguments of one command, split into positional arguments and flags.
#[derive(Debug, Default)]
pub(super) struct Parsed<'a> {
    /// The arguments that are not flags or flag values, in order.
    pub(super) positionals: Vec<&'a str>,
    /// Each flag given, under its stored name, with its values.
    flags: Vec<(&'static str, Vec<&'a str>)>,
}

impl<'a> Parsed<'a> {
    /// Split `args` (the arguments after the command name).
    ///
    /// # Errors
    ///
    /// A message for an unknown flag, a flag given twice, or a flag without
    /// all of its values. A known flag is never taken as a value.
    pub(super) fn parse(args: &'a [String]) -> Result<Self, String> {
        let mut parsed = Self::default();
        let mut rest = args.iter().map(String::as_str);
        while let Some(arg) = rest.next() {
            if arg == "--" {
                parsed.positionals.extend(rest);
                break;
            }
            if !arg.starts_with('-') || arg == "-" {
                parsed.positionals.push(arg);
                continue;
            }
            let flag = known(arg).ok_or_else(|| format!("unknown option: {arg}"))?;
            if parsed.has(flag.name) {
                return Err(format!("{} was given twice", flag.name));
            }
            let values: Vec<&str> = rest
                .by_ref()
                .take(flag.values)
                .take_while(|value| known(value).is_none() && !value.starts_with("--"))
                .collect();
            if values.len() != flag.values {
                return Err(format!("{arg} requires {}", value_count(flag.values)));
            }
            parsed.flags.push((flag.name, values));
        }
        Ok(parsed)
    }

    /// Refuse a flag that `command` does not take.
    ///
    /// # Errors
    ///
    /// A message naming the first flag outside `allowed`.
    pub(super) fn only(&self, command: &str, allowed: &[&str]) -> Result<(), String> {
        match self.flags.iter().find(|(name, _)| !allowed.contains(name)) {
            Some((name, _)) => Err(format!("{name} is not an option of `{command}`")),
            None => Ok(()),
        }
    }

    /// Whether the flag stored as `name` was given.
    pub(super) fn has(&self, name: &str) -> bool {
        self.flags.iter().any(|(given, _)| *given == name)
    }

    /// The values of the flag stored as `name`.
    fn values(&self, name: &str) -> Option<&[&'a str]> {
        self.flags
            .iter()
            .find(|(given, _)| *given == name)
            .map(|(_, values)| values.as_slice())
    }

    /// The one value of the flag stored as `name`.
    pub(super) fn value(&self, name: &str) -> Option<&'a str> {
        self.values(name).and_then(|values| values.first().copied())
    }

    /// The two values of the flag stored as `name`.
    pub(super) fn pair(&self, name: &str) -> Option<(&'a str, &'a str)> {
        match self.values(name) {
            Some([first, second]) => Some((first, second)),
            _ => None,
        }
    }

    /// The positional arguments when there are exactly `count` of them.
    ///
    /// # Errors
    ///
    /// `usage`, the command's argument summary, otherwise.
    pub(super) fn exactly(&self, count: usize, usage: &str) -> Result<&[&'a str], String> {
        if self.positionals.len() == count {
            return Ok(&self.positionals);
        }
        Err(format!("usage: fsquid ocfl {usage}"))
    }
}

/// `a value` or `N values`.
fn value_count(count: usize) -> String {
    match count {
        1 => "a value".to_string(),
        count => format!("{count} values"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Owned arguments from literals.
    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn positionals_and_flags_are_split() {
        let argv = args(&["v1", "-m", "note", "out", "--rename", "a", "b", "--reset"]);
        let parsed = Parsed::parse(&argv).expect("parsed");
        assert_eq!(parsed.positionals, ["v1", "out"]);
        assert_eq!(parsed.value("--message"), Some("note"));
        assert_eq!(parsed.pair("--rename"), Some(("a", "b")));
        assert!(parsed.has("--reset"));
        assert_eq!(parsed.value("--object"), None);
    }

    #[test]
    fn a_flag_is_never_taken_as_a_value() {
        let argv = args(&["--id", "--object", "x"]);
        let err = Parsed::parse(&argv).expect_err("no value");
        assert_eq!(err, "--id requires a value");
        let argv = args(&["--rename", "a"]);
        assert_eq!(
            Parsed::parse(&argv).expect_err("one value"),
            "--rename requires 2 values"
        );
    }

    #[test]
    fn unknown_and_repeated_flags_are_refused() {
        assert!(Parsed::parse(&args(&["--bogus"])).is_err());
        assert!(Parsed::parse(&args(&["-m", "a", "--message", "b"])).is_err());
        let argv = args(&["--reset"]);
        let parsed = Parsed::parse(&argv).expect("parsed");
        assert!(parsed.only("status", &["--object"]).is_err());
        assert!(parsed.only("stage", &["--reset"]).is_ok());
    }

    #[test]
    fn double_dash_ends_options_for_dash_prefixed_positionals() {
        let argv = args(&["--object", "dir", "--", "-notes.txt", "--literal"]);
        let parsed = Parsed::parse(&argv).expect("parsed");
        assert_eq!(parsed.value("--object"), Some("dir"));
        assert_eq!(parsed.positionals, ["-notes.txt", "--literal"]);
    }

    #[test]
    fn unknown_double_dash_tokens_are_refused_as_flag_values() {
        let err = Parsed::parse(&args(&["-m", "--typo"])).expect_err("typo as value");
        assert_eq!(err, "-m requires a value");
        let err = Parsed::parse(&args(&["--rename", "a", "--typo"])).expect_err("second value");
        assert_eq!(err, "--rename requires 2 values");
    }
}
