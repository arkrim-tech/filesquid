//! Audit: scheduled re-validation, quarantine, repair and the audit report.
//!
//! Every object will be re-validated against the sealed lists within a
//! configured period. A failed copy is moved to quarantine, never edited or
//! deleted, and replaced from a peer where the deployment has one, after an
//! administrator's approval unless automatic repair is switched on. Each audit
//! writes a report that states what the deployment chose and which guarantees
//! it therefore lacks (AR-S-013, AR-S-046, AR-S-047).
//!
//! Empty: built with the archive network.
