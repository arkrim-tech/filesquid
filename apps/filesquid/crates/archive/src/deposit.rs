//! Deposit: intake of one folder from a source's inbox, and the `fsquid deposit` client.
//!
//! On a node this module will check session evidence, the depth of the folder
//! hierarchy (16), the source's signature over its SHA-512 hash list and every
//! hash, run the [hooks](crate::hooks), commit each file as its own OCFL object
//! with its aggregates through the engine's one write path, byte for byte as
//! received, and commit a signed receipt. A deposit that fails any check is
//! refused whole, before it touches a library (AR-S-021 to AR-S-036).
//!
//! Empty: built by the deposit rows of the crate plan.
