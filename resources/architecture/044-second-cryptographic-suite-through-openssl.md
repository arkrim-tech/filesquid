# Architecture Decision Record - FileSquid

044-second-cryptographic-suite-through-openssl.md

## Title

A second cryptographic suite, fsq-arch-2026a, with hybrid post-quantum signatures through OpenSSL 3.5 or later, on native archive-node builds only

## Status

Accepted

Accepted: 2026-12-11 by owner decision, recorded in the [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md#design-decisions) as C-072: "OpenSSL 3.5 or later is accepted as a linked dependency on native node builds, with `fsq-arch-2026a` as a second cryptographic suite beside the suite of ADR 009."

Amends [ADR 009](./009-cryptography-webcrypto-compatible-suite.md): that suite is no longer FileSquid's only one. Its own scope, the envelopes of the desktop, the browser host and the ciphertext-only hosted service, is unchanged.

Nothing this ADR describes has been built or tested (C-058).

## Context / Requirement Reference

An archive node ([ADR 043](./043-archive-node-and-network-deployments.md)) signs a receipt for every deposit, and custodians sign a holdings list for every day a library changes. Those signatures have to mean something for decades. RSA and elliptic-curve signatures are expected to become forgeable once large quantum computers exist. The EU's coordinated roadmap asks member states to move high-risk uses to post-quantum cryptography by the end of 2030, and Germany's BSI and France's ANSSI recommend pairing a post-quantum algorithm with a classical one during the transition ([ArchivesNetworkXYZ vision, standards](../product-vision-archivesnetworkxyz.md#standards-laws-and-regulations)).

[ADR 009](./009-cryptography-webcrypto-compatible-suite.md) fixes one WebCrypto-compatible suite in pure Rust, with Ed25519 as its only signature. It has no post-quantum signature and no trusted timestamp. [AGENTS.md](../../AGENTS.md) section 13 allows reviewed cryptography only, with no home-grown primitives, and section 17 minimises dependencies.

Requirements: [PRD F-070](../prd.md#f-070-signed-holdings-lists-and-proof-of-date), [PRD F-069](../prd.md#f-069-deposit-by-raw-folder-with-a-verified-receipt) (the signed receipt) and [PRD NFR-004](../prd.md#nfr-004-security-and-privacy). Vision rows: U-99, U-100, U-101, U-113, U-114 and U-119, and constraints C-072 and C-074 to C-077, in the [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md#user-requirements).

## Decision

1. **A second suite, named `fsq-arch-2026a`,** beside the suite of ADR 009. Its algorithms:
   - SHA-256 in OCFL inventories, as OCFL 1.1 and the engine already use.
   - SHA-512 for each file in a source's hash list and over each holdings list.
   - Custodians sign a holdings list with SLH-DSA-SHA2-192s and Ed25519.
   - A node signs a receipt with ML-DSA-65 and Ed25519.
   - Proof of date is an RFC 3161 token with a SHA-512 imprint, from two timestamp authorities chosen per deployment. A token from a qualified trust service provider under eIDAS is accepted (U-119).
2. **Every signature the suite makes is a hybrid.** For every node receipt and every custodian signature on a holdings list, a post-quantum and a classical signature are made over the same digest, and neither part is accepted alone (U-100). Tokens from outside RFC 3161 timestamp authorities are not signatures of this suite and may be classical (Decision 8).
3. **OpenSSL 3.5 or later is the one linked library,** behind the archive layer's `crypto` module, on native archive-node builds only. No other crate calls it, and no desktop, browser or hosted-service build links it. This is a stated exception to AGENTS.md section 17.
4. **The suite is named beside every signature.** A new suite MUST be addable without changing stored data, and every suite ever used MUST stay verifiable (U-114).
5. **The tool encrypts nothing.** Links are encrypted by WireGuard and OpenSSH, disks by OpenZFS where the node has it, and restricted files by `age` at the depositor. The archive layer signs, verifies and hashes.
6. **Custodian keys never reach a node.** The tool exports each holdings list for signing and accepts signatures made elsewhere, and a node MUST refuse to load a custodian's private key (U-99). An offline signing machine is a supported and documented route, not a fallback, because no hardware token that holds an SLH-DSA key was found (C-075).
7. **`doctor` checks the suite.** `fsquid ocfl doctor` runs a known-answer test for every algorithm of the active suite and reports an OpenSSL release that is out of support. OpenSSL 3.5 is supported until 2030-04-08, and a node MUST be able to move to a later release without changing stored data (C-074, U-113).
8. **Claims are limited.** Proof of date MUST NOT be described as post-quantum on the strength of the tokens alone, because public timestamp authorities are reported to sign with classical keys; it rests on renewal and on the hash chain (C-076). The tunnel MUST NOT be the only post-quantum protection for data in transit (C-077).

## Rationale

- **OpenSSL, not new Rust code.** OpenSSL 3.5 is the first release with ML-KEM, ML-DSA and SLH-DSA, it is a long-term support release, and it already provides RFC 3161. Writing or assembling these in Rust would mean unreviewed post-quantum code in the one place where review matters most.
- **A second suite, not a change to the first.** The suite of ADR 009 has to match WebCrypto so that native Rust, WebAssembly and the browser agree byte for byte. OpenSSL cannot be linked into a browser, and WebCrypto has no post-quantum signature. The two suites serve different hosts.
- **Hybrids.** If a post-quantum algorithm is broken, the classical signature still holds; if elliptic curves are broken, the post-quantum one does. This is what the European agencies recommend.
- **SLH-DSA for custodians, ML-DSA for nodes.** A custodian's signature is the long-lived root of the proof, so it uses the hash-based scheme with the most conservative assumptions and accepts large signatures. A node signs often, so it uses the faster lattice scheme.
- **Named suites.** An archive outlives its algorithms. Writing the suite beside each signature lets a later suite be added without re-signing what is held.

## Assumptions

- OpenSSL 3.5 or later is packaged for the Linux distributions nodes run on.
- Rust bindings for OpenSSL's post-quantum algorithms exist or can be written thinly. This is not verified.
- A depositor's client can verify a node's receipt without linking OpenSSL. This needs a verifier for ML-DSA-65 with Ed25519 on the client platforms, which does not exist in FileSquid today.
- SLH-DSA signing on an offline machine is acceptable to custodians as a daily task.

## Alternatives Considered

- **Extend the suite of ADR 009 with pure-Rust post-quantum crates.** Rejected: young implementations, no RFC 3161, and no WebCrypto counterpart to keep vectors in step with.
- **Classical signatures now, post-quantum later.** Rejected: every list and receipt signed in the meantime would have to be signed again, and the first deposits are the ones held longest.
- **Post-quantum signatures alone.** Rejected: the algorithms are new, and the agencies whose guidance buyers follow recommend hybrids.
- **ML-DSA for custodians too, so that hardware tokens can be used.** Not rejected. It is an open question in the vision; until it is decided, SLH-DSA on an offline machine stands.
- **A timestamping protocol of FileSquid's own.** Rejected: RFC 3161 is what timestamp authorities, qualified ones included, issue.

## Consequences / Implications

- Archive-node builds link a C library. The build, the software bill of materials and the release signing have to account for it, and it must not enter any other build's dependency graph.
- FileSquid has two suites with different algorithms for different hosts. Documentation has to say which applies where.
- The independent review that the network's acceptance list requires covers the `crypto` module, the wire protocol and the signing procedure.
- A receipt verifier that does not need OpenSSL is owed for the client platforms. Until it exists, a depositor using only the reference script cannot verify a receipt.
- ADR 009 and AGENTS.md sections 13 and 17 state the exception. AGENTS.md was amended on 2026-12-11.

## Related Decisions / Notes

- [ADR 009](./009-cryptography-webcrypto-compatible-suite.md): the first suite, amended by this ADR.
- [ADR 043](./043-archive-node-and-network-deployments.md): the host that uses this suite, and per-library custodians.
- [ADR 045](./045-archive-layer-sync-with-rsync-over-openssh.md): sync relies on OpenSSH's key exchange, not on this suite, until a working set is a deposit.
- Open in the vision: SLH-DSA or ML-DSA for custodians; whether RFC 4998 is implemented or chained renewal timestamps are enough; whether Rosenpass stays in the stack.

---
© Pieter Van Garderen (2026)
