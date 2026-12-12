//! Crypto: the suite `fsq-arch-2026a`, behind one module.
//!
//! This module will be the only caller of OpenSSL 3.5 or later, on native
//! archive node builds: SHA-512, SLH-DSA-SHA2-192s, ML-DSA-65, Ed25519 and
//! RFC 3161 token verification, every signature a post-quantum and a
//! classical one over the same digest, with the suite identifier written
//! beside it. It encrypts nothing and holds no primitive of its own
//! (ADR 044, AR-S-004, AR-S-037, AR-S-038).
//!
//! Empty: OpenSSL is not linked yet.
