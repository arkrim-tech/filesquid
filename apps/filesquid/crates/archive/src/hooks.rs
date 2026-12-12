//! Hooks: separate programs a node runs at fixed points.
//!
//! Malware scanning, format identification, snapshots and alarms will run
//! through hooks: programs named in configuration, given a time limit, whose
//! exit status and one line of machine-readable output decide the result
//! (AR-S-010, AR-S-030).
//!
//! Empty: built by the hook rows of the crate plan.
