# Implementation Plan: archive (`filesquid-archive`)

The archive layer of FileSquid: deposit, holdings, replication, audit, restore, sync, cryptography and hooks for archive nodes, above the generic OCFL engine and the library layout ([ADR 043](../../../../../resources/architecture/043-archive-node-and-network-deployments.md), [ADR 044](../../../../../resources/architecture/044-second-cryptographic-suite-through-openssl.md), [ADR 045](../../../../../resources/architecture/045-archive-layer-sync-with-rsync-over-openssh.md), [SRS](./srs.md)). Only `filesquid-cli` links the crate, and only in native Linux and macOS builds. Global sequence: [implementation-plan.md](../../../../../resources/implementation-plan.md), phase AN1.

Cargo commands run from `apps/filesquid/` (the product-local workspace) with `-p filesquid-archive`: `cargo test -p filesquid-archive --locked`, `cargo fmt --all`, `cargo clippy -p filesquid-archive --all-targets --locked -- -D warnings`. A row that changes how `fsquid` routes a command also runs `-p filesquid-cli`. Cucumber writes JUnit under `tests/allure-results/`; scenarios whose steps are not built yet are reported as skipped.

**Rows.** Once the second pull request of Task AN-1.0 lands, this plan will hold the module rows of Release 0.2.0 (`AR-1.1` onward), grouped under the global tasks that dispatch them, and the [`ocfl` module plan](../../ocfl/resources/plan.md) will hold rows `IO-N.1` to `IO-N.3` for global Task AN-1.1 (the engine additions). Today this plan holds only `AR-1.0`, and neither the `AR-1.1+` rows nor `IO-N.1` to `IO-N.3` exist yet (see [Rows still to be written](#rows-still-to-be-written)). Each module row will be sized for one pull request of a few hundred to about 1,500 changed lines. The row prefix is `AR-`, and the SRS prefix is `AR-S-`. The global tasks `Task AR-1.1` to `Task AR-1.5` of the implementation plan (the Arkrim distribution) are different tasks that share the prefix: a row here is always cited with this plan, and a branch for one is named `feat/ar-1.<n>-archive-<slug>`. The rows of Release 0.3.0 are not written yet; a later task adds them, and until then the SRS rows that only that release builds are cited by its global tasks in the implementation plan.

**Hours.** Every **Estimated Time** below is proposed, not confirmed by the owner.

**What every row keeps.** One file is one OCFL 1.1 object stored byte for byte as received (AR-S-021). Every grouping is an aggregate object that holds only metadata, with at most one parent, a chain that reaches a collection and a depth of at most 16 (AR-S-022, AR-S-023). A plain copy of a library validates and is readable with a JSON parser and SHA-2, with nothing needed only in a database (AR-S-024). The signed hash list, the session record and the signed receipt are stored in the same library (AR-S-025). The tool runs as short-lived processes with no daemon, no listening socket and no user interface (AR-S-005). Node count, node profile and the offline copy are settings of a deployment (AR-S-012). No function is longer than 60 lines, every loop has a cap, and every resource is closed on every path.

## Phase AN1: Crate, SRS, plan and feature files (global [Task AN-1.0](../../../../../resources/implementation-plan.md#task-an-1.0))

- [ ] **Task AR-1.0: Crate skeleton, SRS, plan and feature files**
  - **Status:** In progress, in two pull requests ([Walkthrough](../../../../../resources/tasks/Task-AN-1.0-Walkthrough.md)). The first adds the crate, the SRS, the command group and the gate; the second adds the rows of this plan and the remaining feature files and ticks this box.
  - **Description:** Create `filesquid-archive` with its eight empty, documented modules and its command table; route the group `archive` and the short forms `deposit` and `sync` from `filesquid-cli` behind the `archive` feature, for native Linux and macOS targets only; add the workspace isolation gate and register the `AR-S-` prefix in the plan traceability check; write this plan, the crate SRS and the feature files.
  - **Estimated Time:** 14 hours (proposed, not confirmed by the owner)
  - **Dependencies:** Task FS-0.1 (the one `fsquid` binary)
  - **Related Requirements:** [AR-S-001](./srs.md), [AR-S-002](./srs.md), [AR-S-003](./srs.md), [AR-S-004](./srs.md), [AR-S-005](./srs.md), [AR-S-006](./srs.md), [AR-S-063](./srs.md), [F-068](../../../../../resources/prd.md#f-068-archive-node-and-sovereign-deployments), [SRS-F-068](../../../../../resources/srs.md#srs-f-068-archive-node-and-sovereign-deployments), [ADR 043](../../../../../resources/architecture/043-archive-node-and-network-deployments.md), [ADR 036](../../../../../resources/architecture/036-single-fsquid-cli.md)
  - **Related Tests:** [`archive_crate_F-068.feature`](../tests/features/archive_crate_F-068.feature)
  - **Agent Prompt:** The Agent Prompt of global Task AN-1.0 in the implementation plan.

## Rows still to be written

The module rows AR-1.1 onward, grouped under global Tasks AN-1.2 to AN-1.9, are added by the second pull request of Task AN-1.0. Until then every SRS row is cited by its global task in the [implementation plan](../../../../../resources/implementation-plan.md).

---
© Pieter Van Garderen (2026)
