//! `filesquid-archive`, the archive layer of FileSquid.
//!
//! An archive node is the `fsquid` command line on Linux, run as short-lived
//! processes by timers and OpenSSH sessions, with no daemon, no listening
//! socket and no user interface ([ADR 043]). Everything such a node adds to
//! the generic OCFL engine (`filesquid-ocfl`) and the FileSquid library
//! layout lives in this crate, in eight modules: [`deposit`], [`holdings`],
//! [`replicate`], [`audit`], [`restore`], [`sync`], [`crypto`] and [`hooks`].
//!
//! # Standing
//!
//! The modules are empty. Each is built by its own rows of the crate plan
//! (`resources/plan.md`) against the crate SRS (`resources/srs.md`), and
//! nothing here may be presented as working software before its tests pass.
//!
//! # Rules every module keeps
//!
//! - The crate uses only the public interface of `filesquid-ocfl` and of the
//!   library layout, and never opens, writes or renames a path inside a
//!   library itself (AR-S-003).
//! - Only `filesquid-cli` links this crate, and only in native Linux and
//!   macOS builds (AR-S-002). A `wasm` build is a compile error.
//! - OpenSSL is linked only by [`crypto`], on native archive node builds; it
//!   is not linked yet. OpenSSH, `rsync` and `age` are run, never linked
//!   (AR-S-004).
//! - No command starts a daemon or opens a listening socket (AR-S-005).
//!
//! # Commands
//!
//! The command table ([`GROUP`], [`COMMANDS`], [`USAGE`], [`run`]) is what
//! `filesquid-cli` routes to ([ADR 036]): `fsquid archive <command>`, with
//! `fsquid deposit` and `fsquid sync` as top-level short forms (AR-S-006).
//!
//! [ADR 043]: ../../../../../resources/architecture/043-archive-node-and-network-deployments.md
//! [ADR 036]: ../../../../../resources/architecture/036-single-fsquid-cli.md

#![deny(missing_docs)]
#![forbid(unsafe_code)]

#[cfg(target_family = "wasm")]
compile_error!(
    "filesquid-archive is native only: no wasm32 build may link the archive layer (ADR 043, AR-S-002)"
);

pub mod audit;
pub mod crypto;
pub mod deposit;
pub mod holdings;
pub mod hooks;
pub mod replicate;
pub mod restore;
pub mod sync;

/// The names of the crate's modules, in the order ADR 043 Decision 4 lists them.
pub const MODULES: [&str; 8] = [
    "deposit",
    "holdings",
    "replicate",
    "audit",
    "restore",
    "sync",
    "crypto",
    "hooks",
];

/// The command group `filesquid-cli` registers: `fsquid archive <command>`.
pub const GROUP: &str = "archive";

/// The archive layer's command names. Both also run at the top level, as
/// `fsquid deposit` and `fsquid sync` (C-098).
pub const COMMANDS: &[&str] = &["deposit", "sync"];

/// Help text for `fsquid archive help`.
pub const USAGE: &str = "\
archive: commands of the archive layer (ADR 043). Native Linux and macOS builds only.

  fsquid deposit   (or: fsquid archive deposit)
      Send one folder to an archive node as a deposit and verify the node's
      signed receipt. Not built yet.
  fsquid sync      (or: fsquid archive sync)
      Sync a working set through an archive deployment with rsync inside
      OpenSSH. Not built yet. Sync is not a backup: a file is safe only once
      it is in a deposit with a committed receipt.

Node health will be checked with `fsquid ocfl doctor`, which is not built yet.
";

/// Run an archive layer command.
///
/// # Arguments
/// * `args` - the arguments after the group name, command first. Empty, or a
///   help form (`help`, `-h`, `--help`), prints [`USAGE`].
///
/// # Returns
/// `Ok(0)` after printing the help. `Err` with a message for a command that
/// is not built yet and for an unknown command; the message never repeats
/// caller input that is not a known command name.
pub fn run(args: &[String]) -> Result<i32, String> {
    let Some(command) = args.first().map(String::as_str) else {
        print!("{USAGE}");
        return Ok(0);
    };
    if matches!(command, "help" | "-h" | "--help") {
        print!("{USAGE}");
        return Ok(0);
    }
    match COMMANDS.iter().find(|known| **known == command) {
        Some(known) => Err(format!(
            "`fsquid {known}` is not built yet. Run `fsquid archive help` for what is planned."
        )),
        None => Err("unknown archive command. Run `fsquid archive help`.".to_string()),
    }
}
