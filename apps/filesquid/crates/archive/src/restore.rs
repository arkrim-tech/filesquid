//! Restore: return what was deposited, and verify a copy offline.
//!
//! This module will return one file, one deposit or a whole collection as it
//! stood on a given date, under the original names and paths with a hash
//! list, and verify a storage root on a machine with no network, no database
//! and no configuration beyond public keys (AR-S-048, AR-S-050).
//!
//! Empty: built by the restore rows of the crate plan.
