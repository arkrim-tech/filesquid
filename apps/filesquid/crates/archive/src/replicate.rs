//! Replicate: pull-only replication between nodes.
//!
//! A node will ask a peer what changed and fetch it through a read-only
//! export endpoint inside OpenSSH. No command writes to another node. Every
//! fetched version is fully validated and compared with the sealed list
//! before its root inventory is published (AR-S-043 to AR-S-045).
//!
//! Empty: built with the archive network.
