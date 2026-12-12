# ArchivesNetworkXYZ: Product Vision

**Status:** draft, 2026-12-11.

**Standing.** This vision describes a design. Nothing in it has been built or tested, and the market position has not been tested with a single buyer. "ArchivesNetworkXYZ" is a working name. Market, competitor, price, law and tool-status statements come from web searches made on 2026-12-11; each links its source, and each is a search summary that has not been checked against the primary page unless the text says so.

**IDs.** User requirements are numbered from `U-90` and constraints from `C-058`, continuing FileSquid's numbering; some numbers are unused. The network's detailed requirements carry their own IDs in named groups (`FR-DEP-1`, `NF-7`, `SSH-10` and so on), and this vision cites them so that the allocation is traceable. Values marked *proposed* are starting points, not measurements.

## Product Vision

![Illustration: Product Vision](./assets/archivesnetworkxyz/01-product-vision.svg)

**ArchivesNetworkXYZ is open software, with a deployment kit, for sovereign and verifiable data hosting. A government or organisation keeps its records and files as plain OCFL objects on as many nodes as it decides, three in the reference deployment, in jurisdictions it chooses, run by operators it chooses, with an offline copy where the deployment calls for one. Its people's devices sync their working files through the same deployment. It can prove, for decades, that what is held is what it sent, and it can leave with everything using ordinary tools.**

Governments and organisations that want to stop depending on US technology companies are moving their daily work to open-source collaboration suites on European infrastructure. The EuroStack proposal describes the aim for a whole continent, and deployments of suites such as Nextcloud and openDesk show it happening office by office. The move leaves three gaps underneath the suite:

- **The record is not in the files.** A collaboration suite keeps versions, sharing and history in its own database. A copy of its file store is not a copy of the record, and restoring it needs the same software and the same database.
- **Storage does not prove anything.** A storage provider or a backup product copies bytes. It cannot show, years later, who deposited a file, when, and that it has not changed.
- **Sovereignty is a promise the customer cannot check.** Where the copies sit, who can be compelled to hand them over, and whether the customer can leave are stated in a contract, not shown by the system. A provider's promise does not move with the data to the next provider.

Proof built on today's signatures has a further problem. RSA and elliptic-curve signatures are expected to become forgeable once large quantum computers exist, and traffic recorded today can be decrypted then. The EU's coordinated roadmap asks member states to start the move to post-quantum cryptography by the end of 2026 and to finish high-risk uses by the end of 2030; NIST's transition plan deprecates the old algorithms after 2030 and disallows them after 2035 (see [Standards](#standards-laws-and-regulations)). Government records outlive both dates.

ArchivesNetworkXYZ answers with six commitments:

- **The depositor decides where and who.** Every node names its jurisdiction, its operator and the legal entity that controls the operator. A library lists the jurisdictions it may be held in, and a node outside that list is refused. The software cannot make a deployment sovereign; it makes the claim checkable ([C-081](#constraints-that-follow-from-the-market-2026-12-11)).
- **One file, one object.** Every uploaded file is its own [OCFL 1.1](https://ocfl.io/1.1/spec/) object, stored byte for byte as received. Every grouping described as a whole (collection, series, folder, album, deposit) is an aggregate object that holds only metadata, and every object has at most one parent; libraries, top-level collections and virtual collections have none. Versioning, repair, restore and removal work on a single file.
- **Evidence travels with the content.** Each deposit keeps the depositor's signed hash list and a record of the network sessions that delivered it, stored in the same library and protected by the same signatures as the files.
- **A signed list decides what is correct.** Once a day the receiving node lists every object it changed. Two custodians, named by the depositor for that library, sign that list offline with a post-quantum and a classical signature, and two timestamp authorities date it. When copies disagree, the signed list decides, not a vote among nodes and not the operator.
- **Post-quantum from the first upload.** Every link uses hybrid post-quantum key exchange. Restricted files are sealed at the depositor before they leave. Algorithms are named in configuration so they can be replaced without touching stored data.
- **Leave at any time, with everything.** A plain copy of a library validates and can be recovered with a JSON parser and SHA-2. Signatures can be checked with only the custodians' public keys. Moving to another operator is the same operation as rebuilding a node.

### What it is not, and what is not designed yet

The design is a place of record and a backup: files go in by deposit and come back by restore. It has no browser, no sharing and no editing, and it MUST NOT be described as a replacement for a collaboration suite ([C-082](#constraints-that-follow-from-the-market-2026-12-11)). It sits beneath one.

File syncing is part of the product ([C-085](#design-decisions)) and is built in the archive layer with `rsync` over OpenSSH ([C-087](#design-decisions)). It is a new `sync` module, separate from the Automerge sync planned for the FileSquid desktop application, and it does not yet have a detailed design. U-120 states what it has to do, and [Sync in outline](#sync-in-outline) gives a first shape. The detailed design is written during Release 0.2.0 and built in Release 0.3.0 ([C-089](#design-decisions)).

Whether FileSquid's own Drive and `filesquid-server` later become the way people read what a deployment holds is an open question.

### Sync in outline

*Proposed.* This follows C-087 and reuses what the design already has. It is a starting shape, not a specification.

- **Same transport as a deposit.** A device runs `fsquid sync`, which transfers files with `rsync` inside OpenSSH under a short-lived register certificate, as a source does for an upload. On the node the tool's receiver confines `rsync` to the sync area, as it confines an upload to an inbox. The key exchange is the hybrid post-quantum default of OpenSSH 10, so sync is post-quantum in transit with no cryptography of its own.
- **A working set beside the libraries, not in them.** Each node the device may reach holds a sync area per working set, confined as an inbox is. Sync reads and writes only there. It cannot change, hide or delete a committed object (U-120).
- **No silent overwrite.** `rsync` copies in one direction per run and does not know that two sides changed. The `sync` module therefore keeps, on each device, a record of what was last synced, decides from it what to pull and what to push, and runs `rsync` for each direction. When two devices changed the same file, both versions are kept and the conflict is reported. Deletions are propagated only when that record shows the file was synced before.
- **Backup is still a deposit.** On a schedule, or on demand, the node turns the working set as it stands into a deposit, with the hash list, receipt and sealed list every deposit gets. Only then is a file backed up and covered by post-quantum signatures.
- **Restricted working sets are sealed on the device** with `age` to post-quantum recipients, as restricted deposits are, so the operator cannot read them.

![Diagram 05: Sync, working files across devices](./assets/archivesnetworkxyz/d-05-sync.svg)

### Three ways to deploy

A **deployment** is one set of nodes with one register. There is no single global network.

| Model | Who runs the nodes | Fits |
|---|---|---|
| Self-operated | The depositor or its IT provider, on its own machines or on servers and VPS accounts it rents from providers in the jurisdictions it chose | A national or regional government with a public IT service provider; a smaller organisation with one administrator and a few rented servers |
| Federated | Several public bodies each run one node and hold each other's copies | Municipalities, universities, courts or agencies that already cooperate |
| Operated service | A provider or a preservation organisation runs the nodes under contract, on infrastructure in the jurisdictions the depositor names | Smaller bodies, NGOs and international organisations without operations staff |

In all three the depositor names the custodians of each of its libraries, holds the sealed lists and can take a complete copy without the operator's help.

### What a deployment is made of

| Part | What it is | Who runs it |
|---|---|---|
| Source | A depositor's server. It sends a folder, a deposit note and a signed hash list | The depositor |
| Receiving node | The one node a source uploads to. It verifies, packages, signs a receipt and builds the daily holdings list | An operator the depositor chose |
| Other nodes | As many as the deployment sets (C-088); two more, in other regions, in the reference deployment. Each pulls what it lacks, validates it fully and only then publishes it | Operators the depositor chose; they need not be the same one |
| Offline copy (optional, C-088; the fourth copy in the reference deployment) | A plain OCFL storage root on an encrypted disk, updated on a schedule. Whether a deployment keeps one is that deployment's decision | The depositor or an operator |
| Custodians | Two people per library who sign each of its holdings lists on offline machines or hardware tokens. One person MAY be a custodian of several libraries (C-093) | Named by the depositor for each library, not node administrators |
| Recovery custodians | Three people per depositor, in different organisations; any two can rebuild the key that opens that depositor's restricted collections (C-094) | Named by the depositor |
| Devices | The computers of the depositor's people. They sync a working set through the deployment with `fsquid sync`, using `rsync` over OpenSSH (C-085, C-087) | The depositor's people |

![Diagram 01: One deployment, one register](./assets/archivesnetworkxyz/d-01-deployment-map.svg)

### FileSquid's place

FileSquid is the only software in a deployment that understands the archive. On a node it is the `fsquid` command line on Linux, run as short-lived processes by timers and SSH sessions, with no daemon, no listening port and no user interface. The generic `filesquid-ocfl` engine and the FileSquid library layout are used as they are. Everything the network adds sits in an **archive layer** above them: `deposit`, `holdings`, `replicate`, `audit`, `restore`, `crypto` and `hooks`, and now `sync` (C-087).

The FileSquid desktop application is not part of this design. With sync in scope (C-085, C-087) the device end of a deployment is the `fsquid sync` command; whether the desktop application drives it is open. It writes the same library format, so it can open a library restored from a deployment.

![Diagram 02: Inside a node, software and what it stores](./assets/archivesnetworkxyz/d-02-inside-a-node.svg)

The hierarchy that diagram 02 draws (collection, series, folder or album, file) is one example and not a schema. The vocabulary of aggregate types is open, an aggregate of any type other than a library or a virtual collection may be a parent, and a virtual collection keeps its ordered member list in its own record ([Core Features](#core-features), [ADR 042](./architecture/042-aggregate-objects-and-parent-links.md)).

## Target Users & Customer Profile

![Illustration: Target Users & Customer Profile](./assets/archivesnetworkxyz/02-target-users-customer-profile.svg)

The buyers are public bodies and organisations that have decided, or been told, to reduce their dependence on US technology companies, and that hold data they must keep and be able to account for.

### Segments, in the order to test them

| Segment | Why it buys | Evidence found |
|---|---|---|
| 1. Public bodies moving to open-source collaboration suites | The migration has a budget and a date, and it raises the question of where the record and the backup live once the old provider is gone | Schleswig-Holstein reports 44,000 mailboxes migrated and more than 20,000 Nextcloud users ([vendor reference, October 2026](https://nextcloud.com/c/uploads/2026/10/schleswig-holstein-success-story.pdf)); Germany's federal IT provider offers Nextcloud to about 300,000 users ([Nextcloud](https://nextcloud.com/blog/german-federal-administration-relies-on-nextcloud/)); a Danish ministry is leaving Microsoft Office ([The Register, 2025-06-13](https://www.theregister.com/2025/06/13/danish_department_dump_microsoft)) |
| 2. International organisations, courts and NGOs exposed to foreign legal pressure | A sanction or an order served on a supplier can cut them off from their own records | The International Criminal Court is replacing Microsoft Office with openDesk on about 1,800 workstations ([The Register, 2025-10-31](https://www.theregister.com/2025/10/31/international_criminal_court_ditches_office/)) |
| 3. Public IT service providers and European cloud providers | They are asked for sovereign storage of record and have object storage, not proof. They are operators and resellers more than end customers | Four European providers share a Commission contract worth up to €180 million ([European Commission, 2026-04-17](https://commission.europa.eu/news-and-media/news/commission-advances-cloud-sovereignty-through-strategic-procurement-2026-04-17_en)) |
| 4. Memory institutions and the preservation organisations that serve them | They hold collections they cannot replace and know OCFL. They are partners and operators, not price competitors ([C-079](#design-decisions)) | Three member-funded networks closed between 2018 and 2025 ([Market Analysis](#market-analysis)) |

### Actors

| Actor | Jobs to be done | Pains | Gains |
|---|---|---|---|
| Chief information officer or sovereignty lead at a public body | Move off US-controlled services and show the move is real | "Sovereign" offers from the same US suppliers; promises that cannot be checked; fear of a second lock-in | Every node's jurisdiction and operator on record; a library that can be moved to another operator with standard tools |
| Records manager or archivist | Keep records for their retention period, prove they are authentic, remove them when the law requires it | The record lives in a suite's database; backups are untested; no proof of what was deposited | A signed receipt for every deposit; a restore under the original names with a hash list; deletion under two signatures |
| Security officer or data protection officer | Know who can read what, and under which law | Operators who hold keys; encryption that will not last the retention period | Restricted files sealed at the source to post-quantum recipients; the node proves they are sealed and never holds a key; a plain statement that open collections are readable by the operator |
| Systems administrator at a depositor | Send exports and new files from the depositor's server without building a pipeline | Services that ask for packaged submissions and special client software | Upload a raw folder with standard tools (`rsync` over OpenSSH), or run one `fsquid deposit` command with a queue that survives reboots |
| Custodian | Vouch for what a library holds | Being asked to trust a dashboard | A short daily list to sign offline; a chain that shows no list is missing |
| Node operator | Run a node without being able to damage the archive | Backup systems are a named target of automated intrusion; one faulty release can delete everything | No inbound port outside the tunnel; one-purpose accounts with credentials that last hours; snapshots the software cannot destroy |
| Auditor, court of audit, supervisory authority or successor body | Check the archive without trusting its operator | Evidence locked in a vendor's database | Verification on a machine with no network, no database and only public keys |

## Core Features

![Illustration: Core Features](./assets/archivesnetworkxyz/03-core-features.svg)

- **Deposit by raw folder.** A source sends any files, in any structure, with a deposit note and a SHA-512 hash list signed with a short-lived certified SSH key. No metadata file is required. A source MAY supply its own hierarchy (`AGGREGATES.csv`) and identifiers (`IDENTIFIERS.csv`). An export from a collaboration suite, a file server or a service the depositor is leaving is a raw folder like any other.
- **Two clients, one contract.** A published reference shell script does the upload with standard tools alone and is delivered first. The `fsquid deposit` client runs the same steps as one command, keeps a durable queue and verifies the node's receipt. A node cannot tell which was used.
- **Verified receipt.** The node records each upload session (who connected, from where, with which certificate, which bytes arrived), checks the signature and every hash, runs a malware scan and format identification through hooks, and refuses or quarantines the whole deposit on any failure before it touches a library. On success it returns a signed `RECEIVED` file.
- **Packaging as OCFL.** Each file is committed as its own object through the engine's one write path. A re-sent path with different bytes becomes the next version; identical bytes commit nothing. A deposit never deletes, hides or replaces anything.
- **Aggregate objects and hierarchy.** Collections, series, sub-series, folders, albums, deposits and each day's holdings are aggregate objects. The vocabulary of aggregate types is open, and an aggregate of any type other than a library or a virtual collection may be a parent, so a depositor's own hierarchy is kept as it is ([ADR 042](./architecture/042-aggregate-objects-and-parent-links.md)). Parent membership is recorded on the child only; a virtual collection keeps its ordered member list in its own aggregate record. Adding a file to a parent therefore never writes a version of that parent.
- **Signed holdings lists and proof of date.** Daily lists, hybrid signatures from two custodians, RFC 3161 timestamps from two authorities the depositor names, an optional OpenTimestamps proof, a chain from each list to the one before, and renewal timestamps before an algorithm is retired.
- **Pull-only replication.** A node asks a peer what changed and fetches it over OpenSSH. No command writes to another node. Every fetched version is fully validated and compared with the sealed list before publication. A peer that offers a different version of something already held is refused.
- **Scheduled audit and repair.** Every object is fully re-validated within a set period (*proposed*: 90 days). A failed copy is moved to quarantine, never edited or deleted, and replaced from a peer after validation against the sealed list.
- **Restore, exit and disaster recovery.** Restore one file, one deposit or a whole collection as it stood on a given date. Rebuild an empty node from a peer, or from the offline copy where the deployment keeps one. Stand up a node at a new operator the same way. Rebuild all of the tool's own state from the libraries.
- **Removal under two signatures.** Deletion is a change of state. Marking a file deleted needs a request signed by the collections owner; acting at the end of retention needs a second person's signed approval. Deposit and holdings records cannot be deleted by any command.
- **Restricted collections.** Files are sealed with `age` at the depositor. The node checks each file's header against the allowed recipient types and refuses anything unsealed.
- **Identity, jurisdiction, logging and alarms.** Every action is tied to an identity in one register, which also records each node's jurisdiction and operator. The event log is append-only, hash-chained and stored as an object so that it replicates. Alarms go through a hook with a machine-readable reason.

![Diagram 03: From a raw folder to a sealed list](./assets/archivesnetworkxyz/d-03-deposit-to-sealed-list.svg)

![Diagram 04: Keeping every copy right, and leaving](./assets/archivesnetworkxyz/d-04-replicate-audit-exit.svg)

Diagram 03 draws the custodians' signing, the checking of their signatures and the dating by the timestamp authorities in one order. This vision does not fix that order. The sequence shown is illustrative and binds nothing.

## User Requirements

![Illustration: User Requirements](./assets/archivesnetworkxyz/04-user-requirements.svg)

The last column names the detailed network requirements each statement allocates to.

### Depositors and sources

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-90 | I want to send the folder as it is on my server, without repackaging it or writing metadata first. | The network MUST accept one folder as one deposit, with any file formats and names, and MUST NOT require a metadata file. A deposit whose folders would take the aggregate hierarchy past its depth limit of 16 MUST be refused whole, before it touches a library, with that reason stated in its `REFUSED` file (C-091, C-092). Files that look like metadata MUST be stored as files and MUST NOT be parsed or matched to other files. | FR-DEP-1, FR-PKG-3 |

![U-90: Send the folder as it is](./assets/archivesnetworkxyz/u-090.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-91 | I want to upload with tools I already trust, and I do not want to be forced to install the network's software. | A reference script using only standard tools MUST be published and kept working with every release. The node's contract with a client MUST be only the tunnel, an OpenSSH session with a register certificate, the inbox layout and the `COMPLETE` marker. | CL-1, CL-2, SSH-13 to SSH-16 |

![U-91: Upload with tools I already trust](./assets/archivesnetworkxyz/u-091.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-92 | I want one command that handles interruptions and tells me when the deposit is safe. | The `fsquid deposit` client MUST keep a queue on disk, continue interrupted uploads without being asked, and mark a deposit done only on a verified receipt. It MUST NOT need the FileSquid engine, a library or a catalog on the client machine. | CL-3 to CL-7 |

![U-92: One command, safe when done](./assets/archivesnetworkxyz/u-092.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-93 | I need proof of what the network received from me. | After committing, the node MUST confirm to the source with a signed receipt that names the deposit. A deposit MUST be complete only when its receipt is committed. | FR-PKG-9, FR-PKG-10, CL-8 |

![U-93: Proof of what was received](./assets/archivesnetworkxyz/u-093.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-94 | I need the files I get back to be the files I sent. | Stored bytes MUST be identical to received bytes. The network MUST NOT strip, rewrite, transcode or normalise any file. A restore MUST return files under their original names and paths with a hash list. | FR-PKG-2, FR-DR-1 |

![U-94: Get back exactly what I sent](./assets/archivesnetworkxyz/u-094.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-95 | I want my own arrangement (series, sub-series, albums) and my own identifiers kept. | A source MAY supply a hierarchy and identifiers with a deposit. Every grouping described as a whole MUST be an OCFL object of its own, and no aggregate-level metadata may exist only outside an OCFL object. | FR-AGG-1 to FR-AGG-12, FR-PKG-7 |

![U-95: Keep my own arrangement](./assets/archivesnetworkxyz/u-095.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-96 | I want a new copy of one document to become a new version of that document, and a repeated upload to cost nothing. | The same path arriving with different bytes MUST commit the next version of that file's object. Identical bytes MUST commit nothing. | FR-PKG-6 |

![U-96: A new copy is a new version](./assets/archivesnetworkxyz/u-096.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-97 | I need restricted material to be unreadable by the operator and by anyone who records the traffic today. | For a restricted collection the node MUST refuse any content file that is not sealed to the recipient types the register allows, and MUST NOT hold, request or accept a decryption key. | FR-RST-1 to FR-RST-4, AGE-1 to AGE-9 |

![U-97: Restricted stays unreadable](./assets/archivesnetworkxyz/u-097.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-98 | I need to remove material when I am obliged to, and I need nobody to be able to remove it alone. | Deletion MUST be a state until the retention period ends. Marking MUST need the collections owner's signed request, and acting at expiry MUST need a second person's signed approval. | FR-REM-1 to FR-REM-5 |

![U-98: Remove, but never alone](./assets/archivesnetworkxyz/u-098.svg)

### Custodians, auditors and successors

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-99 | As a custodian, I want to sign without my key ever being on a server. | The tool MUST export each holdings list for signing and accept signatures made elsewhere. A node MUST refuse to load a custodian's private key. | FR-SIG-2, CR-6, SSL-6 |

![U-99: Sign without my key on a server](./assets/archivesnetworkxyz/u-099.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-100 | As a custodian, I want my signature to still mean something after elliptic curves are broken. | A list is sealed only with valid signatures from two custodians of the library it lists (C-093), each a post-quantum and a classical signature over the same digest. Neither part may be accepted alone. | FR-SIG-3, CR-4 |

![U-100: A signature that outlasts elliptic curves](./assets/archivesnetworkxyz/u-100.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-101 | I want independent proof of when each list was made, and I want that proof kept valid for decades. | Each sealed list MUST carry RFC 3161 timestamps from two authorities, the digest of the previous list, and renewal timestamps added on request without changing earlier evidence. | FR-SIG-4 to FR-SIG-7, CR-8, CR-9 |

![U-101: Proof of date, kept valid for decades](./assets/archivesnetworkxyz/u-101.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-102 | As an auditor, I want to verify a copy without the network, its database or its operators. | A storage root MUST be verifiable with no network, no database and no configuration beyond the custodians' public keys. A plain recursive copy of a library MUST validate. | FR-DR-5, FR-VAL-1 |

![U-102: Verify without the network](./assets/archivesnetworkxyz/u-102.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-103 | As an auditor, I want to see who delivered every file and over what connection. | Every upload session MUST leave session evidence, committed under the deposit's aggregate. A deposit with no session evidence MUST be refused. | FR-DEP-9, FR-DEP-10, FR-PKG-4, SSH-17, SSH-18 |

![U-103: See who delivered every file](./assets/archivesnetworkxyz/u-103.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-104 | As a funder or oversight body, I want the deployment's preservation level stated against a published scale. | Each audit MUST produce a report and a rolling summary mapped to the NDSA Levels of Digital Preservation. The summary is a self-assessment and MUST NOT be presented as a certification. | FR-AUD-6 |

![U-104: Preservation level, plainly stated](./assets/archivesnetworkxyz/u-104.svg)

### Operators

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-105 | I want a power cut at any moment to leave the archive valid. | Every publication MUST be crash-safe, and every command MUST be safe to run again after any failure and do nothing when there is nothing to do. | NF-1, NF-2, NF-3 |

![U-105: A power cut leaves it valid](./assets/archivesnetworkxyz/u-105.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-106 | I want a compromised node to be unable to damage another. | Replication MUST be pull only. The export endpoint MUST be read-only by construction. | FR-REP-1, FR-REP-6, SSH-1 to SSH-3 |

![U-106: A compromised node cannot damage another](./assets/archivesnetworkxyz/u-106.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-107 | I want nothing unverified ever published. | A full validation MUST precede publication on every node, after packaging and after every replication. The validator MUST share no parsing or path code with the writer. | FR-VAL-2 to FR-VAL-5, FR-REP-2, CT-1 |

![U-107: Nothing unverified is published](./assets/archivesnetworkxyz/u-107.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-108 | I want a node that was away for weeks to catch up by itself. | A node absent for any length of time MUST catch up without manual steps, and an interrupted fetch MUST continue from the last verified offset. | FR-REP-3, FR-REP-7, SSH-11 |

![U-108: A node catches up by itself](./assets/archivesnetworkxyz/u-108.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-109 | I want damage found and repaired before a second copy is affected. | Objects MUST be re-validated on a schedule against the sealed lists. A failed object MUST be quarantined, reported and replaced from a peer, with an administrator's approval unless automatic repair is switched on. | FR-AUD-1 to FR-AUD-5 |

![U-109: Damage found and repaired](./assets/archivesnetworkxyz/u-109.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-110 | I want to rebuild a lost node, and to know what to trust when two are lost. | The tool MUST rebuild an empty node from peers or the offline copy, validating each object as it arrives. When two nodes are lost the survivor MUST be treated as unverified until checked against the depositor's copy of the sealed lists. | FR-DR-2, FR-DR-4, FR-DR-6 |

![U-110: Rebuild a lost node](./assets/archivesnetworkxyz/u-110.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-111 | I want the software to have as little power as possible. | The tool MUST NOT open a listening socket, MUST NOT need root, and MUST run each role under its own account. Only three accounts may write to a storage root and none may delete from it. | NF-7, NF-8, FR-ACC-1 to FR-ACC-4 |

![U-111: As little power as possible](./assets/archivesnetworkxyz/u-111.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-112 | I want every action recorded, and alarms that reach a person in seconds. | One event per action in an append-only, hash-chained log stored as an object; alarms through a hook with a machine-readable reason; one fixed, uninformative message to any remote caller. | FR-LOG-1 to FR-LOG-5 |

![U-112: Every action recorded](./assets/archivesnetworkxyz/u-112.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-113 | I want to know before service starts that the machine is fit to run it. | `fsquid ocfl doctor` MUST check versions, the clock, dataset properties and every algorithm of the active suite, and MUST refuse to start services when a required check fails. | NF-9, SSL-4, SSH-4, ZFS-1 to ZFS-4 |

![U-113: Fit to run, before it starts](./assets/archivesnetworkxyz/u-113.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-114 | I want to change an algorithm without rewriting the archive. | The suite identifier MUST be written beside every signature. A new suite MUST be addable without changing stored data, and every suite ever used MUST stay verifiable. | CR-1 to CR-3, CR-12, NF-13 |

![U-114: Change an algorithm, keep the archive](./assets/archivesnetworkxyz/u-114.svg)

### What the reports say about a deployment

*Proposed wording.* `doctor` prints these lines, and every audit report repeats them, for each condition that holds (U-121, C-088). They state a fact and its consequence and do not advise.

| Condition | Line |
|---|---|
| One node | "This deployment has one node. A damaged object cannot be repaired from a peer, and a lost node cannot be rebuilt from a peer." |
| Two nodes | "This deployment has two nodes. If one is lost, the other is unverified until it is checked against the depositor's copy of the sealed lists." |
| No offline copy | "This deployment keeps no offline copy. Every copy is on a machine that is connected to a network." |
| A VPS node | "Node N runs the VPS profile: no hardware TPM, no block checksums or self-healing beneath the library, and no snapshots that the software cannot destroy." |
| Only VPS nodes and no offline copy | "No copy in this deployment is on storage that this software, or the provider of the virtual server, cannot alter. The sealed lists held by the depositor are the only independent check." |
| All nodes in one jurisdiction, or with one operator | "All nodes are in one jurisdiction" or "All nodes are run by one operator", with its name. |

### Sovereignty, exit, sync and VPS nodes

These seven statements follow from the target market (C-079) and from the decisions to support sync and rented VPS nodes (C-085 to C-089). No detailed network requirement is allocated to them yet, and each MUST be allocated before it is built.

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-115 | As a public body, I want to decide in which jurisdictions my data may be held, and I want the system to hold to that. | The register MUST record for every node its jurisdiction, its operator and the legal entity that controls the operator. Each library MUST list the jurisdictions it may be held in. A node MUST refuse to fetch or publish a library whose list does not include the node's jurisdiction, and `doctor` MUST report any node that holds one. | Not allocated |

![U-115: Decide the jurisdictions](./assets/archivesnetworkxyz/u-115.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-116 | I want to see every outside service the deployment depends on, and to replace any of them. | Every outside service a node calls (timestamp authorities, certificate authority, time sources, malware signature feed, alarm receiver) MUST be named in configuration with its jurisdiction and MUST be replaceable without a new release. A node MUST call no outside service that configuration does not name. | Not allocated |

![U-116: See every outside service](./assets/archivesnetworkxyz/u-116.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-117 | I want to leave with everything, at any time, without the operator's help. | A depositor MUST be able to pull a complete, validated copy of its libraries, with all evidence and sealed lists, over the read-only export endpoint using its own credentials. The copy MUST meet U-102. | Not allocated; builds on FR-REP-6, FR-DR-5 |

![U-117: Leave with everything](./assets/archivesnetworkxyz/u-117.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-118 | I want to change operator, or run a node myself, without starting again. | Standing up a node at a new operator MUST be the node rebuild of U-110 and need nothing the previous operator holds. The deployment kit MUST be enough to build a node with no help from its authors. | Not allocated; builds on FR-DR-2, [C-073](#design-decisions) |

![U-118: Change operator without starting again](./assets/archivesnetworkxyz/u-118.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-119 | As a records manager, I want the proof of date to have legal effect where I am. | The timestamp authorities MUST be chosen per deployment. A token from a qualified trust service provider under eIDAS MUST be accepted, and the audit report MUST state for each sealed list which authorities dated it. | Not allocated; builds on FR-SIG-4 |

![U-119: Proof of date with legal effect](./assets/archivesnetworkxyz/u-119.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-120 | I want the files I am working on to be the same on each of my devices, through servers my organisation controls, and safe from someone who records the traffic today. | Devices enrolled in the register MUST be able to sync a working set through a deployment with `fsquid sync`. Sync MUST be a module of the archive layer, MUST transfer files with `rsync`, and MUST run only inside OpenSSH sessions with a register certificate and hybrid post-quantum key exchange; it MUST NOT open a listening socket or add a second transport. Sync MUST read and write only its own sync area and MUST NOT change, hide or delete any committed object. Two changes to one file MUST both be kept and the conflict reported. Sync MUST NOT be treated as a backup: a file is safe only when it is in a deposit with a committed receipt (U-93). A restricted working set MUST be sealed on the device. | Not allocated; builds on SSH-13 to SSH-18, FR-RST-1 to FR-RST-4, NF-7 |

![U-120: The same files on each device](./assets/archivesnetworkxyz/u-120.svg)

| ID | Statement | Requirement | Network requirements |
|---|---|---|---|
| U-121 | I want to run a node on a VPS I rent, and I want to be told exactly what I give up. | A node MUST be able to run on a rented virtual server with no hardware TPM and no OpenZFS. `doctor` MUST state which guarantees are then missing (storage unlocked without a TPM, no block checksums or self-healing beneath the library, no snapshots the software cannot destroy), and the audit report MUST name each node's profile. What a VPS node must have beyond that, how many nodes there are, and whether the deployment keeps a full-profile node or an offline copy, MUST be settings of the deployment and MUST NOT be fixed by the tool (C-088). | Not allocated; extends C-061, NF-9, ZFS-1 to ZFS-4 |

![U-121: A node on a rented VPS](./assets/archivesnetworkxyz/u-121.svg)

## Terminology

![Illustration: Terminology](./assets/archivesnetworkxyz/05-terminology.svg)

These names are specific to the network, apart from the first two, which are FileSquid's own. Where this table defines a name that the [FileSquid vision](./product-vision.md#terminology) also defines, such as collection, this table governs in this document. FileSquid's other names keep their meaning from that vision.

| Name | Meaning |
|---|---|
| **library** | A FileSquid library: one folder that holds one OCFL storage root. In a deployment one library holds one collection of a depositor |
| **file** | One uploaded file, kept as its own OCFL object |
| **depositor** | The government body or organisation whose data a deployment holds |
| **operator** | The organisation that runs a node. It may be the depositor, its IT provider or a contracted service |
| **deployment** | One set of nodes with one register, serving one depositor or a group of depositors that agreed to share it |
| **jurisdiction** | The state whose law governs a node's site and its operator, as recorded in the register (U-115) |
| **source** | A depositor's server that is enrolled in the register and uploads to one receiving node |
| **node** | A server of a deployment that holds every library it is allowed to hold. A **receiving node** is the one node a given source uploads to; it has a named fallback |
| **deposit** | One folder in a source's inbox: a deposit note, a signed hash list, the files, and a `COMPLETE` marker written last. A node records each deposit as one aggregate object of type `deposit`, and each version of a file that the deposit commits names that aggregate as `deposit_id` in its provenance record. `deposit_id` is kept only there: it is not part of the metadata record and is separate from the file's one `parent_id`, so it never places a file in the hierarchy (owner decision 2026-12-11, verbatim: "yes, rename both to deposit and deposit_id"). "Upload" names only the act of sending and a single network session |
| **inbox** | The area on a receiving node that one source can write to and from which it can read back only its own `RECEIVED` and `REFUSED` files |
| **aggregate object** | The OCFL object of a grouping described as a whole. It holds only metadata. The types `deposit` and `holdings` are reserved to the tool |
| **collection** | For a public body this is whatever it keeps and accounts for as one thing: a record series, a register, a department's file share, a digitised collection |
| **class** | `open` or `restricted`, set on a collection and inherited by everything beneath it |
| **holdings list** | The list, for one library and one day of change, of every object created or changed with its head version and inventory digest |
| **sealed list** | A holdings list with valid hybrid signatures from two custodians of its library |
| **receipt** | The node's signed statement of what it received, verified and committed for one deposit |
| **register** | The one file that lists every source, node service, administrator and custodian with identity, role, scope, public keys and expiry, and every library with its class, owner, custodians and retention |
| **quarantine** | The area where a deposit or object that failed a check is moved. Nothing in it is edited or deleted until an administrator decides |
| **suite** | A named set of algorithms, for example `fsq-arch-2026a` |
| **archive layer** | The FileSquid modules above the OCFL engine and the library layout that provide deposit, holdings, replication, audit, restore, cryptography, hooks and sync |

## Technical Stack

![Illustration: Technical Stack](./assets/archivesnetworkxyz/06-technical-stack.svg)

Nothing outside this table is used. A deployment runs no other OCFL software, backup program, object store, sync tool or identity service. Every software component is open source and runs on machines the operator controls. The outside services are the timestamp authorities and, if used, the malware signature feed and OpenTimestamps (U-116).

| Component | Job | How FileSquid relates to it |
|---|---|---|
| `filesquid-ocfl` and the archive layer, as one `fsquid` binary (Rust) | Receives deposits, records session evidence, writes one OCFL object per file, validates, keeps signed holdings lists, replicates, audits, repairs, restores | The tool itself |
| OpenSSL 3.5 or later | Hashing, signing, verifying, timestamps (ML-DSA, SLH-DSA, Ed25519, SHA-2, RFC 3161). 3.5 is the first release with the three NIST post-quantum standards and is a long-term support release, supported until 2030-04-08 ([release announcement](https://openssl-library.org/post/2025-04-08-openssl-35-final-release)) | The one linked library, behind the `crypto` module, on native node builds only |
| OpenSSH 10 or later | Every transfer, with hybrid ML-KEM-768 and X25519 key exchange (`mlkem768x25519-sha256`, the default since 10.0; [release notes](https://www.openssh.com/txt/release-10.0)); identity by short-lived certificates | A defined interface to a separate program; the tool never speaks the SSH protocol |
| WireGuard with Rosenpass | The private network; the only route to a node. Rosenpass is an open-source key exchange with published symbolic analysis; the search found no independent audit, and one downstream product has deprecated it ([Rosenpass at NLnet](https://nlnet.nl/project/Rosenpass/), [NetBird documentation](https://docs.netbird.io/client/post-quantum-cryptography)) | None, by design. The OpenSSH session inside the tunnel has its own post-quantum key exchange, so the tunnel is not the only protection |
| OpenZFS | Storage on every full-profile node; a VPS node MAY run without it (C-086, U-121): encryption at rest, block checksums, self-healing, snapshots | Checks dataset settings, asks for snapshots through a hook, reports scrub results; cannot destroy a snapshot |
| age 1.3 or later | Sealing restricted files at the depositor. Post-quantum recipients (X25519 with ML-KEM-768, recipient strings beginning `age1pq1`) are built in from v1.3.0, and a file cannot be encrypted to both post-quantum and classical recipients ([age v1.3.0 package documentation](https://pkg.go.dev/filippo.io/age@v1.3.0)) | A read-only check of each file's header |
| Linux with systemd | Operating system of every node; timers start each job (x86-64 and arm64) | Runs the tool |
| rsync 3.2 | The transfer program inside OpenSSH for uploads from sources and for sync from devices (C-087) | Confined to one inbox or one sync area by the tool's receiver |
| step-ca | Internal certificate authority issuing SSH certificates that last hours, run by the operator | Read through OpenSSH |
| ClamAV, Siegfried | Malware scan and format identification before packaging. ClamAV's signature updates come from an outside feed, which U-116 requires to be named and replaceable | Through hooks |
| chrony with authenticated time | A trustworthy clock | The tool refuses to sign without it |
| Two RFC 3161 timestamp authorities, OpenTimestamps | Independent proof of the date of each holdings list. The depositor chooses the authorities; in the EU these can be qualified trust service providers (U-119). Public authorities are reported to sign with classical keys still, which is why the design renews timestamps and adds a hash-chain proof | Through OpenSSL; a token obtained elsewhere can be attached |
| Hardware tokens or an offline signing machine | Hold the custodians' keys away from every node. As of the search, a next-generation YubiKey with ML-DSA is in a developer beta and no token with SLH-DSA was found, so the offline machine is the likely first route ([Yubico PQC beta programme](https://www.yubico.com/pqc-beta-program)) | The signing step |
| TPM 2.0 in each full-profile node | Unlocks storage at boot and guards the node's signing key. A VPS node has none, or a virtual one the provider controls, and `doctor` says so (U-121) | Through OpenZFS and OpenSSL |
| Prometheus Alertmanager | Receives alarms and pages a person | Through a hook |
| State | SQLite catalog, indexes and locks on local disk, all rebuildable from the libraries | Existing FileSquid behaviour |
| Configuration | One TOML file per node and one TOML register, kept in a reviewed repository; no secrets | Read-only to every service account |

Signing suite `fsq-arch-2026a`: SHA-256 in OCFL inventories; SHA-512 per file from the source's hash list and over each holdings list; custodians sign with SLH-DSA-SHA2-192s and Ed25519; nodes sign receipts with ML-DSA-65 and Ed25519; proof of date by RFC 3161 tokens with a SHA-512 imprint. The tool encrypts nothing: links are encrypted by WireGuard and OpenSSH, disks by OpenZFS on full-profile nodes, and restricted files by age. Disk encryption on a VPS node is whatever its deployment sets (U-121).

## Standards, Laws, and Regulations

![Illustration: Standards, Laws, and Regulations](./assets/archivesnetworkxyz/07-standards-laws-and-regulations.svg)

| Area | Application and boundary |
|---|---|
| Preservation layout | [OCFL 1.1](https://ocfl.io/1.1/spec/), with no layout extension and nothing in a library that needs this tool to read |
| Preservation context | ISO 14721 (OAIS): the deposit files are the provenance and fixity information of a submission. [NDSA Levels of Digital Preservation](https://ndsa.org/publications/levels-of-digital-preservation/), version 2.0 (2019), with minor wording changes in version 2.1 (2026), with the areas Storage, Integrity, Control, Metadata and Content: the design's self-assessment is level 4 in Storage, Integrity and Control, and level 2 to 3 in Metadata and Content, which depend on what depositors supply. Not a certification |
| Foreign legal reach | The reason the market exists. Under the US CLOUD Act a US company can be ordered to produce data it controls wherever the data sits. Microsoft France told a French Senate inquiry on 2025-06-10 that it could not guarantee that French citizens' data would never be handed to US authorities without French consent ([The Register, 2025-07-25](https://www.theregister.com/2025/07/25/microsoft_admits_it_cannot_guarantee/)). The design's answer is structural: the depositor picks operators that are not subject to the laws it wants to avoid, and seals what must not be readable. Which operators are subject to which laws is a legal question for each deployment, and this vision does not answer it |
| Sovereignty assessment in the EU | The Commission's Cloud Sovereignty Framework scores providers on 48 criteria in eight categories and assigns a Sovereignty Effectiveness Assurance Level; SEAL-2 is data sovereignty, SEAL-3 technological autonomy and SEAL-4 full sovereignty ([European Commission, 2026-06-01](https://commission.europa.eu/news-and-media/news/sovereign-cloud-framework-explained-2026-06-01_en)). The proposed Cloud and AI Development Act, published 2026-06-03 and still in negotiation, would have public bodies use recognised cloud services at defined assurance levels and states an open-source-first principle ([European Commission](https://digital-strategy.ec.europa.eu/en/policies/cloud-and-ai-development-act)). Both assess a provider and a deployment, not a piece of software. The design has not been scored against either |
| Switching and exit | The EU Data Act has applied since 2025-09-12. It gives customers of data processing services a right to switch, caps switching charges at cost, and prohibits them, egress fees included, from 2027-01-12 ([Latham & Watkins, August 2025](https://www.lw.com/en/insights/2025/08/EU-Data-Act-Significant-New-Switching-Requirements-Due-to-Take-Effect-for-Data-Processing-Services)). U-117 and U-118 go further than the law asks: exit needs no cooperation and no conversion |
| Electronic archiving as a trust service | Regulation (EU) 2024/1183 added qualified electronic archiving to eIDAS. Implementing Regulation (EU) 2025/2532 sets its rules and applies CEN/TS 18170:2025 with adaptations, including a qualified timestamp for the time of events ([EUR-Lex](https://eur-lex.europa.eu/eli/reg_impl/2025/2532/oj)); one source gives 2026-01-06 as its date of entry into force. Receipts, session evidence, sealed lists and timestamps are the kind of evidence that standard is about. Nobody has compared the design with it, a qualified service is a property of an audited provider, and no claim of conformity may be made ([C-083](#constraints-that-follow-from-the-market-2026-12-11)) |
| Provenance | [W3C PROV-O](https://www.w3.org/TR/prov-o/) for each version's provenance record |
| Digital evidence | ISO/IEC 27037 principles: record who handled what and when, and show the record has not changed |
| Post-quantum signatures and key exchange | NIST FIPS 203 (ML-KEM), FIPS 204 (ML-DSA), FIPS 205 (SLH-DSA). The EU's Coordinated Implementation Roadmap (June 2025) asks member states to start the transition by the end of 2026, to move high-risk uses by the end of 2030 and the rest as far as feasible by 2035 ([European Commission](https://digital-strategy.ec.europa.eu/en/library/coordinated-implementation-roadmap-transition-post-quantum-cryptography)). Germany's BSI says post-quantum schemes should be used in combination with classical ones where possible ([BSI](https://bsi.bund.de/EN/Themen/Unternehmen-und-Organisationen/Informationen-und-Empfehlungen/Quantentechnologien-und-Post-Quanten-Kryptografie/quantentechnologien-und-post-quanten-kryptografie.html)), and France's ANSSI strongly recommends hybrids for products that must protect for a long time ([ANSSI follow-up position paper](https://cyber.gouv.fr/sites/default/files/document/follow_up_position_paper_on_post_quantum_cryptography.pdf)). Every key exchange in this design is a hybrid, and so is every signature meant to last: custodians' signatures on holdings lists and nodes' signatures on receipts. SSH certificates and a source's signature on its hash list are classical and are valid for hours only. NIST IR 8547 deprecates quantum-vulnerable public-key algorithms after 2030 and disallows them after 2035; commentary on its final version says the disallowance was not meant to cover hybrids ([summary of the final report](https://www.helpnetsecurity.com/2026/10/28/nist-post-quantum-cryptography-migration-roadmap/)). That reading rests on commentary and MUST be checked against the NIST text |
| Classical signatures and hashes | RFC 8032 (Ed25519), FIPS 180-4 (SHA-2) |
| Proof of date | [RFC 3161](https://www.rfc-editor.org/rfc/rfc3161) timestamps; RFC 4998 as the model for renewing them (whether it is implemented is an open question). An individual Internet-Draft profiles RFC 4998 so that each renewal uses a different signature primitive ([draft-alhemeiri-wathiqa-pqc-ers](https://datatracker.ietf.org/doc/draft-alhemeiri-wathiqa-pqc-ers/)); it is experimental and not a standard |
| Requirements language and time | RFC 2119 terms; RFC 3339 UTC timestamps |
| Descriptive metadata | Dublin Core `/terms/` in aggregate records (`parent_id` maps to `dcterms:isPartOf`); whatever a depositor supplies is stored unparsed |
| Privacy and data protection | Open collections are readable by the node operator. The controller and processor roles, the lawful basis for holding personal data, and the transfer rules that apply when a node sits in another state are not addressed by the design and need qualified review before the first depositor is enrolled |
| Public records law | Many states restrict where public records may be held and who may hold them. The retention period and the action at expiry are set per library in the register; the duties that drive them belong to each depositor. No national records law was researched |
| Canada | Shared Services Canada has started a procurement for sovereign cloud capability that prefers Canadian-owned and controlled providers ([Shared Services Canada](https://www.canada.ca/en/shared-services/services/digital-sovereignty.html)), and the Treasury Board Secretariat has published a digital sovereignty framework ([Government of Canada](https://www.canada.ca/en/government/system/digital-government/digital-government-innovations/cloud-services/digital-sovereignty/digital-sovereignty-framework-improve-digital-readiness.html)). The design's jurisdiction list is not specific to Europe |

## Technical & Domain References

![Illustration: Technical & Domain References](./assets/archivesnetworkxyz/08-technical-domain-references.svg)

- Tools: [OpenSSH 10.0 release notes](https://www.openssh.com/txt/release-10.0) and [OpenSSH post-quantum page](https://www.openssh.com/pq.html); [OpenSSL 3.5 release](https://openssl-library.org/post/2025-04-08-openssl-35-final-release); [age v1.3.0](https://pkg.go.dev/filippo.io/age@v1.3.0); [Rosenpass](https://nlnet.nl/project/Rosenpass/).
- Standards: [OCFL 1.1](https://ocfl.io/1.1/spec/); [NDSA Levels of Digital Preservation](https://ndsa.org/publications/levels-of-digital-preservation/); [W3C PROV-O](https://www.w3.org/TR/prov-o/); [RFC 3161](https://www.rfc-editor.org/rfc/rfc3161); [Implementing Regulation (EU) 2025/2532](https://eur-lex.europa.eu/eli/reg_impl/2025/2532/oj); the Commission's [white paper on archiving under eIDAS 2](https://digital-strategy.ec.europa.eu/en/library/earchiving-white-paper-eidas2).
- Sovereignty: [EuroStack](https://eurostack.eu/) and the [Bertelsmann Stiftung report](https://bertelsmann-stiftung.de/en/our-projects/reframetech-algorithmen-fuers-gemeinwohl/project-news/eurostack-a-european-alternative-for-digital-sovereignty); the Commission's [Cloud Sovereignty Framework explainer](https://commission.europa.eu/news-and-media/news/sovereign-cloud-framework-explained-2026-06-01_en); the [Cloud and AI Development Act proposal](https://digital-strategy.ec.europa.eu/en/policies/cloud-and-ai-development-act).
- Preservation domain: [2023 NDSA Storage Survey report](https://ndsa.org/2024/10/21/2023-ndsa-storage-survey-report-published.html); [British Library cyber incident review, 2024-03-08](https://www.bl.uk/home/british-library-cyber-incident-review-8-march-2024.pdf); [LOCKSS polling and repair protocol](https://documents.clockss.org/index.php/LOCKSS:_Polling_and_Repair_Protocol).

## Value Propositions

![Illustration: Value Propositions](./assets/archivesnetworkxyz/09-value-propositions.svg)

- **For a public body leaving US-controlled services:** a place of record it can show to be where it says it is, run by whom it says, and that it can move without anyone's permission (U-115 to U-118).
- **For its records manager:** a signed receipt for every deposit, a restore that can be checked against the depositor's own hash list, and proof of date from authorities with standing in its own jurisdiction (U-93, U-94, U-119).
- **For its security and data protection officers:** restricted material that neither the operator nor someone who records the traffic today and waits can read, and no pretence about the rest (U-97, C-062).
- **For its systems administrator:** no repackaging and no mandatory client software (U-90, U-91).
- **For custodians, auditors and oversight bodies:** proof that does not depend on trusting the operator, the software or today's signature algorithms (U-99 to U-104).
- **For an operator:** a service to sell above raw storage, on a node that exposes nothing outside the tunnel, runs no daemon and cannot delete what it stores (U-106, U-111).

## Unfair Advantage / The Moat

![Illustration: Unfair Advantage / The Moat](./assets/archivesnetworkxyz/10-unfair-advantage-the-moat.svg)

Every component is open and standard, so the design can be copied. What is hard to copy:

- **First to be post-quantum by design on servers the customer controls.** The search of 2026-12-11 found no product that an organisation can run on servers or VPS accounts it rents or owns, that backs up and syncs its files there, and that was designed around post-quantum cryptography from the start. Hosted drives are beginning to add it; self-operated backup and sync tools were not found to state it at all ([The greenfield](#the-greenfield)). An established product has to retrofit: change its formats, re-sign or re-encrypt what it already holds, and carry the old algorithms for its existing customers. This design has no installed base and no stored data to migrate. Hybrid signatures cover every holdings list and receipt, hybrid key exchange covers every link, the suite is named beside every signature, and renewal is built in, in the form European agencies recommend. The lead lasts only until others ship, so it has to be used to win the first deployments, not relied on. Backup has a post-quantum design today; sync has an outline and a release (C-089) ([C-084](#constraints-that-follow-from-the-market-2026-12-11)).
- **Sovereignty the customer can check and carry.** Jurisdiction and operator are data in the register, proof is signed by the depositor's own people, and exit is a plain copy. A provider whose sovereignty lives in its corporate structure cannot offer that without giving up what holds its customers.
- **Evidence inside the archive.** Session evidence, the source's hash list, receipts and signed lists are ordinary objects in the same library, covered by the same signatures as the content. A service that keeps evidence in a database cannot hand it over with the data.
- **Verification without the product.** A library can be checked with a JSON parser, SHA-2 and public keys. Most services cannot promise that without redesign.
- **One engine that owns the whole path.** The same tool receives, packages, validates, replicates, audits and restores, with one write path and a validator that shares no code with the writer.
- **A preservation pedigree.** OCFL, fixity audit and provenance come from the archives field, where keeping data for decades is the ordinary job. Storage and collaboration vendors would have to learn it.

The honest weaknesses: none of this exists yet; the largest risk is the software, not the cryptography; the design has no access layer; it has no certification of any kind; and a new, small supplier is the opposite of what public procurement is built to choose.

## Key Constraints

![Illustration: Key Constraints](./assets/archivesnetworkxyz/11-key-constraints.svg)

| ID | Constraint |
|---|---|
| C-058 | Nothing in this design has been built or tested. No statement in this vision may be presented as a property of working software until the acceptance list is met. |
| C-059 | The `filesquid-ocfl` engine MUST stay a generic OCFL 1.1 engine. The network places three requirements on it: verified copy-in of an existing object version with the root inventory published last, a read-only open mode, and validation that reports OCFL error codes. Everything else belongs to the archive layer. |
| C-060 | The archive layer MUST be a library module that uses only the public interface of the engine and the library layout, and MUST NOT open, write or rename anything inside a library itself. |
| C-061 | A node MUST run on Linux. The tool MUST still work on a filesystem without snapshots, and `doctor` MUST then state which guarantees are missing. |
| C-062 | The network MUST NOT claim to keep restricted content confidential from its operator on any basis other than sealing at the source. Open collections are readable by the operator, and the network MUST say so. |
| C-063 | The NDSA levels are a self-assessment and MUST NOT be marketed as certification. |
| C-064 | Size limits are *proposed* and unmeasured: files to 1 TB, deposits to one million files, libraries to 250,000 files. Measured figures MUST replace them before they are published as limits. A government file share may exceed them. |
| C-065 | A first load of many terabytes SHOULD be shipped on encrypted disks and ingested through the same verification. At 100 Mbit/s, 10 TB takes more than nine days of unbroken transfer. |
| C-066 | If a depositor's recovery key for restricted collections is lost, its sealed files cannot be opened by anyone. Each depositor's two-of-three rebuild MUST be rehearsed yearly. |
| C-067 | The evidence proves which credential and connection delivered the bytes. It MUST NOT be presented as proof of who was at the keyboard or of anything about a file before it reached the source server. |

### Constraints found in research (2026-12-11)

| ID | Constraint |
|---|---|
| C-074 | OpenSSL 3.5 is supported until 2030-04-08. Nodes MUST be able to move to a later OpenSSL release without changing stored data, and `doctor` MUST report an OpenSSL release that is out of support. |
| C-075 | The custodians' signature uses SLH-DSA, and no hardware token that holds an SLH-DSA key was found. Until one exists and is tested, the offline signing machine MUST be a supported and documented route, not a fallback. |
| C-076 | Public timestamp authorities are reported to sign with classical keys. Proof of date MUST NOT be described as post-quantum on the strength of the tokens alone; it rests on renewal and on the hash-chain proof. |
| C-077 | Rosenpass has no independent audit that the search could find. The network MUST NOT rely on the tunnel as its only post-quantum protection for any data in transit. |
| C-078 | The business model MUST NOT assume that membership dues alone will be paid for a service members do not use. A depositor counts only once it has deposited a collection. |

### Constraints that follow from the market (2026-12-11)

*Proposed.* They follow from the target market (C-079), from the post-quantum position and from the research.

| ID | Constraint |
|---|---|
| C-080 | Revenue MUST NOT depend on a margin on storage capacity. Storage is bought by the depositor or its operator at cost; what is sold is software support, operation and assurance ([Revenue Streams](#revenue-streams)). |
| C-081 | Sovereignty is a property of a deployment: where its nodes are and who operates them. The software MUST NOT be described as sovereign in itself, and no deployment may be described as outside a given state's legal reach without legal advice specific to that deployment. |
| C-082 | The network MUST NOT be described as a replacement for a collaboration suite or a file-sharing service. It has no browsing, sharing or editing. |
| C-083 | No certification, attestation or qualified status exists. The network MUST NOT claim or imply conformity with the Cloud Sovereignty Framework, the Cloud and AI Development Act, any national cloud security scheme, or qualified electronic archiving under eIDAS. A mapping to any of them is a self-assessment until an accredited body says otherwise. |
| C-084 | The post-quantum position MAY be marketed as "post-quantum by design, on servers you control", for backup and for sync (C-085). It MUST NOT be marketed as "the only" or "the first" without a dated search behind the words, and MUST NOT be stated of working software before the acceptance list is met (C-058). For sync the claim MUST be worded exactly: synced files are protected by post-quantum key exchange in transit, and by post-quantum signatures once they are in a deposit. The search MUST be repeated before each release announcement. |

### Design decisions

Decided on 2026-12-11.

| ID | Decision |
|---|---|
| C-070 | The network is delivered in the two releases after the FileSquid MVP (Release 0.1.0). Release 0.2.0 MUST deliver one archive node that receives a deposit, survives power cuts and returns the collection. Release 0.3.0 MUST deliver the three-node network with signed holdings lists, replication, audit, repair, node rebuild and the offline copy. Hosted ciphertext backup and the Ubuntu and Windows desktop releases move to later release numbers. Note 2026-12-11: those numbers are Release 0.4.0 (the deferred MVP rows and the first encrypted backup), Release 0.5.0 (the Ubuntu and Windows desktop releases) and Release 0.6.0 (accounts, billing and hosted preservation), numbered under the owner's decision of that day, verbatim: "Option A for PR201"; the owner confirmed the numbers 0.4.0, 0.5.0 and 0.6.0 on 2026-12-12, verbatim: "confirm 0.4.0, 0.5.0, 0.6.0 numbering" ([C-025](./product-vision.md#release-sequence)). |
| C-071 | On an archive node, stored bytes MUST be identical to received bytes (U-94). The rule that an upload strips embedded metadata into the record MUST NOT apply there. |
| C-072 | OpenSSL 3.5 or later is accepted as a linked dependency on native node builds, with `fsq-arch-2026a` as a second cryptographic suite beside FileSquid's existing one. |
| C-073 | The node deployment kit (tunnel, certificate authority, time service, service accounts, OpenSSH settings, storage datasets, timers and reference hooks) MUST live in the FileSquid repository. |
| C-079 | The target market is governments and organisations that want an open, portable, sovereign option for hosting their data and that are disconnecting from US technology companies, as the EuroStack project describes. The network MUST NOT be positioned as a storage service that competes on per-terabyte price with kindred preservation organisations. Those organisations are partners and possible operators. |
| C-085 | File syncing is part of the product and of what is marketed, with backup, as post-quantum by design on servers the customer controls. Sync needs a detailed design (U-120, C-087). |
| C-086 | A rented VPS is a supported node. The requirements for OpenZFS and a hardware TPM become a full profile beside a VPS profile, and the tool MUST report which profile each node runs (U-121). |
| C-087 | Sync is built in the archive layer, as a `sync` module that transfers files with `rsync` over OpenSSH. It does not use Automerge or FileSquid's existing cryptographic suite. The Automerge sync planned for the FileSquid desktop application is a separate feature and is not changed by this decision. |
| C-088 | The number of nodes, the minimum for a VPS node and whether an offline copy is kept are requirements of a particular deployment, set in its configuration, not of the software. Three full-profile nodes in different regions with an offline copy is the reference deployment, not a rule. The tool MUST support the offline copy and the full node profile, MUST NOT require either or any node count, and MUST report in `doctor` and in each audit report what a deployment has chosen and which guarantees it therefore lacks: with one node there is no peer to repair from or to rebuild from, and with two the loss of one leaves a survivor that U-110 treats as unverified. Release 0.3.0 still delivers the three-node network and the offline copy as capabilities and as the acceptance configuration (C-070). Marketing MAY say "three regions"; it describes the reference deployment, and what a given deployment actually has is stated by its own `doctor` and audit reports. The deployment kit (C-073) MUST ship recommended settings for three cases: the reference deployment, a small deployment made only of VPS nodes, and a single node for evaluation; they are recommendations, and a deployment MAY depart from them. |
| C-089 | Sync is specified during Release 0.2.0 and built in Release 0.3.0. Release 0.2.0 MUST deliver a reviewed specification of the `sync` module (U-120). Release 0.3.0 MUST deliver `fsquid sync` beside the deposit client. This adds to C-070 and changes nothing else in it. |
| C-091 | The depth limit for the aggregate hierarchy is 16. |
| C-092 | A deposit whose folders nest deeper than the depth limit allows is refused with a stated reason. It is not accepted with the deeper levels kept as path only (U-90). |
| C-093 | Custodians are named per library. The register lists each library's custodians, a holdings list is sealed only by two custodians of its own library, and a signature from a custodian of another library MUST be refused. One person MAY be a custodian of several libraries. In a deployment shared by several depositors, each depositor's own people sign for its own libraries. |
| C-094 | Recovery custodians are named per depositor. Each depositor has its own three recovery custodians and its own recovery key, which opens all of that depositor's restricted collections and no other depositor's. |
| C-096 | The archive layer is a separate crate in the FileSquid workspace, shipped in the same `fsquid` binary (C-060). |
| C-097 | The archive node is a host type of its own, with its own privacy statement: the operator can read open collections, and restricted collections are sealed at the depositor. |
| C-098 | `fsquid deposit` and `fsquid sync` are subcommands of the one `fsquid` binary. They run on Linux and macOS first, and on Windows through its Linux subsystem. Both wrap `rsync` and OpenSSH and replace neither; the reference script stays the way to deposit with no FileSquid software (U-91). |

## Market Analysis

![Illustration: Market Analysis](./assets/archivesnetworkxyz/12-market-analysis.svg)

**The dependence.** European providers hold about 15% of the European cloud market, down from 29% in 2017 and flat since 2022, and Amazon, Microsoft and Google hold about 70% ([Synergy Research, July 2025](https://srgresearch.com/articles/european-cloud-providers-local-market-share-now-holds-steady-at-15)). The EuroStack report, led by Francesca Bria for the Bertelsmann Stiftung in February 2025, proposes a European stack from chips to data at about €300 billion over ten years, with a "Buy European" rule for public procurement ([Bertelsmann Stiftung](https://bertelsmann-stiftung.de/en/our-projects/reframetech-algorithmen-fuers-gemeinwohl/project-news/eurostack-a-european-alternative-for-digital-sovereignty), [CEPS](https://www.ceps.eu/a-bold-proposal-to-build-the-eurostack-because-doing-nothing-isnt-an-option-anymore/)). The search found no evidence that the money has been committed, and commentary still calls the concept vague. EuroStack is a description of the demand, not a customer and not a fund.

**Evidence that governments pay.**

- Gartner forecasts European spending on sovereign cloud infrastructure at $6.9 billion in 2025, $12.6 billion in 2026 and $23.1 billion in 2027 ([Gartner, 2026-02-09](https://www.gartner.com/en/newsroom/press-releases/2026-02-09-gartner-says-worldwide-sovereign-cloud-iaas-spending-will-total-us-dollars-80-billion-in-2026)). This is infrastructure as a whole. No source measures the part that is storage of record with proof.
- In April 2026 the Commission awarded a sovereign cloud contract worth up to €180 million over six years to four European providers or consortia, with SEAL-2 as the entry level ([European Commission](https://commission.europa.eu/news-and-media/news/commission-advances-cloud-sovereignty-through-strategic-procurement-2026-04-17_en)).
- Nextcloud reports that leads roughly tripled and bookings rose more than 50% in 2025 over 2024, and that it is profitable with about 170 staff ([Nextcloud press release](https://nextcloud.com/blog/press_releases/sovereign-workspace-momentum/)); these are the vendor's own figures. Its list price for 100 users or more is about €71 to €205 per user a year, depending on the plan ([Nextcloud pricing](https://nextcloud.com/pricing/)). At those list rates a public body with 1,000 users would pay about €71,000 to €205,000 a year for the suite's subscription alone, before hosting and before any volume discount.
- Named migrations: Schleswig-Holstein, Germany's federal administration, a Danish ministry and the International Criminal Court ([Segments](#segments-in-the-order-to-test-them)).

**What is missing from what they buy.** A collaboration suite keeps part of the record in its database: its own community guidance says a backup must include the database, the configuration and the data directory together, and that files restored without the database are raw data without context ([Nextcloud community guide](https://help.nextcloud.com/t/101-backup-what-and-why-not-how/217496)). European object storage keeps bytes at commodity prices ([Key Competitors](#key-competitors)). Neither gives a public body a signed, dated, independently checkable account of what it holds. That gap is the product. Whether buyers see it as a gap worth a budget line is not known.

**Why now.**

- **Law that makes exit cheap.** From 2027-01-12 the EU Data Act prohibits switching charges, egress fees included.
- **Law that may make sovereignty a procurement criterion.** The Cloud and AI Development Act was proposed on 2026-06-03 and is in negotiation. It is not law.
- **A dated reason to ask about proof.** The EU's post-quantum roadmap starts at the end of 2026.
- **Incidents.** Microsoft's testimony to the French Senate in June 2025, and the International Criminal Court's move after US sanctions on its prosecutor. Press reports that Microsoft suspended the prosecutor's email account are denied by Microsoft.
- **A new trust service.** Qualified electronic archiving under eIDAS has had its implementing rules since late 2025, so public bodies now have a legal category for what this design does. No list of qualified providers was found.
- **Beyond Europe.** Canada's federal government is preparing a sovereign cloud procurement that prefers Canadian-controlled providers.

**Evidence that it is hard.**

- **US providers are answering.** Amazon opened a separate European region in Brandenburg on 2026-01-15, with a German parent company, EU-resident staff and a planned investment of more than €7.8 billion ([InfoQ, January 2026](https://www.infoq.com/news/2026/01/aws-european-sovereign-cloud)). Critics say US ownership leaves the CLOUD Act question open; Amazon disputes that. One of the four winners of the Commission's tender uses a joint venture with Google.
- **Procurement.** Nextcloud itself says sales cycles run for months and public-sector procurement can take years.
- **Assurance.** Public buyers ask for certifications and assessed sovereignty levels. This design has none (C-083).
- **Preservation networks have failed on money.** The Digital Preservation Network wound down in 2018 with deposits from only 27 of 62 members ([Scholarly Kitchen, 2018-12-13](https://scholarlykitchen.sspnet.org/2018/12/13/digital-preservation-network-disband/)). MetaArchive closed on 2025-03-31 after more than 20 years ([MetaArchive across its life cycle](https://vtechworks.lib.vt.edu/items/d57ae9f5-733a-430d-9b44-caf970c1def5)). COPPUL's WestVault is described on its own page as ending operations on 2025-09-30 ([COPPUL](https://coppul.ca/preservation/tools/)). All three were funded by member dues (C-078). This is the reason not to compete with the organisations that remain, and a reason they may want a different model.

### The greenfield

The position taken here is that no product on the market offers file backup on cloud servers the customer controls that is post-quantum ready by design, and that this is an advantage to market. One day's search supports it, with limits that the marketing has to respect:

- **Hosted drives are moving.** Internxt states that files are encrypted with post-quantum encryption, pCloud is reported to be moving its connections, not stored files, to post-quantum encryption by January 2027, NordLocker has rebuilt its platform so that post-quantum algorithms can be added later, and Proton's post-quantum encryption shipped in its mail product in May 2026 with no claim found for stored files in its drive ([vendor comparison, 2026](https://shieldfive.com/resources/post-quantum-cloud-storage), [Cloudwards, 2026](https://www.cloudwards.net/best-encrypted-cloud-storage/), [The Quantum Insider, 2026-07-10](https://thequantuminsider.com/2026/07/10/nordlocker-rebuilds-its-encrypted-cloud-storage-from-the-ground-up/)). All of these are services run by the vendor on the vendor's servers.
- **Self-operated tools were not found to claim it.** A search for post-quantum signatures or stated quantum-safe design in self-hosted backup and sync software (restic, Borg, Syncthing, Seafile, ownCloud, OpenCloud) returned nothing. No statement was found for Nextcloud or Tresorit either. Nothing found is not the same as nothing there: these projects' own documentation was not read.
- **Transport is becoming free.** Any tool that runs over OpenSSH 10 gets hybrid post-quantum key exchange without doing anything. That part of the claim will not stay distinctive. What others do not have is post-quantum signatures over what is held, proof of date that is renewed before an algorithm is retired, and sealing of restricted files to post-quantum recipients at the source.
- **Sync is in scope and gets its post-quantum protection from the transport.** Sync is part of the product and is built in the archive layer with `rsync` over OpenSSH (C-085, C-087). In transit it has the hybrid key exchange of OpenSSH 10, which any tool over OpenSSH 10 also has. What is distinctive is what happens next: the working set becomes a deposit with post-quantum signatures and renewable proof of date. The marketing has to say it that way (C-084).
- **A rented VPS is supported, with less underneath it.** VPS nodes are supported (C-086). A VPS usually offers neither a hardware TPM nor control of the filesystem beneath it, so the design's storage guarantees are weaker there. The post-quantum signatures, the sealed lists and the audit against peers do not depend on either, which is why the claim still holds on a VPS. `doctor` and the audit report say what is missing (U-121).

**Market size.** No source measures this segment. The Gartner figure is the nearest published number and is far too broad to use as a market size.

**Difficulty to sell:** high. **Evidence of paying clients for this network:** none. **Conversations with buyers in this market:** none. The first thing to learn is whether a body that has just migrated its collaboration suite recognises the gap described above.

## Key Competitors

![Illustration: Key Competitors](./assets/archivesnetworkxyz/13-key-competitors.svg)

Prices are list prices or third-party summaries found on 2026-12-11 and differ in what they include.

### What this market buys today

| Alternative | Model | Price found | Where ArchivesNetworkXYZ differs |
|---|---|---|---|
| "Sovereign" regions of US cloud providers | A separate region or legal entity in Europe, operated by local staff. Amazon's opened in January 2026 | Not researched | The depositor, not the provider, decides who operates each copy. Nothing depends on the provider's corporate structure, and leaving needs no conversion |
| European cloud object storage (OVHcloud, Scaleway, IONOS, STACKIT, Hetzner and others) | Capacity priced per unit, usually one provider | Scaleway multi-zone about €0.0146 per GB a month, which is about €175 per TB a year ([Scaleway](https://www.scaleway.com/en/pricing/storage/)); OVHcloud from $0.0095 per GB a month, about $114 per TB a year ([OVHcloud](https://ca.ovh.com/public-cloud/storage/object-storage/)); comparison sites list IONOS and Hetzner lower. STACKIT: not found | These are places to run nodes, not rivals. The network adds proof, audit across providers, evidence and exit on top of capacity bought from them at cost (C-080) |
| Open-source collaboration suites (Nextcloud, openDesk) | Files, sharing, editing and communication, self-hosted or hosted by a partner | Nextcloud about €71 to €205 per user a year at 100 users ([Nextcloud pricing](https://nextcloud.com/pricing/)). openDesk: not found | Complements. A suite is where people work; the network is where the record and the backup are kept and proved. A suite's export is a deposit |
| End-to-end encrypted drives (Proton Drive, Internxt and similar) | A hosted drive the provider cannot read. Some now state post-quantum encryption | Proton Drive Professional about $7.99 per user a month with 1 TB ([Proton](https://proton.me/business/drive/pricing)). Internxt: not researched | One provider in one jurisdiction, readable only with the product. The network gives a public body its own operators, plain files, proof of what it holds and post-quantum signatures over that proof |
| Self-hosted backup and sync tools (restic, Borg, Syncthing and similar) | Free software the customer runs on its own servers | Free | No stated post-quantum design was found. They copy or synchronise bytes and do not prove what was deposited, by whom and when |
| Electronic archiving trust services under eIDAS | An audited provider keeps documents with legal assurance of integrity and origin | Not found; no list of qualified providers found | The same kind of evidence in an open format the depositor can verify and take away. A provider of such a service could run the network. The network holds no qualified status (C-083) |
| Backup software to a second site | Copies of bytes or of a suite's whole installation | Not researched | Proof of what was deposited and when, per-file restore without the original software, and operators that cannot delete |

No alternative was found that the customer can run on its own or rented servers and that states post-quantum protection as part of its design, and none at all that offers post-quantum signatures over its holdings. Some hosted drives now state post-quantum encryption of files or connections ([The greenfield](#the-greenfield)). That is the result of one day's search, not proof that nothing else exists.

### Kindred preservation organisations

These organisations are partners and possible operators, not competitors (C-079). Their prices are kept because they show what the field already charges and why a per-terabyte contest with them is not worth entering.

| Organisation | Model | Price found | Relation |
|---|---|---|---|
| Private LOCKSS networks (CLOCKSS; ADPNet and SAFE, named as destinations for former MetaArchive members) | Peer nodes at member institutions run the same software, poll each other on whole archival units, and repair a damaged copy from a peer that agreed before ([protocol](https://documents.clockss.org/index.php/LOCKSS:_Polling_and_Repair_Protocol)) | CLOCKSS: publisher fees from $265 a year by revenue band; library fees by materials budget ([CLOCKSS](https://clockss.org/join-clockss/)). ADPNet and SAFE: not found | Possible operators of federated deployments. The design differs in that a custodian-signed list, not agreement among peers, decides which copy is right |
| [APTrust](https://aptrust.org/about/storage-fact-sheet/) | Consortium of depositing members; packaged deposits into replicated cloud storage | $20,000 a year including 10 TB, rising to $25,000 in July 2027 ([fee announcement, 2026-03-11](https://aptrust.org/2026/03/11/aptrust-is-updating-its-fee-schedule-for-the-first-time-in-over-a-decade/)); beyond that $420 per TB a year (High Assurance), $60 (Basic Archive), $20 (Deep Archive); announced new rates $460, $110 and $80 | A US consortium; not a route into this market |
| [Chronopolis](https://library.ucsd.edu/chronopolis/about/) | Three geographically distributed copies run by university partners, sold directly and through resellers | Between about $133 and $300 per TB a year depending on year, volume and reseller; Texas Digital Library lists $150 per TB a year ([TDL](https://www.tdl.org/duracloud/cost/)) | As APTrust |
| Artefactual, hosted Archivematica | A hosted preservation processing pipeline with replicated package storage: two copies in two geographically remote locations, in a region the client chooses | $11,440 a year for one instance; storage $832 per TB a year (1 to 14 TB), $728 (15 to 29 TB), $624 (30 TB and more) ([features sheet, March 2026](https://www.artefactual.com/archivematica-hosting), read at the source) | A complement: a pipeline produces packages, and a deployment could be where they are kept. A possible operator or reseller |
| Preservica, Libnova, Arkivum | Hosted preservation platforms with processing and access | Preservica Professional Edition £13,980 a year including 1 TB ([UK G-Cloud price document, 2026](https://assets.applytosupply.digitalmarketplace.service.gov.uk/g-cloud-15/documents/583399/255400856602027-pricing-document-2026-01-29-1144.pdf)). Libnova, Arkivum: not found | Commercial platforms that sell to archives inside governments. They compete for the records manager's budget and offer access, which this design does not |

## Revenue Streams

![Illustration: Revenue Streams](./assets/archivesnetworkxyz/14-revenue-streams.svg)

Not decided. The design does not cover money. C-079 and C-080 rule out one model: selling capacity at a margin. The software stays open source under FileSquid's MIT licence in every option.

- **Support subscription per deployment (recommended to test first).** A yearly fee for supported releases, security fixes, the deployment kit, conformance results and help with audits, priced per deployment or per node and not per terabyte. This is how the open-source suites these buyers already use are paid for, so procurement has a pattern for it. No price is proposed. The only anchor found is what such a body pays for its suite: tens of thousands to low hundreds of thousands of euros a year per thousand users.
- **Operated service through partners.** A public IT provider, a European cloud provider or a preservation organisation operates deployments for its customers and pays a share or a support fee. The partner brings the certifications, the contract vehicle and the customer; the project brings the software and the assurance.
- **Funded development.** Public funders of open digital infrastructure pay for the build. Germany's Sovereign Tech Agency and the Digital Commons EDIC, established in October 2025 with a pilot European fund among its first projects, are the bodies of this kind found ([European Commission](https://digital-strategy.ec.europa.eu/en/news/digital-commons-edic-launches-advance-europes-technological-sovereignty), [Open Future, 2026](https://openfuture.eu/note/digital-commons-edic-announces-leadership-and-initial-projects/)). NLnet's NGI Zero Commons Fund closed its last call on 2026-06-01 ([NLnet](https://www.nlnet.nl/commonsfund)). Eligibility of a supplier outside the EU was not checked. Grants build software; they do not prove that anyone will pay to run it.
- **Deployment and assurance work.** Paid help to stand up a deployment, rehearse a restore and an exit, and prepare the evidence a conformity assessment asks for. This is services income, and it does not scale.

## Sales Channels

![Illustration: Sales Channels](./assets/archivesnetworkxyz/15-sales-channels.svg)

- **Public IT service providers** that already run open-source suites for governments. They own the customer relationship and the contract vehicle, and they are asked the backup and records question first. This is the first channel to test.
- **Suite vendors and their integrators,** as a recommended place of record beneath the suite. The risk is that a vendor builds its own.
- **European cloud providers** holding sovereign-cloud contracts, as hosts that offer a deployment as a service on their capacity.
- **Kindred preservation organisations,** as operators of deployments for public bodies in their region. They have trust, staff who understand preservation, and a funding model under strain.
- **International organisations, courts and NGOs,** approached directly. Fewer buyers, shorter chains of decision, and a concrete reason to act.
- **A first depositor,** whose yearly restore and exit rehearsal becomes the public reference.

## Cost Structure

![Illustration: Cost Structure](./assets/archivesnetworkxyz/16-cost-structure.svg)

The design fixes these drivers:

| Driver | What the design implies |
|---|---|
| Storage | One copy of everything per node, three in the reference deployment, and one more where the deployment keeps an offline copy (C-088). Mirrored or parity pools on each node add to raw capacity. Under C-080 the depositor or operator pays for it directly |
| Small files | One object per file means roughly ten filesystem entries per file. Each pool SHOULD keep metadata and small blocks on solid-state devices |
| Duplicate content | Identical files in two places are stored twice. The design accepts this and asks for it to be revisited if measured waste is high. Office file shares hold more duplicates than digitised collections do |
| Network | Outbound transfer for replication and for the first load |
| People | Custodians' daily signing, administrators, yearly rebuild, restore and exit rehearsals |
| Assurance | The independent cryptographic review, and whatever certification or assessment the first buyers require. Not priced |
| Selling | Long public procurement cycles, tender responses, and possibly a legal entity in the buyer's jurisdiction |
| One-off | Building the archive layer, hardware tokens or signing machines |

**An indicative hosting figure.** One rented storage server with eight 22 TB disks is listed at €204 a month excluding VAT ([Hetzner SX135](https://www.hetzner.com/dedicated-rootserver/sx135)). Eight disks with two for parity give about 132 TB before filesystem overhead. Three such servers cost about €7,344 a year:

| Data held | Hosting cost per TB a year, three nodes |
|---|---|
| 50 TB | about €147 |
| 132 TB (full) | about €56 |

This is hosting only. It leaves out people, the offline copy, timestamp services, the certificate authority, monitoring and VAT, and it uses one provider where the reference deployment uses three different ones. It shows that three verified copies can be hosted for about what one copy costs in European object storage, and that the cost per terabyte depends almost entirely on how full the nodes are. Storage is a commodity either way. The costs that decide whether this is a business are people, assurance and selling, and no figure was gathered for any of them.

## Key Resources & Partnerships

![Illustration: Key Resources & Partnerships](./assets/archivesnetworkxyz/17-key-resources-partnerships.svg)

- **Software:** the `filesquid-ocfl` engine and library layout (built for local filesystems) and the archive layer (not built).
- **Operators:** at least one partner able to run nodes in the first depositor's chosen jurisdictions, with different providers and power grids where possible.
- **People:** per library, two custodians named by the depositor; per depositor, three recovery custodians; and per deployment, node administrators, and a named person who can declare an incident.
- **Outside services:** two RFC 3161 timestamp authorities per deployment, qualified under eIDAS where the depositor needs that.
- **Review:** an independent review of the `crypto` module, the wire protocol and the signing procedure, required by the acceptance list.
- **Legal:** advice on which operators fall under which foreign laws, on data protection and on the deposit agreement, before the first depositor is enrolled.
- **Standing in the market:** a supplier that public buyers can contract with. Where that entity sits and where the code is hosted are open questions.

## Key Metrics

![Illustration: Key Metrics](./assets/archivesnetworkxyz/18-key-metrics.svg)

Market, in the order they can be reached:

- Ten conversations with bodies in segments 1 and 2 about where their record and backup live after migration, and how many of them name it as an unsolved problem.
- One public IT provider or preservation organisation willing to operate a pilot deployment.
- One depositor with data in a pilot deployment, in jurisdictions it chose.
- Once a year, per deployment: the depositor takes a complete copy without the operator's help and verifies it on a machine with no network (U-117).
- The number of operators that have built a node from the deployment kit without help from its authors (U-118).

From the design's acceptance list and proposed targets:

- A three-node test network, the reference deployment, ingests, replicates, audits and restores a 1 TB deposit and a deposit of one million files.
- No confirmed deposit is ever lost. Power cut during upload, packaging and publication loses nothing and publishes nothing invalid.
- A single node is rebuilt from empty within fourteen days for 50 TB (*proposed*), from a peer and, in a deployment that keeps one, separately from the offline copy.
- Every object is fully re-validated within 90 days (*proposed*); every pool is scrubbed monthly.
- Objects not yet covered by a sealed list, and lists older than a set age without a renewal: reported, with a target of none outstanding beyond the custodians' agreed signing interval.
- A restricted deposit containing one unsealed file is refused, every time.
- Once a year: one node rebuilt from empty, one collection restored to its depositor and compared with the depositor's own hash lists, and each depositor's two-of-three key rebuild rehearsed.
- Each release publishes its conformance results against the OCFL fixtures and at least two community validators.

## Open Questions

![Illustration: Open Questions](./assets/archivesnetworkxyz/19-open-questions.svg)

Market:

1. Which segment is tested first? This vision proposes public bodies that are migrating to an open-source suite, reached through the IT providers that run those suites.
2. Does the lack of an access layer hold? A buyer who hears "sovereign data hosting" may expect to browse and share. Either the network is sold strictly as the place of record beneath a suite (C-082), or a read path is added, for example FileSquid's Drive and `filesquid-server` over a deployment's libraries. The second is a large change to the product.
3. Who sells, and from where? A buyer scoring suppliers on sovereignty will ask where the supplier is established and who controls it. Is there to be a legal entity in the EU, a partner that contracts in its own name, or both?
4. Is Canada a first market alongside Europe, given its federal sovereign cloud procurement?
5. Which revenue option is tested first, and is C-080 accepted as written?
6. Which kindred organisations are approached as operators, and on what terms?
7. The repository is hosted on GitHub, which a US company owns. Is a mirror or a move to a European forge needed before the first sovereignty buyer looks?
8. Is conformity with qualified electronic archiving under eIDAS a goal for a deployment? It would shape the evidence formats and require a comparison with CEN/TS 18170.
9. Sync details, to be settled in the Release 0.2.0 specification (C-087, C-089, [Sync in outline](#sync-in-outline)): Does a device reach a node through the WireGuard and Rosenpass tunnel with a certificate that lasts hours, as a source does, or is that too heavy for a laptop that sleeps and roams? The first platforms are Linux and macOS, then Windows through its Linux subsystem (C-098). What must each have installed, given that macOS may not ship OpenSSH 10 and ships an old or substitute `rsync`? How often does a working set become a deposit? Does the desktop application drive `fsquid sync`, and what happens to its Automerge sync?

Design:

10. One library per collection: is that a rule of the network only, or of FileSquid everywhere?
11. Decided on 2026-12-11 ([ADR 042](./architecture/042-aggregate-objects-and-parent-links.md) Decision 2): the vocabulary of aggregate types is open, so series, sub-series and album need no decision to join it, and an aggregate of any such type may be a parent. `deposit` and `holdings` are reserved to the tool.
12. Do alarms go to Alertmanager through a hook, or to FileSquid's own journal and monitor?
13. Custodians sign with SLH-DSA, and the only token found in beta offers ML-DSA. Stay with SLH-DSA on offline machines (C-075), or let custodians sign with ML-DSA so that tokens can be used?
14. Does Rosenpass stay in the stack given that no independent audit was found (C-077)?
15. Should restricted collections also seal file names? Is RFC 4998 implemented, or are chained renewal timestamps enough?
16. Do the proposed size limits (C-064) suit government file shares, and is duplicate content still acceptable there?

## Research still owed

![Illustration: Research still owed](./assets/archivesnetworkxyz/20-research-still-owed.svg)

- Buyer conversations. Nothing in this position has been put to a buyer.
- The primary texts, read at the source: the Cloud Sovereignty Framework's criteria, the Cloud and AI Development Act proposal and its state in Council and Parliament, Implementing Regulation (EU) 2025/2532 and CEN/TS 18170:2025.
- Which providers hold qualified electronic archiving status, and what they charge.
- Prices for openDesk, STACKIT object storage and the US providers' European sovereign regions.
- What NIS2 and national cloud security schemes (C5, SecNumCloud, the EU cloud certification scheme) would require of an operator.
- National public records laws in the first target states: where records may be held and by whom.
- Whether a supplier outside the EU can receive funding from the Sovereign Tech Agency or the Digital Commons EDIC.
- The status of Canada's sovereign cloud request for proposals.
- Which European VPS providers offer a virtual TPM, disk encryption the customer controls, or a filesystem with checksums (U-121).
- Which OpenSSH versions current macOS, Windows and Linux desktop releases ship, and whether they negotiate `mlkem768x25519-sha256`; and which `rsync` each ships, if any (U-120).
- Where ClamAV's signature feed and the OpenTimestamps calendar servers are operated, and whether mirrors exist (U-116).
- Whether any existing product already offers a verifiable place of record beneath Nextcloud or openDesk.
- The post-quantum status of Nextcloud, Tresorit, restic, Borg, Syncthing, Seafile, ownCloud and OpenCloud, read in their own documentation, and Internxt's claim read at the source (C-084).
- The NIST IR 8547 final text, read at the source, for the status of Ed25519 and of hybrid signatures.
- Current prices for Libnova, Arkivum, ADPNet and SAFE.
- Staff cost for operating three nodes, and prices for two timestamp authorities.
- The exact stanza type that age 1.3 writes for post-quantum recipients, checked against the deployed version.

---
© Pieter Van Garderen (2026)
