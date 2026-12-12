//! The text the OCFL commands print. Pure: nothing here reads or writes.

use std::error::Error;

use crate::change::{PathChange, Status};
use crate::read::VersionInfo;

/// Most links of an error's source chain a message carries.
const MAX_ERROR_SOURCES: usize = 8;

/// An error and its sources, joined by `: `, with control characters escaped.
pub(super) fn error_text(err: &(dyn Error + 'static)) -> String {
    let mut text = err.to_string();
    let mut source = err.source();
    for _ in 0..MAX_ERROR_SOURCES {
        let Some(next) = source else {
            break;
        };
        text.push_str(": ");
        text.push_str(&next.to_string());
        source = next.source();
    }
    shown(&text)
}

/// `text` with every control character escaped (`\t`, `\n`, `\u{1b}`), so
/// a logical path or message cannot move the cursor, colour the terminal
/// or forge a line of output.
pub(super) fn shown(text: &str) -> String {
    let mut plain = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() {
            plain.extend(c.escape_default());
        } else {
            plain.push(c);
        }
    }
    plain
}

/// One line for `change`: its kind and its logical path.
pub(super) fn change_line(change: &PathChange) -> String {
    match change {
        PathChange::Added { path, .. } => format!("added {}", shown(path)),
        PathChange::Changed { path, .. } => format!("changed {}", shown(path)),
        PathChange::Renamed { from, to, .. } => {
            format!("renamed {} -> {}", shown(from), shown(to))
        }
        PathChange::Deleted { path, .. } => format!("deleted {}", shown(path)),
        PathChange::Reinstated { path, .. } => format!("reinstated {}", shown(path)),
    }
}

/// The lines of `changes`, each ended by a newline.
pub(super) fn change_lines(changes: &[PathChange]) -> String {
    changes
        .iter()
        .map(|change| change_line(change) + "\n")
        .collect()
}

/// The lines of `status`: the object, the base the changes were staged
/// against, the head now, then the staged changes or `nothing staged`.
pub(super) fn status_lines(status: &Status) -> String {
    let version = |v: &Option<crate::VersionNum>| match v {
        Some(v) => v.to_string(),
        None => "none".to_string(),
    };
    let mut text = format!(
        "object {}\nbase {}\nhead {}\n",
        shown(&status.object_id),
        version(&status.base),
        version(&status.head)
    );
    if status.changes.is_empty() {
        text.push_str("nothing staged\n");
    }
    text.push_str(&change_lines(&status.changes));
    text
}

/// One tab-separated line for a version: its name, `created`, user (name
/// and address) and message; a field the version lacks is empty.
pub(super) fn log_line(info: &VersionInfo) -> String {
    let user = match &info.user {
        Some(user) => match &user.address {
            Some(address) => format!("{} <{}>", shown(&user.name), shown(address)),
            None => shown(&user.name),
        },
        None => String::new(),
    };
    let message = info.message.as_deref().map(shown).unwrap_or_default();
    format!(
        "{}\t{}\t{user}\t{message}\n",
        info.version,
        shown(&info.created)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn control_characters_are_escaped_and_other_text_is_kept() {
        assert_eq!(shown("a\tb\nc\u{1b}[0m"), "a\\tb\\nc\\u{1b}[0m");
        assert_eq!(shown("été/日本 name.txt"), "été/日本 name.txt");
    }

    #[test]
    fn each_kind_of_change_has_its_line() {
        let renamed = PathChange::Renamed {
            from: "a".into(),
            to: "b".into(),
            digest: "d".into(),
        };
        assert_eq!(change_line(&renamed), "renamed a -> b");
        let reinstated = PathChange::Reinstated {
            path: "p".into(),
            digest: "d".into(),
        };
        assert_eq!(change_lines(&[reinstated]), "reinstated p\n");
    }

    #[test]
    fn error_text_escapes_control_characters_in_the_chain() {
        #[derive(Debug)]
        struct EscError(&'static str);
        impl std::fmt::Display for EscError {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str(self.0)
            }
        }
        impl Error for EscError {}

        let err = EscError("bad \u{1b}[31mpath\nline");
        assert_eq!(error_text(&err), "bad \\u{1b}[31mpath\\nline");
    }
}
