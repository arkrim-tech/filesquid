//! Holdings: the daily list of what a library holds, and its sealing.
//!
//! For each day a library changes, this module will build one holdings list
//! (every object created or changed, its head version and inventory digest,
//! and the digest of the previous list), export it for signing away from the
//! node, and accept the detached hybrid signatures of two custodians of that
//! library and the RFC 3161 tokens of two timestamp authorities. A node never
//! loads a custodian's private key (AR-S-039 to AR-S-042).
//!
//! Empty: built with the archive network.
