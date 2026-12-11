# Architecture Decision Record - FileSquid

045-archive-layer-sync-with-rsync-over-openssh.md

## Title

File syncing for archive deployments is a sync module of the archive layer that transfers a working set with rsync inside OpenSSH, separate from the Automerge sync of the hosted backup product

## Status

Accepted

Accepted: 2026-12-11 by owner decision, recorded in the [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md#owner-decisions) as C-085, C-087, C-089 and C-098. The owner's answers of 2026-12-11, verbatim:

- "There are currently no products on the market that offer file syncing/backup on self-sovereign cloud VPS accounts that are post-quantum ready by design."
- Asked whether sync is part of what is marketed: "yes, sync is part of it and VPS nodes are supported".
- Asked how sync is built, with three routes offered: "build sync in the archive layer over OpenSSH", and then "using rsync".
- Asked which release carries it: "yes, specify sync in 0.2.0 and build it in 0.3.0".
- On client platforms (subcommands of the one `fsquid` binary, on Linux and macOS first, with Windows through its Linux subsystem): "yes, confirm the client platforms".

The decision fixes the transport, the module and the rules below. The detailed specification is owed and is written before the module is built. Nothing this ADR describes has been built or tested (C-058).

## Context / Requirement Reference

A depositor's people want the files they are working on to be the same on each of their devices, through servers their organisation controls. An archive deployment ([ADR 043](./043-archive-node-and-network-deployments.md)) deposits and restores; it does not sync.

FileSquid already specifies one sync: devices on one node's whitelist sync a live working set with Automerge, encrypted with the suite of [ADR 009](./009-cryptography-webcrypto-compatible-suite.md), against a service that stores ciphertext only ([PRD F-030](../prd.md#f-030-personal-synchronization-and-availability), [PRD F-059](../prd.md#f-059-hosted-encrypted-backup-and-sync-service)). That suite is not post-quantum, and an archive node stores plain OCFL, runs no service and opens no port.

Requirements: [PRD F-073](../prd.md#f-073-file-syncing-through-an-archive-deployment) and its SRS block. Vision row U-120 in the [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md#sovereignty-exit-sync-and-vps-nodes-new-in-this-revision-accepted).

## Decision

1. **Sync is a module of the archive layer,** `sync`, in the crate of ADR 043. It does not use Automerge or the suite of ADR 009.
2. **It transfers files with `rsync` inside an OpenSSH session** that uses a register certificate and the hybrid post-quantum key exchange of OpenSSH 10 (`mlkem768x25519-sha256`). It MUST NOT open a listening socket or add a second transport.
3. **A working set lives beside the libraries, not in them.** Each node a device may reach holds a sync area per working set. The tool's receiver confines `rsync` to that area, as it confines an upload to an inbox. Sync reads and writes only there and MUST NOT change, hide or delete a committed object.
4. **The module decides direction; `rsync` only copies.** `rsync` copies one way per run and cannot tell that two sides changed. The module keeps on each device a record of what was last synced, decides from it what to pull and what to push, and runs `rsync` for each direction.
5. **No silent overwrite.** When two devices changed the same file, both versions are kept and the conflict is reported. A deletion is propagated only when the last-synced record shows the file was synced before.
6. **Sync is not a backup.** On a schedule or on demand a node turns the working set as it stands into a deposit, with the hash list, receipt and sealed list every deposit gets. A file is backed up, and covered by the signatures of [ADR 044](./044-second-cryptographic-suite-through-openssl.md), only when it is in a deposit with a committed receipt.
7. **A restricted working set is sealed on the device** with `age` to post-quantum recipients, as restricted deposits are. An open working set is readable by the node's operator.
8. **The client is `fsquid sync`,** a subcommand of the one `fsquid` binary, on Linux and macOS first and on Windows through its Linux subsystem. It needs neither the OCFL engine nor OpenSSL on the device.
9. **Which sync applies where.** The Automerge sync belongs to the hosted backup product and the devices on a Drive's whitelist. This sync belongs to devices enrolled in an archive deployment's register. A device is in one or the other for a given working set, never both.
10. **Order.** The specification is written and reviewed in the first network release and the module is built in the second (C-089). The task order is in the [implementation plan](../implementation-plan.md).

## Rationale

- **It reuses what a node already has.** A source uploads with `rsync` inside OpenSSH under a short-lived certificate, and the node confines it. Sync is the same contract with a different area, so the node gains no new service, port or protocol.
- **Post-quantum in transit with no new cryptography.** OpenSSH 10 negotiates a hybrid key exchange by default. Sync inherits it.
- **Committed objects stay out of reach.** Keeping the working set outside the libraries means a faulty or hostile sync client cannot damage the archive.
- **The owner chose it** over giving the Automerge sync a hybrid suite and over keeping sync in the desktop product.

## Assumptions

- Device platforms have, or can install, OpenSSH 10 or later and `rsync` 3.2 or later. macOS may ship an older OpenSSH and an old or substitute `rsync`, and Windows ships none; this was not checked.
- A working set is files in folders. Sync does not merge the contents of a file.
- People accept keeping both versions as the answer to a conflict.

## Alternatives Considered

- **Give FileSquid's Automerge sync a hybrid post-quantum suite and run it against archive nodes.** Rejected by the owner. It reuses the most, and it conflicts with ADR 009's WebCrypto-compatible suite and with plain storage on a node that runs no service.
- **Keep sync in the desktop product and connect it to a deployment only through deposits.** Rejected by the owner: sync through servers the organisation controls is part of what is offered.
- **Plain `rsync` with no module.** Rejected: one-way copies overwrite the other side's changes, and deletions cannot be told from files that were never there.
- **A sync daemon on the node.** Rejected: a node has no daemon and no listening port.

## Consequences / Implications

- FileSquid has two sync mechanisms. [AGENTS.md](../../AGENTS.md) section 19 was amended on 2026-12-11 to say which applies where. The [FileSquid vision](../product-vision.md) still describes only the Automerge one and is not amended yet.
- The post-quantum claim for sync is narrower than for backup: synced files are protected by post-quantum key exchange in transit, and by post-quantum signatures only once they are in a deposit. Public material MUST say it that way (C-084).
- The register gains a device role, and nodes gain sync areas that must be sized, quota-limited and reported.
- An open working set is plaintext on the node until it is sealed or deposited, and the operator can read it.
- A second client, beside `fsquid deposit`, has to be built and supported on three platforms.

## Related Decisions / Notes

- [ADR 043](./043-archive-node-and-network-deployments.md): the host, the crate and the client platforms.
- [ADR 044](./044-second-cryptographic-suite-through-openssl.md): the signatures a working set gains when it becomes a deposit.
- [ADR 009](./009-cryptography-webcrypto-compatible-suite.md), [ADR 032](./032-hosting-and-privacy-model.md): the suite and the hosts of the Automerge sync, which this ADR does not change.
- For the specification to settle: whether a laptop reaches a node through the WireGuard and Rosenpass tunnel with a certificate that lasts hours, as a server does; what each client platform must have installed; how often a working set becomes a deposit; and whether the desktop application drives `fsquid sync`.

---
© Pieter Van Garderen (2026)
