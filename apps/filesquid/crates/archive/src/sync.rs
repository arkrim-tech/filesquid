//! Sync: a working set kept the same on a depositor's devices.
//!
//! `fsquid sync` will transfer files with `rsync` inside an OpenSSH session,
//! reading and writing only a sync area beside the libraries. It keeps a
//! record of the last sync on each device, keeps both versions on a conflict
//! and never touches a committed object. It uses neither Automerge nor the
//! suite of ADR 009, and it is not a backup: a file is safe only once it is in
//! a deposit with a committed receipt (ADR 045, AR-S-056 to AR-S-061).
//!
//! Empty: specified first, then built with the archive network.
