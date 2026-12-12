# Architecture Decision Record - FileSquid

043-archive-node-and-network-deployments.md

## Title

The archive node: a fourth host type that runs an archive layer crate inside the one fsquid binary, in deployments whose node count, node profile and offline copy the depositor sets

## Status

Accepted

Accepted: 2026-12-11 by owner decision. The decisions are recorded in the [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md#design-decisions) as C-070 to C-073, C-079, C-086, C-088, C-091 to C-094 and C-096 to C-098. The owner's answers of 2026-12-11 that this ADR rests on, verbatim:

- On file syncing and rented servers: "yes, sync is part of it and VPS nodes are supported". Sync has its own record, [ADR 045](./045-archive-layer-sync-with-rsync-over-openssh.md).
- On what a VPS node and a deployment must have: "VPS minimum is flexible. Does not require an offline copy. That is deployment specific requirement." and "node count is also a deployment setting".
- On marketing and the deployment kit: "yes, marketing can still say three regions", "yes, the deployment kit ships recommended settings" and, to the three cases proposed (the reference deployment, a small deployment made only of VPS nodes, a single node for evaluation), "yes, those three cases".
- On the five requirements the vision added for sovereignty and exit: "yes, U-115 to U-119 are accepted".
- On the hierarchy: "the depth limit is 16" and, for a deposit that nests deeper, "yes, refuse the deposit with a stated reason".
- On signing and recovery: "custodians are per library" and "recovery custodians are per depositor".
- To six numbered questions (the sync details settled in the Release 0.2.0 specification; whether the deferred MVP rows stay ahead of the network work; whether the archive layer is a new crate in this workspace in the same `fsquid` binary; client platforms; whether the archive node is a fourth host type in ADR 032; the report wording for the weakest deployments): "1. yes 2. no 3. yes 4. rsync right? 5. sure 6. whatever". The fourth was then answered: "yes, confirm the client platforms".

Amends [ADR 032](./032-hosting-and-privacy-model.md) (a fourth host type), [ADR 035](./035-macos-first-desktop-mvp.md) (a headless Linux build before the Linux desktop), [ADR 036](./036-single-fsquid-cli.md) (the OCFL command group and Linux binaries are needed earlier) and [ADR 029](./029-filesquid-unified-product-and-distributions.md) Decision 7 (the release sequence). The cryptography is in [ADR 044](./044-second-cryptographic-suite-through-openssl.md).

Nothing this ADR describes has been built or tested (C-058).

## Context / Requirement Reference

The [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md) sits beside the [FileSquid vision](../product-vision.md). It describes deployments in which a government body or organisation, the **depositor**, keeps its records and files as plain OCFL objects on nodes it controls, in jurisdictions it chooses, run by operators it chooses, proves for decades what is held, and can leave with everything using ordinary tools (C-079).

The forces:

- FileSquid's hosts are the desktop, the owner-operated `filesquid-server` and the ciphertext-only service at `*.filesquid.tech` ([ADR 032](./032-hosting-and-privacy-model.md)). None of them is a headless node that stores plain OCFL for an organisation and is run by a third party.
- [AGENTS.md](../../AGENTS.md) section 15 says a capability is added to FileSquid as a module. Section 17 says dependencies are minimised.
- [ADR 035](./035-macos-first-desktop-mvp.md) puts macOS first and Linux after the first backup release. [ADR 036](./036-single-fsquid-cli.md) fixes one `fsquid` binary.
- [ADR 042](./042-aggregate-objects-and-parent-links.md) already gives every FileSquid library the layout the network needs: aggregate objects, parent links, a derived snapshot and a depth limit of 16.
- A government buyer will run on what it has, which is often rented virtual servers, and will decide for itself how many copies it keeps and where.

Requirements: [PRD F-068](../prd.md#f-068-archive-node-and-sovereign-deployments), [PRD F-069](../prd.md#f-069-deposit-by-raw-folder-with-a-verified-receipt), [PRD F-070](../prd.md#f-070-signed-holdings-lists-and-proof-of-date), [PRD F-071](../prd.md#f-071-replication-audit-repair-recovery-and-exit) and [PRD F-072](../prd.md#f-072-restricted-collections-and-removal-under-two-signatures), with their SRS blocks. Vision rows: U-90 to U-119 and U-121 in the [ArchivesNetworkXYZ vision](../product-vision-archivesnetworkxyz.md#user-requirements).

## Decision

1. **A fourth host type (C-097).** The **archive node** joins the three host types of ADR 032. It is the `fsquid` command line on Linux, run as short-lived processes by timers and SSH sessions. It has no daemon, opens no listening socket, needs no root and has no user interface. It does not serve `filesquid-api`.
2. **Its privacy statement.** The operator of an archive node can read open collections. A restricted collection is sealed at the depositor before upload; the node checks that every content file is sealed, and it MUST NOT hold, request or accept a decryption key. No other basis for confidentiality from the operator may be claimed (C-062). ADR 032 Decision 6 gains this statement.
3. **Stored bytes (C-071).** On an archive node, stored bytes MUST be identical to received bytes. The rule that an upload into a node strips embedded metadata into the record does not apply there.
4. **The archive layer is one new crate (C-096, C-060).** It is named `filesquid-archive` (owner decision 2026-12-11), at `apps/filesquid/crates/archive`. It holds the modules `deposit`, `holdings`, `replicate`, `audit`, `restore`, `crypto`, `hooks` and `sync`. It uses only the public interface of `filesquid-ocfl` and of the library layout, and MUST NOT open, write or rename anything inside a library itself. Its commands ship in the one `fsquid` binary of ADR 036.
5. **The engine stays generic (C-059).** `filesquid-ocfl` gains three things and nothing specific to the network: verified copy-in of an existing object version with the root inventory published last, a read-only open mode, and validation that reports OCFL error codes. Full validation precedes every publication, by a validator that shares no parsing or path code with the writer.
6. **A deployment is one set of nodes with one register (C-088).** There is no single global network. The number of nodes, what a rented VPS node must have, and whether an offline copy is kept are settings of the deployment. The tool MUST support the offline copy and the full node profile and MUST NOT require either, or any node count. The **reference deployment** is three full-profile nodes in different regions with an offline copy; it is the acceptance configuration and what marketing means by "three regions".
7. **Two node profiles (C-086).** The **full profile** has OpenZFS and a hardware TPM 2.0. The **VPS profile** runs on a rented virtual server with neither. `fsquid ocfl doctor` MUST state which guarantees a node lacks, and each audit report MUST name every node's profile, the node count, whether an offline copy is kept, and what the deployment therefore cannot do. `doctor` refuses to start services only on a check the deployment's settings require.
8. **The deployment kit lives in this repository (C-073)** and ships recommended settings for three cases: the reference deployment, a small deployment made only of VPS nodes, and a single node for evaluation (C-088). They are recommendations; a deployment MAY depart from them.
9. **Jurisdiction and operator are data (U-115).** The register records for every node its jurisdiction, its operator and the legal entity that controls the operator. Each library lists the jurisdictions it may be held in. A node MUST refuse to fetch or publish a library whose list does not include its own jurisdiction, and `doctor` MUST report a node that holds one.
10. **Outside services are declared (U-116).** Every outside service a node calls is named in configuration with its jurisdiction and is replaceable without a release. A node calls no outside service that configuration does not name.
11. **Custody (C-093, C-094).** Custodians are named per library: a holdings list is sealed only by two custodians of its own library, and a signature from a custodian of another library is refused. One person MAY be a custodian of several libraries. Recovery custodians are named per depositor: each depositor has three, any two of whom rebuild the one key that opens that depositor's restricted collections and no other's.
12. **Exit and change of operator (U-117, U-118).** A depositor can pull a complete, validated copy of its libraries, with all evidence and sealed lists, over the read-only export endpoint with its own credentials. Standing up a node at a new operator is the node rebuild and needs nothing the previous operator holds.
13. **Depth (C-091, C-092).** The aggregate hierarchy is limited to 16 levels on an archive node, as in ADR 042. A deposit whose folders would exceed it is refused whole, before it touches a library, with that reason stated in its `REFUSED` file.
14. **Platforms (C-098).** A node runs on Linux, x86-64 and arm64 (C-061). The client subcommands `fsquid deposit` and `fsquid sync` run on Linux and macOS first, and on Windows through its Linux subsystem. Both wrap `rsync` and OpenSSH. A published reference script deposits with standard tools alone, so no depositor is forced to install FileSquid software.
15. **Order of delivery (C-070).** The archive node comes in the two releases after the FileSquid MVP: one node first, then the network. The work the MVP deferred does not stay ahead of it. The hosted ciphertext backup and the Ubuntu and Windows desktop releases follow. The task order is in the [implementation plan](../implementation-plan.md).

## Rationale

- **A host type, not a mode of `filesquid-server`.** The server is a multi-user API process with a UI. A node that can be damaged only through a listening service is one with no listening service. Timers and SSH sessions starting short-lived commands give an operator almost no standing power over the archive.
- **One crate above the engine.** The engine and the library layout are what make a copy readable without FileSquid. Keeping the network's behaviour out of them keeps that true and keeps the engine usable by programs that never run a node.
- **Deployment settings, with honest reports.** Fixing three nodes and an offline copy would exclude the buyers this is for. Letting a deployment choose, and making the tool say plainly what each choice gives up, keeps the guarantee where it can be checked: in the report, not in a rule nobody can meet.
- **Jurisdiction in the register.** Sovereignty is a property of where nodes are and who runs them. The software cannot provide it. It can record it, enforce the depositor's list and show it to an auditor.
- **Per-library custodians.** A holdings list is already per library. In a deployment shared by several depositors, each depositor's own people must sign for its own libraries.
- **Refusing an over-deep deposit.** Every other failed check refuses the whole deposit before it touches a library. Keeping deeper folders as path only would leave folders that cannot carry their own description.

## Assumptions

- ADR 042's layout is in place before the first node is built (Task FS-2.12).
- A hardware TPM and OpenZFS are available on dedicated servers and usually not on a rented VPS.
- OpenSSH 10 or later and `rsync` 3.2 or later are available on node and client platforms. This was not checked for macOS or Windows.
- The depositor can name operators that are not subject to the laws it wants to avoid. Whether a given operator is, is a legal question outside this ADR (C-081).
- The *proposed* limits (files to 1 TB, deposits to one million files, libraries to 250,000 files) are unmeasured (C-064).

## Alternatives Considered

- **Run nodes as `filesquid-server`.** Rejected: a listening multi-user service with a UI is the attack surface the design removes.
- **Use the ciphertext-only hosted service.** Rejected: it cannot validate, audit or repair what it cannot read, and the depositor must be able to verify a plain copy with ordinary tools.
- **Put the network's modules in `filesquid-ocfl`.** Rejected: the engine would stop being a generic OCFL 1.1 engine (C-059).
- **A separate binary for nodes.** Rejected: ADR 036 fixes one `fsquid` binary, and a second would have to be kept in step with it.
- **Require three nodes, OpenZFS, a TPM and an offline copy.** Rejected by the owner (C-086, C-088).
- **Custodians per deployment.** Rejected by the owner (C-093).
- **A depth limit of 32, as the network design proposed.** Rejected by the owner (C-091).
- **Accept an over-deep deposit and keep the deeper levels as path only.** Rejected by the owner (C-092).

## Consequences / Implications

- FileSquid has four host types, and one of them stores an organisation's plaintext with a third party. [AGENTS.md](../../AGENTS.md) sections 13 and 14 now state this exception, as amended on 2026-12-11.
- A headless Linux `fsquid` ships before any Linux desktop, and the OCFL command group is needed before the first consumer release.
- A deployment with one node cannot repair from a peer or rebuild from a peer. A deployment of VPS nodes with no offline copy has no copy on storage that the software or the provider cannot alter. Both are allowed, and both are reported.
- Requirements written for three nodes need restating against a deployment's own node count: clearing an inbox only when a deposit is on two nodes, and repair from a peer.
- The export endpoint gains a second kind of reader, a depositor identity limited to its own libraries.
- The validator has to be made independent of the writer, which it is not today.
- The alarm route is still open: the network design sends alarms through a hook to an outside receiver, and [ADR 033](./033-activity-journal-and-live-health-monitoring.md) rules out a telemetry stack. Nothing here decides it.

## Related Decisions / Notes

- [ADR 010](./010-ocfl-1-1-dual-profile.md), [ADR 016](./016-rust-ocfl-library.md), [ADR 023](./023-filesquid-ocfl-engine-and-parquet.md): the OCFL profile and engine the archive layer builds on.
- [ADR 029](./029-filesquid-unified-product-and-distributions.md): Decision 7, the release sequence, as amended here.
- [ADR 032](./032-hosting-and-privacy-model.md), [ADR 035](./035-macos-first-desktop-mvp.md), [ADR 036](./036-single-fsquid-cli.md): amended by this ADR.
- [ADR 033](./033-activity-journal-and-live-health-monitoring.md): the journal that the archive layer chains by hash; the alarm route is open.
- [ADR 040](./040-prov-o-history.md), [ADR 042](./042-aggregate-objects-and-parent-links.md): provenance per version, and the aggregate layout.
- [ADR 044](./044-second-cryptographic-suite-through-openssl.md), [ADR 045](./045-archive-layer-sync-with-rsync-over-openssh.md): the suite and the sync.
- Still open in the vision: whether one library holds one collection as a network rule only; (decided on 2026-12-11, [ADR 042](./042-aggregate-objects-and-parent-links.md) Decision 2: the vocabulary of aggregate types is open, so series, sub-series and album need no decision to join it, and an aggregate of any such type may be a parent, within ADR 042 Decision 4: a `library` or `virtual-collection` aggregate is never a parent, and a file's chain of parents must reach a `collection`. Separately, the [vision's Terminology](../product-vision-archivesnetworkxyz.md#terminology) names the aggregate of a deposit `deposit`, not `upload`, and reserves `deposit` and `holdings` to the tool); the crate's name; and whether FileSquid's Drive and `filesquid-server` later read what a deployment holds.

---
© Pieter Van Garderen (2026)
