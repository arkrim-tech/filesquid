# Implementation Plan Checklist: FileSquid

<!-- mvp-progress:start -->
![MVP progress: 93% complete](./assets/mvp-progress.svg)

**MVP progress: 93%**, about 1213 of 1307 estimated hours. 25 of 28 tasks are done and 3 more are under way. Each segment of the bar is one task below, as wide as its estimated hours in the implementation plan; an open task fills by the share of its module rows that are ticked. Below the bar, In progress lists the open tasks being worked on (global tasks with at least one module row ticked, including those whose module rows are all ticked but whose own box is still open, and tasks with an open pull request); the count of tasks under way is the number of distinct open tasks listed there. Up next lists the next five new module tasks whose listed dependencies are done or in progress. This block is redrawn with `python3 scripts/docs/update_mvp_progress.py` on a `docs/progress-<date>` branch only, after task pull requests merge, so it can be behind the ticks below; a task branch does not change it (`.agents/rules/task-workflow.md`, Derived progress parts).

**In progress**

- [Task FS-2.12](./implementation-plan.md#task-fs-2.12) Aggregate objects and parent links: 2 of 7 module rows ticked
    - [IO-1.9](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f2-bounded-discovery-of-object-roots-global-task-fs-212) Discover the object roots of a storage root without reading inside the objects
    - [API-F2.39](../apps/filesquid/crates/api/resources/plan.md#phase-f2-aggregate-objects-and-parent-links-global-task-fs-212) The derived snapshot as one current state outside OCFL versioning
    - [API-F2.37](../apps/filesquid/crates/api/resources/plan.md#phase-f2-aggregate-objects-and-parent-links-global-task-fs-212) Library commands and routes on the aggregate layout
    - [DE-1.10](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Catalog index and reconcile from file and aggregate objects
    - [UI-F2.24](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Deletion warning on the built remove control, the unsupported-layout refusal and the contract change
- [Task FS-3.1](./implementation-plan.md#task-fs-3.1) macOS desktop installer (early access): 4 of 5 module rows ticked
    - [DE-F3.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-f3-installers-and-performance-global-tasks-fs-31-fs-34-and-after-the-mvp-fs-311) macOS early-access DMG and the FileSquid overlay
- [Task FS-3.9](./implementation-plan.md#task-fs-3.9) FileSquid MVP gate (macOS desktop): 1 of 1 module rows ticked

**Up next** (the next 5 new module tasks, once their listed dependencies are done or in progress)

- No new module task is ready.

Generated 2026-12-13T18:59:44Z (RFC 3339, UTC) from the ticked boxes, the module plans and the open pull requests at that time.
<!-- generated-at: 2026-12-13T18:59:44Z -->
<!-- in-progress-prs: none -->
<!-- mvp-progress:end -->

This is a short, ordered view of [implementation-plan.md](./implementation-plan.md). Each numbered item is a global task in the order the dev team expects to finish it, and the nested items are the module tasks it dispatches, taken from each module's `resources/plan.md`. Task codes link to the full task description. A box is ticked when the matching box is ticked in the source plan.

Order follows the **Dependencies** fields and the [release sequence](./implementation-plan.md#release-sequence-assumptions-do-not-reorder) of the implementation plan; where the plan allows tasks to run in parallel, the order shown is the dev team's current dispatch order. Finished tasks come first in each release, in the order they were finished, even when one was finished ahead of a listed dependency (the first two rows of Task FS-2.4 were delivered before Tasks FS-2.1, 0.5 and FS-1.4; it was reopened on 2026-10-31 for two rows moved from Task FS-1.4); open tasks follow in dependency order. The implementation plan stays authoritative: if the two disagree, the implementation plan wins and this file is corrected.

## MVP

FileSquid MVP (early access) on the macOS desktop: phases F0 to F3, closed by gate Task FS-3.9 (25 of 28 done). PROV-O history (Task FS-2.8) and the durable journal with the Logs view and file panel tabs (Task FS-2.9) are in the MVP and do not depend on the `c2pa` module ([ADR 040](./architecture/040-prov-o-history.md)). C2PA is not in the MVP ([ADR 037](./architecture/037-c2pa-in-release-2.md)). The owner cut the MVP to what was built (owner decision 2026-12-10): Task FS-3.4 and the module rows now under Task FS-2.10 moved to Release 0.4.0, and API-F2.32 is narrowed to the create-collection route. The MVP DMG bundles libvips, and API-F2.35, API-F2.38 and DE-F3.5 were added to keep `main` and the hook healthy. API-F2.38 fixed a test only; the product gap it found is open with the owner (a Recent or journal read made right after an acknowledged change can miss that change's entry until the journal writer has written it; see the row's Status). Task FS-2.12, aggregate objects and parent links, was added to the MVP on 2026-12-11 (owner decision, [ADR 042](./architecture/042-aggregate-objects-and-parent-links.md)), so the library layout the MVP ships needs no later migration.

1. [x] [Task FS-0.0](./implementation-plan.md#task-fs-0.0) FileSquid product switch
    - [x] [API-F0.1](../apps/filesquid/crates/api/resources/plan.md#phase-f0-crate-health-route-and-transport-spike-global-task-fs-00) Health router, contract seed and transport spike S1
    - [x] [SV-F0.1](../apps/filesquid/crates/server/resources/plan.md#phase-f0-filesquid-server-host-global-task-fs-00) Mount the API router and serve the selected UI
    - [x] [DE-F0.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-api-through-the-custom-uri-scheme-global-task-fs-00) Serve `filesquid-api` through the custom URI scheme
    - [x] [UI-F0.1](../apps/filesquid/ui/resources/plan.md#phase-f0-shell-and-white-label-mechanism-global-task-fs-00) FileSquidClient and `<fs-app-shell>`
    - [x] [UI-F0.2](../apps/filesquid/ui/resources/plan.md#phase-f0-shell-and-white-label-mechanism-global-task-fs-00) White-label mechanism and completeness tests
2. [x] [Task 0.1](./implementation-plan.md#task-0.1) Portable domain contracts and terminology
    - [x] [CO-0.1](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) Opaque identifiers and terminology types
    - [x] [CO-0.2](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) File, resource, version, and recipe types
    - [x] [CO-0.3](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) Collection, virtual collection, and membership types
    - [x] [CO-0.4](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) Health status shared by hosts
3. [x] [Task 0.2](./implementation-plan.md#task-0.2) Command, job, crypto, and provenance contracts
    - [x] [CO-0.5](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) Command/query ports, operation IDs, and errors
    - [x] [CO-0.6](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) Job checkpoint protocol types
    - [x] [CO-0.7](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) Cryptographic envelope types
    - [x] [CO-0.8](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) C2PA and PROV-O record types
    - [x] [CO-0.9](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) Capability register types
    - [x] [CO-0.10](../apps/filesquid/crates/core/resources/plan.md#phase-f0-foundation-contracts-global-tasks-01-02) Isolation and rustdoc gate
4. [x] [Task 0.13](./implementation-plan.md#task-0.13) filesquid-metadata register and isolation
    - [x] [MD-0.1](../apps/filesquid/crates/metadata/resources/plan.md#phase-f0-register-global-task-013) `/terms/` register and isolation
5. [x] [Task 0.14](./implementation-plan.md#task-0.14) filesquid-metadata CLI and CSV
    - [x] [MD-0.3](../apps/filesquid/crates/metadata/resources/plan.md#phase-f0-stand-alone-cli-and-csv-global-tasks-014-016) CLI and CSV headers
6. [x] [Task FS-0.1](./implementation-plan.md#task-fs-0.1) One `fsquid` CLI
    - [x] [CLI-0.1](../apps/filesquid/crates/cli/resources/plan.md#phase-f0-one-fsquid-cli-global-task-fs-01) `fsquid` binary and command routing
7. [x] [Task 0.16](./implementation-plan.md#task-0.16) filesquid-metadata JSON sidecar
    - [x] [MD-0.5](../apps/filesquid/crates/metadata/resources/plan.md#phase-f0-stand-alone-cli-and-csv-global-tasks-014-016) JSON sidecar interchange
8. [x] [Task FS-1.1](./implementation-plan.md#task-fs-1.1) API contract, router and transports
    - [x] [API-F1.1](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Versioned contract and generated TypeScript types
    - [x] [API-F1.2](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Routes and the event channel
    - [x] [DE-F1.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-f1-desktop-transport-global-task-fs-11) Per-launch token, event channel and ranged reads
9. [x] [Task 0.3](./implementation-plan.md#task-0.3) filesquid-ocfl read, validate, and git guard
    - [x] [IO-0.1](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Storage backend trait
    - [x] [IO-0.2](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Git guard
    - [x] [IO-0.3](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) SHA-256 digest and inventory types
    - [x] [IO-0.4](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Read and browse
    - [x] [IO-0.5](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Structural validation
10. [x] [Task 0.10](./implementation-plan.md#task-0.10) Private-client library (ADR 001)
    - [x] [CL-0.1](../apps/filesquid/crates/api/resources/plan.md#phase-f1-application-layer-global-task-010-cl-04-in-global-task-011-phase-f4-cl-05-in-global-task-012-phase-i1) Confirm crate name, SRS, and graph guards
    - [x] [CL-0.2](../apps/filesquid/crates/api/resources/plan.md#phase-f1-application-layer-global-task-010-cl-04-in-global-task-011-phase-f4-cl-05-in-global-task-012-phase-i1) Library domain commands and queries
    - [x] [CL-0.3](../apps/filesquid/crates/api/resources/plan.md#phase-f1-application-layer-global-task-010-cl-04-in-global-task-011-phase-f4-cl-05-in-global-task-012-phase-i1) Replica, cache identity, and pending mutations
11. [x] [Task 0.4](./implementation-plan.md#task-0.4) filesquid-ocfl write and logical-state enumerator
    - [x] [IO-0.6](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Local write order and unpublished vN
    - [x] [IO-0.7](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Generic object payload
    - [x] [IO-0.8](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Opaque bytes; dual profile is a caller
    - [x] [IO-0.9](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Enumerate committed logical state
    - [x] [IO-0.10](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f0-read-validate-write-global-tasks-03-04) Forward-delta change model
12. [x] [Task 0.15](./implementation-plan.md#task-0.15) filesquid-metadata WASM build and OCFL-sourced extraction
    - [x] [MD-0.4](../apps/filesquid/crates/metadata/resources/plan.md#phase-f0-webassembly-build-global-task-015) WASM build and OCFL-sourced extraction
13. [x] [Task FS-1.2](./implementation-plan.md#task-fs-1.2) File operations through the API
    - [x] [IO-1.2](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f1f2-view-api-and-file-browser-global-tasks-fs-12-19-superseded) UI view API
    - [x] [API-F1.3](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) File operation routes
14. [x] [Task FS-2.1](./implementation-plan.md#task-fs-2.1) Default UI shell, host adapter, tokens and accessibility
    - [x] [UI-0.1](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Host adapter (HTTP vs custom URI scheme)
    - [x] [UI-0.2](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Official branding and light/dark tokens
    - [x] [UI-0.5](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Accessibility contracts in the shell
    - [x] [UI-F2.1a](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) States, and the navigation tree and breadcrumb elements
    - [x] [API-F1.10](../apps/filesquid/crates/api/resources/plan.md#phase-f2-host-descriptor-and-navigation-listing-for-the-default-ui-global-task-fs-21) Host descriptor route and change event
    - [x] [API-F1.11](../apps/filesquid/crates/api/resources/plan.md#phase-f2-host-descriptor-and-navigation-listing-for-the-default-ui-global-task-fs-21) Navigation listing route
    - [x] [UI-F2.1b](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Host privacy indicator and live navigation data
15. [x] [Task 0.5](./implementation-plan.md#task-0.5) Desktop catalog, jobs, and OCFL coordinator
    - [x] [DE-0.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Capability expansion (deny-by-default)
    - [x] [DE-0.2](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Per-library SQLite catalog
    - [x] [DE-0.3](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Intent → OCFL commit → receipt reconcile
    - [x] [DE-0.4](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Durable jobs and checkpoint-on-quit
    - [x] [DE-0.5](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Bounded media workers (libvips stills)
    - [x] [DE-0.6](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Stdout JSON logging
    - [x] [DE-0.8](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Native-processing library boundary (`filesquid-native`)
    - [x] [DE-0.9](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Journal every refusal in the desktop shell
16. [x] [Task FS-1.3](./implementation-plan.md#task-fs-1.3) Metadata properties and the import record through the API
    - [x] [MD-0.2](../apps/filesquid/crates/metadata/resources/plan.md#phase-f1-persist-through-ocfl-and-namespace-registry-global-task-fs-13) Commit statements through filesquid-ocfl
    - [x] [MD-0.7](../apps/filesquid/crates/metadata/resources/plan.md#phase-f1-persist-through-ocfl-and-namespace-registry-global-task-fs-13) Namespace registry and extension statements
    - [x] [MD-0.8](../apps/filesquid/crates/metadata/resources/plan.md#phase-f1-persist-through-ocfl-and-namespace-registry-global-task-fs-13) Import record
    - [x] [MD-0.10](../apps/filesquid/crates/metadata/resources/plan.md#phase-f1-persist-through-ocfl-and-namespace-registry-global-task-fs-13) Cited-version check for import commits and the `OriginalName` scrub class
    - [x] [API-F1.4](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Metadata property routes
    - [x] [API-F1.13](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Display names and download names
17. [x] [Task 1.1](./implementation-plan.md#task-1.1) Independent local library create, open, copy, and recover
    - [x] [CL-1.1](../apps/filesquid/crates/api/resources/plan.md#phases-f2-i1-and-f5-application-meaning-global-tasks-11-14-18) Local library create/open/recover commands
    - [x] [API-F1.12](../apps/filesquid/crates/api/resources/plan.md#phase-f2-library-and-repair-routes-global-task-11) Library and repair routes
    - [x] [DE-1.1](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Create, open, copy, rebuild library
    - [x] [UI-1.1](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Library create/open/recover UI
    - [x] [IO-1.1](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f2-independent-recovery-global-task-11) Ordinary-tool copy and independent recovery fixtures
    - [x] [IO-1.4](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f2-independent-recovery-global-task-11) Version-inventory repair for heads without one (W010)
    - [x] [API-F2.7](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) OCFL validation findings in health and the Monitor
    - [x] [UI-F2.14](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) OCFL validation findings in the Monitor
18. [x] [Task 0.8](./implementation-plan.md#task-0.8) Test reporting, capability register, and foundation evidence
    - [x] [UI-0.6](../apps/filesquid/ui/resources/plan.md#phase-f0-test-reporting-global-task-08) Playwright production suite and Allure
19. [x] [Task FS-2.2](./implementation-plan.md#task-fs-2.2) Drive-style browser and sidebar panels
    - [x] [UI-F2.2](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) `<fs-file-browser>`
    - [x] [UI-F2.3](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Details and Versions panels
    - [x] [UI-F2.4](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) `<fs-metadata-panel>`
20. [x] [Task FS-1.4](./implementation-plan.md#task-fs-1.4) Jobs, events and the authorisation layer
    - [x] [API-F1.6](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Job and event routes
    - [x] [API-F1.7](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Authentication and authorisation
    - [x] [DE-1.9](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Desktop wiring of the job routes and import job controls
21. [x] [Task 1.2](./implementation-plan.md#task-1.2) Safe file and folder import with durable jobs
    - [x] [DE-1.2](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) File and folder import
    - [x] [IO-1.7](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f2-streamed-single-file-stage-global-task-12) Streamed single-file stage
    - [x] [DE-1.7](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Owner-folder library index, home collections and retirement of in-app catalog roots
    - [x] [API-F2.16](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Upload review step and per-file job progress
    - [x] [API-F2.17](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Rebuild from files as a durable job
    - [x] [API-F2.18](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Library facts: name, free space and recent libraries
    - [x] [DE-1.8](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Host side of the upload review, per-file progress, rebuild job and library facts
    - [x] [UI-1.2](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Import UI with job progress
    - [x] [UI-1.3](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) First use, library facts, recent libraries and the rebuild job
22. [x] [Task FS-2.4](./implementation-plan.md#task-fs-2.4) Activity journal, process registry and Monitor dashboard (its first two rows finished early, ahead of its listed dependencies; reopened 2026-10-31 for the two rows moved from Task FS-1.4)
    - [x] [API-F2.1](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Activity journal, process registry, health and admin routes
    - [x] [UI-F2.7](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Monitor dashboard
    - [x] [UI-F2.21](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Monitor link and route by role
23. [x] [Task FS-2.5](./implementation-plan.md#task-fs-2.5) Drive-parity views, search and version restore
    - [x] [API-F2.2](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) View operation, preferences, storage use, copy, move and ZIP download
    - [x] [API-F2.3](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Search operation and operator grammar
    - [x] [API-F2.5](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Version listing, labels, restore and history size
    - [x] [API-F2.13](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Command envelopes and operation-ID idempotency on the file write routes
    - [x] [API-F2.14](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Home collections for uploads, copies and moves
    - [x] [API-F2.15](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Recently deleted filter, restore, retention and expiry settings, and retirement of "unfiled"
    - [x] [API-F2.19](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Command envelopes on the library routes
    - [x] [API-F2.21](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) View and search row facts, the Recent view and destination identifiers
    - [x] [API-F2.30](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Configurable expiry interval for Recently deleted
    - [x] [API-F2.32](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Create-collection route
    - [x] [API-F2.35](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Dependency fixes for the wasm32 build of filesquid-api
    - [x] [UI-F2.18](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Conform the built surfaces and the shell to the active v3 mockups
    - [x] [UI-F2.8](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Drive-style views, sorting, selection and preferences
    - [x] [UI-F2.9](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Global search bar and filter chips
    - [x] [UI-F2.11](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Versions panel labels, download and history size
    - [x] [UI-F2.19](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Preview top bar and zoom chip
24. [x] [Task FS-2.8](./implementation-plan.md#task-fs-2.8) PROV-O history
    - [x] [CO-0.11](../apps/filesquid/crates/core/resources/plan.md#phase-f2-prov-o-history-contracts-global-task-fs-28) PROV-O history contract types
    - [x] [IO-1.5](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f2-version-bound-files-for-prov-o-history-global-task-fs-28) Version-bound logical files in the change model
    - [x] [PV-0.1](../apps/filesquid/crates/prov/resources/plan.md#phase-f2-prov-o-history-engine-global-task-fs-28) Crate, PROV-O model and profile `filesquid-prov/1`
    - [x] [MD-0.9](../apps/filesquid/crates/metadata/resources/plan.md#phase-f2-commit-options-for-prov-o-history-global-task-fs-28) Commit options on the `ocfl` store
    - [x] [PV-0.2](../apps/filesquid/crates/prov/resources/plan.md#phase-f2-prov-o-history-engine-global-task-fs-28) `ocfl` feature: records in OCFL objects and reconstruction
    - [x] [API-F2.8](../apps/filesquid/crates/api/resources/plan.md#phase-f2-prov-o-history-global-task-fs-28) Journal and commit linkage for PROV-O history
    - [x] [DE-0.10](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Installation UUID, native journal columns, outbox events and coordinator commit linkage
    - [x] [API-F2.9](../apps/filesquid/crates/api/resources/plan.md#phase-f2-prov-o-history-global-task-fs-28) PROV-O records, history routes and backfill
    - [x] [API-F2.20](../apps/filesquid/crates/api/resources/plan.md#phase-f2-prov-o-history-global-task-fs-28) Repair consent statement names the repair's history version
25. [x] [Task FS-2.9](./implementation-plan.md#task-fs-2.9) Durable journal, Logs view and file panel tabs
    - [x] [API-F2.10](../apps/filesquid/crates/api/resources/plan.md#phase-f2-prov-o-history-global-task-fs-28) Client events, journal query filters and journal export
    - [x] [IO-1.6](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f2-engine-warnings-with-object-references-global-task-fs-29) Copy-guard warnings name the object
    - [x] [API-F2.12](../apps/filesquid/crates/api/resources/plan.md#phase-f2-prov-o-history-global-task-fs-28) Operation IDs on file-route commits
    - [x] [CLI-0.2](../apps/filesquid/crates/cli/resources/plan.md#phase-f2-journaled-commands-global-task-fs-29) Journal every `fsquid` command
    - [x] [API-F2.11](../apps/filesquid/crates/api/resources/plan.md#phase-f2-prov-o-history-global-task-fs-28) Durable journal: per-commit entries and sealing service
    - [x] [CL-1.9](../apps/filesquid/crates/api/resources/plan.md#phases-f2-i1-and-f5-application-meaning-global-tasks-11-14-18) Journal rebuild in the rebuild-from-files command
    - [x] [DE-0.11](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Host journal sealing and journal rebuild
    - [x] [UI-F2.15](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) File panel tabs: File info, Description and Provenance
    - [x] [UI-F2.16](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Logs view and journal export
26. [ ] [Task FS-2.12](./implementation-plan.md#task-fs-2.12) Aggregate objects and parent links
    - [x] [MD-0.11](../apps/filesquid/crates/metadata/resources/plan.md#phase-f2-aggregate-record-and-parent-link-global-task-fs-212) Parent link, item state and the aggregate record
    - [x] [API-F2.36](../apps/filesquid/crates/api/resources/plan.md#phase-f2-aggregate-objects-and-parent-links-global-task-fs-212) Aggregate objects, parent links and the derived snapshot in the profile
    - [ ] [IO-1.9](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f2-bounded-discovery-of-object-roots-global-task-fs-212) Discover the object roots of a storage root without reading inside the objects
    - [ ] [API-F2.39](../apps/filesquid/crates/api/resources/plan.md#phase-f2-aggregate-objects-and-parent-links-global-task-fs-212) The derived snapshot as one current state outside OCFL versioning
    - [ ] [API-F2.37](../apps/filesquid/crates/api/resources/plan.md#phase-f2-aggregate-objects-and-parent-links-global-task-fs-212) Library commands and routes on the aggregate layout
    - [ ] [DE-1.10](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Catalog index and reconcile from file and aggregate objects
    - [ ] [UI-F2.24](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Deletion warning on the built remove control, the unsupported-layout refusal and the contract change
27. [ ] [Task FS-3.1](./implementation-plan.md#task-fs-3.1) macOS desktop installer (early access)
    - [ ] [DE-F3.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-f3-installers-and-performance-global-tasks-fs-31-fs-34-and-after-the-mvp-fs-311) macOS early-access DMG and the FileSquid overlay
    - [x] [DE-F3.5](../apps/filesquid/crates/desktop/resources/plan.md#phase-f3-installers-and-performance-global-tasks-fs-31-fs-34-and-after-the-mvp-fs-311) Fix the flaky import retry test
    - [x] [DE-F3.6](../apps/filesquid/crates/desktop/resources/plan.md#phase-f3-installers-and-performance-global-tasks-fs-31-fs-34-and-after-the-mvp-fs-311) Fix the flaky event resync scenario
    - [x] [DE-F3.7](../apps/filesquid/crates/desktop/resources/plan.md#phase-f3-installers-and-performance-global-tasks-fs-31-fs-34-and-after-the-mvp-fs-311) Import tests independent of the temp volume's free space
    - [x] [API-F2.38](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Fix the flaky Recent row-facts test
28. [ ] [Task FS-3.9](./implementation-plan.md#task-fs-3.9) FileSquid MVP gate (macOS desktop)
    - [x] [UI-F3.6](../apps/filesquid/ui/resources/plan.md#phase-f3-mvp-performance-global-task-fs-34) MVP gate preparation: the UI suites pass on Linux

## ArchiveNetwork

Owner decisions 2026-12-11: the two archive network releases come directly after the MVP and before Release 0.4.0 (0 of 19 done). Hours are not estimated, and the module rows are written by Task AN-1.0.

### Archive node, Release 0.2.0 (phase AN1)

29. [ ] [Task AN-1.0](./implementation-plan.md#task-an-1.0) Archive layer crate, its SRS and plan, and feature files
    - [ ] [AR-1.0](../apps/filesquid/crates/archive/resources/plan.md#phase-an1-crate-srs-plan-and-feature-files-global-task-an-10) Crate skeleton, SRS, plan and feature files
30. [ ] [Task AN-1.1](./implementation-plan.md#task-an-1.1) Engine additions: verified copy-in, read-only open and OCFL error codes
31. [ ] [Task AN-1.2](./implementation-plan.md#task-an-1.2) Suite `fsq-arch-2026a` through OpenSSL and signed receipts
32. [ ] [Task AN-1.3](./implementation-plan.md#task-an-1.3) Register, service accounts, declared services, `doctor` and the event log
33. [ ] [Task AN-1.4](./implementation-plan.md#task-an-1.4) Deposit intake, session evidence, receipt and the reference script
    - [ ] [PV-0.3](../apps/filesquid/crates/prov/resources/plan.md#phase-an1-the-deposit-link-global-task-an-14-release-020) `deposit_id` in profile `filesquid-prov/1`
34. [ ] [Task AN-1.5](./implementation-plan.md#task-an-1.5) Open and restricted collections
35. [ ] [Task AN-1.6](./implementation-plan.md#task-an-1.6) Restore by file, deposit and collection as of a date
36. [ ] [Task AN-1.7](./implementation-plan.md#task-an-1.7) Node deployment kit for a single node
37. [ ] [Task AN-1.8](./implementation-plan.md#task-an-1.8) Specification of the `sync` module
38. [ ] [Task AN-1.9](./implementation-plan.md#task-an-1.9) Release 0.2.0 gate: one archive node

### Archive network, Release 0.3.0 (phase AN2)

39. [ ] [Task AN-2.1](./implementation-plan.md#task-an-2.1) Signed holdings lists and proof of date
40. [ ] [Task AN-2.2](./implementation-plan.md#task-an-2.2) Pull-only replication and catch-up
41. [ ] [Task AN-2.3](./implementation-plan.md#task-an-2.3) Audit, quarantine, repair and the audit report
42. [ ] [Task AN-2.4](./implementation-plan.md#task-an-2.4) Node rebuild, the offline copy, exit and change of operator
43. [ ] [Task AN-2.5](./implementation-plan.md#task-an-2.5) Removal under two signatures and the recovery rehearsal
44. [ ] [Task AN-2.6](./implementation-plan.md#task-an-2.6) VPS-profile nodes, deployment settings and the kit's three recommended settings
45. [ ] [Task AN-2.7](./implementation-plan.md#task-an-2.7) The `fsquid deposit` client
46. [ ] [Task AN-2.8](./implementation-plan.md#task-an-2.8) File syncing: `fsquid sync`
47. [ ] [Task AN-2.9](./implementation-plan.md#task-an-2.9) Release 0.3.0 gate: the archive network

## Release 0.4.0

Release 0.4.0 follows the archive network releases (owner decisions 2026-12-10 and 2026-12-11; its rows deferred from the MVP MAY also run earlier in spare capacity): the rows deferred from the MVP, then the first encrypted backup, closed by gate Task FS-4.3 (0 of 8 done). Three devices on one Drive's whitelist back up, sync with Automerge and restore. Each recovery point is kept in three separate stores of one deployment that stand in for three geographies. There are no accounts and no billing, and the builds are macOS only.

### Rows deferred from the MVP

48. [ ] [Task FS-2.10](./implementation-plan.md#task-fs-2.10) Drive rows deferred from the MVP (Release 0.4.0)
    - [ ] [API-F2.22](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Library history object and streamed ZIP download
    - [ ] [API-F2.23](../apps/filesquid/crates/api/resources/plan.md#phase-f2-prov-o-history-global-task-fs-28) A copy records its source in the provenance history
    - [ ] [API-F2.24](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Command envelopes on the metadata write routes
    - [ ] [API-F2.25](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Collection moves compare the expected revision
    - [x] [API-F2.26](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Streamed copies of any size
    - [x] [API-F2.27](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Self-scoped journal route
    - [x] [API-F2.31](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) The owner's library folder and volume names on the desktop
    - [ ] [API-F2.33](../apps/filesquid/crates/api/resources/plan.md#phase-f2-prov-o-history-global-task-fs-28) Fixity and resources in the file facts, operation IDs on errors and newest-first history
    - [ ] [API-F2.34](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Import reserve and job destination titles
    - [ ] [UI-F2.17](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Uploads and imports always target a collection or folder
    - [ ] [UI-F2.20](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Consume the row facts
    - [ ] [UI-F2.22](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Show the new API facts in the built surfaces
    - [ ] [UI-F2.23](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Preview style assertions wait for the settled value
    - [ ] [IO-1.8](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f2-streamed-single-file-stage-global-task-12) Clear the unfinished upload of a cancelled streamed copy
49. [ ] [Task FS-2.11](./implementation-plan.md#task-fs-2.11) Coverage reports in the hook (Release 0.4.0)
50. [ ] [Task FS-3.4](./implementation-plan.md#task-fs-3.4) MVP performance gate (macOS desktop)
    - [x] [UI-F3.1](../apps/filesquid/ui/resources/plan.md#phase-f3-mvp-performance-global-task-fs-34) Production-build browsing performance
    - [x] [UI-F3.4](../apps/filesquid/ui/resources/plan.md#phase-f3-mvp-performance-global-task-fs-34) Virtualised navigation tree
    - [ ] [DE-F3.2](../apps/filesquid/crates/desktop/resources/plan.md#phase-f3-installers-and-performance-global-tasks-fs-31-fs-34-and-after-the-mvp-fs-311) Packaged desktop file-browsing performance

### First encrypted backup (phase F4, first part)

51. [ ] [Task FS-4.1](./implementation-plan.md#task-fs-4.1) Ciphertext-only hosted service at `*.filesquid.tech`
    - [ ] [SV-F4.1](../apps/filesquid/crates/server/resources/plan.md#phase-f4-ciphertext-only-hosted-service-binary-global-task-fs-41) Hosted-service binary and dependency-graph gate
    - [ ] [SV-F4.2](../apps/filesquid/crates/server/resources/plan.md#phase-f4-ciphertext-only-hosted-service-binary-global-task-fs-41) `*.filesquid.tech` deployment
    - [ ] [API-F4.1](../apps/filesquid/crates/api/resources/plan.md#phase-f4-backup-and-sync-control-global-task-fs-41) Backup and sync control routes
52. [ ] [Task 0.6](./implementation-plan.md#task-0.6) Hosted mailbox isolation and operational schema
    - [ ] [BE-0.1](../apps/filesquid/crates/server/resources/plan.md#phase-f4-hosted-service-isolation-and-operational-foundation-global-task-06-be-06-in-global-task-fs-310) Isolation gate
    - [ ] [BE-0.2](../apps/filesquid/crates/server/resources/plan.md#phase-f4-hosted-service-isolation-and-operational-foundation-global-task-06-be-06-in-global-task-fs-310) Stdout JSON logs and Prometheus /metrics
    - [ ] [BE-0.3](../apps/filesquid/crates/server/resources/plan.md#phase-f4-hosted-service-isolation-and-operational-foundation-global-task-06-be-06-in-global-task-fs-310) PostgreSQL operational schema
    - [ ] [BE-0.4](../apps/filesquid/crates/server/resources/plan.md#phase-f4-hosted-service-isolation-and-operational-foundation-global-task-06-be-06-in-global-task-fs-310) Hosted-safe core path dependency
    - [ ] [BE-0.5](../apps/filesquid/crates/server/resources/plan.md#phase-f4-hosted-service-isolation-and-operational-foundation-global-task-06-be-06-in-global-task-fs-310) Versioned HTTPS command/query surface
53. [ ] [Task 5.1](./implementation-plan.md#task-5.1) Client encryption, key custody, and independent crypto vectors
    - [ ] [CO-5.1](../apps/filesquid/crates/core/resources/plan.md#phase-f4-protection-contracts-global-tasks-51-52) Key hierarchy and access-record types
    - [ ] [DE-5.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-f4-keys-sync-hosted-ocfl-global-tasks-51-52-54-de-53-in-global-task-56-phase-i5) Key custody
    - [ ] [UI-5.1](../apps/filesquid/ui/resources/plan.md#phase-f4-protection-ui-global-tasks-5153) Unlock, key recovery, and lock/logout
54. [ ] [Task 5.2](./implementation-plan.md#task-5.2) Personal sync, encrypted backup, and verified restore
    - [ ] [CO-5.2](../apps/filesquid/crates/core/resources/plan.md#phase-f4-protection-contracts-global-tasks-51-52) Sync operation, conflict, and tombstone types
    - [ ] [DE-5.2](../apps/filesquid/crates/desktop/resources/plan.md#phase-f4-keys-sync-hosted-ocfl-global-tasks-51-52-54-de-53-in-global-task-56-phase-i5) Sync and backup clients
    - [ ] [BE-5.1](../apps/filesquid/crates/server/resources/plan.md#phase-f4-accounts-sync-relay-snapshots-global-tasks-5255) Encrypted change relay and snapshot receipts
    - [ ] [UI-5.2](../apps/filesquid/ui/resources/plan.md#phase-f4-protection-ui-global-tasks-5153) Sync and backup status UI
    - [ ] [IO-5.1](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f4-s3-compatible-ciphertext-backend-global-task-52) S3-compatible backend with CAS on inventory heads
55. [ ] [Task FS-4.3](./implementation-plan.md#task-fs-4.3) Release 0.4.0 gate: first backup (three devices back up, sync and restore)

## Release 0.5.0

Release 0.5.0 follows Release 0.4.0 and MUST NOT start while Task FS-4.3 is open (owner decision 2026-12-10, replacing that of 2026-10-29): the Ubuntu (GNOME) and Windows Tauri desktop releases, with libvips bundled in their installers as in the MVP DMG (0 of 1 done). It does not wait on Task FS-4.2. All builds stay unsigned, with no updater.

56. [ ] [Task FS-3.11](./implementation-plan.md#task-fs-3.11) Ubuntu (GNOME) and Windows Tauri desktop releases
    - [ ] [DE-F3.3](../apps/filesquid/crates/desktop/resources/plan.md#phase-f3-installers-and-performance-global-tasks-fs-31-fs-34-and-after-the-mvp-fs-311) Ubuntu (GNOME) and Windows installers, FileSquid overlay
    - [ ] [UI-F3.3](../apps/filesquid/ui/resources/plan.md#phase-f3r-linux-media-playback-global-task-fs-311-after-the-mvp) MediaSource video player for WebKitGTK
    - [ ] [DE-F3.4](../apps/filesquid/crates/desktop/resources/plan.md#phase-f3-installers-and-performance-global-tasks-fs-31-fs-34-and-after-the-mvp-fs-311) Per-attempt staging area for imports
    - [ ] [UI-F3.5](../apps/filesquid/ui/resources/plan.md#phase-f3r-operating-system-wording-global-task-fs-311-after-the-mvp) About and footer text name the operating system the app runs on

## Release 0.6.0

Release 0.6.0 follows Release 0.5.0 (owner decision 2026-12-10) and is closed by gate Task FS-4.2 (0 of 5 done): the browser commit protocol, accounts and billing, hosted preservation with recovery points in at least three geographies, and the readiness close. Encrypted backup and sync is the primary product. The Drive UI is a feature that enables that backup, and OCFL stays behind the Drive. The rest of phase F3R waits until Task FS-4.2 is checked.

### Encrypted backup and sync (phase F4, the rest)

57. [ ] [Task 0.11](./implementation-plan.md#task-0.11) Browser-to-canonical commit protocol
    - [ ] [CL-0.4](../apps/filesquid/crates/api/resources/plan.md#phase-f1-application-layer-global-task-010-cl-04-in-global-task-011-phase-f4-cl-05-in-global-task-012-phase-i1) Browser-to-canonical commit types
58. [ ] [Task 5.3](./implementation-plan.md#task-5.3) Accounts, entitlements, and scoped job billing (F-032)
    - [ ] [BE-5.2](../apps/filesquid/crates/server/resources/plan.md#phase-f4-accounts-sync-relay-snapshots-global-tasks-5255) Accounts, entitlements, membership, and cancellation
    - [ ] [UI-5.3](../apps/filesquid/ui/resources/plan.md#phase-f4-protection-ui-global-tasks-5153) Accounts, entitlements, and job billing
59. [ ] [Task 5.4](./implementation-plan.md#task-5.4) Hosted ciphertext OCFL preservation
    - [ ] [DE-5.4](../apps/filesquid/crates/desktop/resources/plan.md#phase-f4-keys-sync-hosted-ocfl-global-tasks-51-52-54-de-53-in-global-task-56-phase-i5) Hosted OCFL via filesquid-ocfl S3 backend
    - [ ] [BE-5.3](../apps/filesquid/crates/server/resources/plan.md#phase-f4-accounts-sync-relay-snapshots-global-tasks-5255) Hosted object-store receipts (no OCFL writer)
60. [ ] [Task 5.5](./implementation-plan.md#task-5.5) Hosted-protection readiness close (C-2)
    - [ ] [BE-5.5](../apps/filesquid/crates/server/resources/plan.md#phase-f4-accounts-sync-relay-snapshots-global-tasks-5255) Hosted-protection readiness operational evidence
61. [ ] [Task FS-4.2](./implementation-plan.md#task-fs-4.2) Encrypted backup and sync release gate

## Release 1.0.0

The rest of FileSquid Release 1.0.0 follows Task FS-4.2 and waits while that gate is open: server host, accounts and sharing, signing, the published `ocfl` and `metadata` crates and the `@filesquid/ui` package (phase F3R), closed by gate Task FS-3.5 and followed by the ImageSquid extraction in Task FS-3.8 (0 of 13 done). Ubuntu (GNOME) and Windows Tauri desktop releases are Release 0.5.0 above and do not wait here. C2PA signing, edits, scans and crate publishing moved to phase C.

62. [ ] [Task FS-3.10](./implementation-plan.md#task-fs-3.10) Server host: HTTP binding, storage root, accounts and groups
    - [ ] [SV-F1.1](../apps/filesquid/crates/server/resources/plan.md#phase-f3r-multi-user-host-global-tasks-fs-310-and-fs-27-not-in-the-macos-desktop-mvp) HTTP and event-channel transport
    - [ ] [SV-F1.3](../apps/filesquid/crates/server/resources/plan.md#phase-f3r-multi-user-host-global-tasks-fs-310-and-fs-27-not-in-the-macos-desktop-mvp) Storage root configuration
    - [ ] [API-F1.9](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Server accounts, groups and collection permissions in the authorisation layer
    - [ ] [SV-F1.2](../apps/filesquid/crates/server/resources/plan.md#phase-f3r-multi-user-host-global-tasks-fs-310-and-fs-27-not-in-the-macos-desktop-mvp) Accounts, groups, sessions and collection permissions
    - [ ] [BE-0.6](../apps/filesquid/crates/server/resources/plan.md#phase-f4-hosted-service-isolation-and-operational-foundation-global-task-06-be-06-in-global-task-fs-310) Allure reporting and static SPA serving
63. [ ] [Task FS-1.5](./implementation-plan.md#task-fs-1.5) Distribution manifest and module switches
    - [ ] [API-F1.8](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Distribution manifest and module switches
64. [ ] [Task FS-3.7](./implementation-plan.md#task-fs-3.7) Publish `@filesquid/ui` and a versioned API contract
    - [ ] [API-F3.1](../apps/filesquid/crates/api/resources/plan.md#phase-f3r-versioned-api-contract-global-task-fs-37-after-the-mvp) Version and publish the API contract
    - [ ] [UI-F3.2](../apps/filesquid/ui/resources/plan.md#phase-f3r-package-publishing-global-task-fs-37-after-the-mvp) Publish `@filesquid/ui` as a versioned package
65. [ ] [Task FS-2.3](./implementation-plan.md#task-fs-2.3) Users, groups and sharing UI on filesquid-server
    - [ ] [UI-F2.6](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Users, groups and sharing UI
66. [ ] [Task FS-2.6](./implementation-plan.md#task-fs-2.6) Virtual exhibits through the API and the default UI
    - [ ] [API-F2.6](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Virtual exhibit operations
    - [ ] [UI-F2.13](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) Virtual exhibit view
67. [ ] [Task 8.5](./implementation-plan.md#task-8.5) Native installer signing, updater, and update recovery
    - [ ] [DE-8.5](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) Installer signing, updater, and update recovery
    - [ ] [DE-8.6](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) Native-window capability regression suite
68. [ ] [Task FS-2.7](./implementation-plan.md#task-fs-2.7) Activity stream, comments and sharing
    - [ ] [API-F2.4](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) User activity stream, per-file activity and comments
    - [ ] [SV-F1.4](../apps/filesquid/crates/server/resources/plan.md#phase-f3r-multi-user-host-global-tasks-fs-310-and-fs-27-not-in-the-macos-desktop-mvp) Shares, roles, links, ownership transfer and administrator switches
    - [ ] [UI-F2.10](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) `<fs-activity-panel>` and the activity view
    - [ ] [UI-F2.12](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) `<fs-sharing-panel>` and the shares view
    - [ ] [API-F2.28](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Server search operators, multi-user search and the home, personal and shares views
    - [ ] [API-F2.29](../apps/filesquid/crates/api/resources/plan.md#phase-f2-activity-and-health-monitoring-global-task-fs-24-and-drive-parity-operations-global-task-fs-25-api-f24-in-global-task-fs-27-after-the-mvp) Full-text search of PDF and plain text
69. [ ] [Task FS-3.3](./implementation-plan.md#task-fs-3.3) Publish module crates and CLIs
    - [ ] [IO-D.1](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f3r-publish-the-crate-and-cli-global-task-fs-33-after-the-mvp-task-104-superseded) Version the public engine API
    - [ ] [IO-D.3](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f3r-publish-the-crate-and-cli-global-task-fs-33-after-the-mvp-task-104-superseded) Publish the library crate
    - [x] [IO-D.4](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f3r-publish-the-crate-and-cli-global-task-fs-33-after-the-mvp-task-104-superseded) `fsquid` OCFL commands and Linux release binary
    - [ ] [IO-D.5](../apps/filesquid/crates/ocfl/resources/plan.md#phase-f3r-publish-the-crate-and-cli-global-task-fs-33-after-the-mvp-task-104-superseded) macOS and Windows `fsquid` binaries and publication of the GitHub Release
    - [ ] [MD-F3.1](../apps/filesquid/crates/metadata/resources/plan.md#phase-f3r-publish-the-crate-global-task-fs-33-after-the-mvp) Version and publish `filesquid-metadata`
    - [ ] [PV-F3.1](../apps/filesquid/crates/prov/resources/plan.md#phase-f3r-publish-the-crate-and-its-commands-global-task-fs-33-after-the-mvp) Version and publish `filesquid-prov`; `fsquid prov` commands
70. [ ] [Task FS-3.2](./implementation-plan.md#task-fs-3.2) Multi-user server container and documentation site
    - [ ] [SV-F3.1](../apps/filesquid/crates/server/resources/plan.md#phase-f3r-release-100-container-and-performance-global-tasks-fs-32-fs-313) Container image and Compose service
71. [ ] [Task FS-3.13](./implementation-plan.md#task-fs-3.13) Multi-user server load test
    - [ ] [SV-F3.2](../apps/filesquid/crates/server/resources/plan.md#phase-f3r-release-100-container-and-performance-global-tasks-fs-32-fs-313) Multi-user load test
72. [ ] [Task FS-3.6](./implementation-plan.md#task-fs-3.6) Optional OTLP export and reference observability profile
    - [ ] [SV-F3.3](../apps/filesquid/crates/server/resources/plan.md#phase-f3r-optional-otlp-export-global-task-fs-36-not-in-the-macos-desktop-mvp) Store-and-forward OTLP export and reference observability profile
73. [ ] [Task FS-3.5](./implementation-plan.md#task-fs-3.5) FileSquid Release 1.0.0 gate
74. [ ] [Task FS-3.8](./implementation-plan.md#task-fs-3.8) Extract ImageSquid to its own repository

## Later

Content Credentials, the encrypted browser host, ImageSquid, Arkrim and later work, in this checklist's dispatch order (0 of 47 done). Encrypted backup and sync is in the Release 0.4.0 and Release 0.6.0 sections, after the MVP. Phase A and phase L wait on the owner's order decision in Task 9.0.


### Content Credentials, Release 1.1.0 (phase C)

C2PA moved out of the MVP and Release 1.0.0 ([ADR 037](./architecture/037-c2pa-in-release-2.md)). CP-0.1, CP-0.2 and CP-0.3 were finished before or alongside the move.

75. [ ] [Task 0.17](./implementation-plan.md#task-0.17) filesquid-c2pa read and validate
    - [x] [CP-0.1](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-read-and-validate-global-task-017) Scaffold, isolation, crypto backend and oracle harness
    - [x] [CP-0.2](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-read-and-validate-global-task-017) JUMBF and CBOR manifest store parsing
    - [x] [CP-0.3](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-read-and-validate-global-task-017) Hard bindings and JPEG/PNG handlers
    - [ ] [CP-0.4](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-read-and-validate-global-task-017) Signatures, certificate chains, timestamps and revocation
    - [ ] [CP-0.5](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-read-and-validate-global-task-017) Validation report and `fsquid` read/verify
76. [ ] [Task 0.18](./implementation-plan.md#task-0.18) filesquid-c2pa manifest builder and prepared records
    - [ ] [CP-0.6](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-manifest-building-global-task-018) Manifest builder and prepared records
77. [ ] [Task FS-3.12](./implementation-plan.md#task-fs-3.12) filesquid-c2pa signing and embedding
    - [ ] [CP-0.7](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-signing-and-embedding-global-task-fs-312) Signer interface, signing and embedding
78. [ ] [Task 2.6](./implementation-plan.md#task-2.6) filesquid-c2pa edits, formats, scans and PROV-O
    - [ ] [CP-2.1](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-edits-formats-scans-and-prov-o-global-task-26) Edits, update manifests and redaction
    - [ ] [CP-2.2](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-edits-formats-scans-and-prov-o-global-task-26) Additional format handlers
    - [ ] [CP-2.3](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-edits-formats-scans-and-prov-o-global-task-26) Collection scans and reports
    - [ ] [CP-2.4](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-edits-formats-scans-and-prov-o-global-task-26) PROV-O projection feature
79. [ ] [Task FS-C.1](./implementation-plan.md#task-fs-c.1) Content Credentials through the API and the default UI
    - [ ] [API-F1.5](../apps/filesquid/crates/api/resources/plan.md#phase-f1-the-api-global-tasks-fs-11fs-14-after-the-mvp-api-f18-in-fs-15-api-f19-in-fs-310-and-api-f15-in-fs-c1) Content Credentials routes
    - [ ] [UI-F2.5](../apps/filesquid/ui/resources/plan.md#phase-f2-default-ui-global-tasks-fs-21-fs-22-fs-24-fs-25-11-12-after-the-mvp-ui-f26-in-global-task-fs-23-ui-f210-and-ui-f212-in-global-task-fs-27-ui-f213-in-global-task-fs-26-ui-f25-in-global-task-fs-c1-phase-c) `<fs-credentials-panel>`
80. [ ] [Task FS-C.2](./implementation-plan.md#task-fs-c.2) Publish `filesquid-c2pa`
    - [ ] [CP-F3.1](../apps/filesquid/crates/c2pa/resources/plan.md#phase-c-publish-the-crate-global-task-fs-c2) Version and publish `filesquid-c2pa`
81. [ ] [Task FS-C.3](./implementation-plan.md#task-fs-c.3) Content Credentials gate

### ImageSquid capabilities, part 1 (phase I1)

82. [ ] [Task 0.12](./implementation-plan.md#task-0.12) Foundation feasibility spikes (recorder, publisher, recipe/color)
    - [ ] [DE-0.7](../apps/filesquid/crates/desktop/resources/plan.md#phase-f0-catalog-jobs-ocfl-coordinator-global-task-05) Recorder, publisher, and recipe/color feasibility
    - [ ] [CL-0.5](../apps/filesquid/crates/api/resources/plan.md#phase-f1-application-layer-global-task-010-cl-04-in-global-task-011-phase-f4-cl-05-in-global-task-012-phase-i1) Recipe and color contracts (feasibility)
83. [ ] [Task 1.3](./implementation-plan.md#task-1.3) Paged catalog queries and derivative handles for gallery views
    - [ ] [DE-1.3](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Paged catalog queries and derivative handles
84. [ ] [Task 1.4](./implementation-plan.md#task-1.4) Organize commands: albums, favorites, search, activity, and deletion
    - [ ] [CL-1.4](../apps/filesquid/crates/api/resources/plan.md#phases-f2-i1-and-f5-application-meaning-global-tasks-11-14-18) Organize, search, and hide/delete semantics
    - [ ] [DE-1.4](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Organize commands (albums, favorites, hide/delete, search)
    - [ ] [UI-I1.1](../apps/filesquid/ui/resources/plan.md#phases-i1i7-media-capabilities-in-the-default-ui-global-tasks-14-23-31-41-61-75) Default-UI previews, selection forms and media-kind filters
85. [ ] [Task 1.5](./implementation-plan.md#task-1.5) Export, metadata extract, C2PA import records, and local OCFL recover
    - [ ] [DE-1.5](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Export, metadata extract, C2PA init, local OCFL recover

### Encrypted browser host (phase F5)

86. [ ] [Task FS-5.1](./implementation-plan.md#task-fs-5.1) WASM API host in the browser
    - [ ] [API-F5.1](../apps/filesquid/crates/api/resources/plan.md#phase-f5-browser-host-global-task-fs-51) WASM build of the API for the browser host
    - [ ] [UI-F5.1](../apps/filesquid/ui/resources/plan.md#phase-f5-browser-host-global-tasks-fs-51-16-18) Browser-host bootstrap and adapter
87. [ ] [Task 1.6](./implementation-plan.md#task-1.6) Browser uploaded-content workspace, setup, consent, and exit
    - [ ] [UI-1.6](../apps/filesquid/ui/resources/plan.md#phase-f5-browser-host-global-tasks-fs-51-16-18) Browser workspace, mobile-web layout, consent, setup
    - [ ] [DE-1.6](../apps/filesquid/crates/desktop/resources/plan.md#phases-f2-i1-and-f5-library-import-gallery-organize-and-setup-global-tasks-1116) Setup, diagnostics, and redacted logs
88. [ ] [Task 1.8](./implementation-plan.md#task-1.8) Minimum browser auth, uploaded-ciphertext keys, replica bootstrap, and mutation publication
    - [ ] [BE-1.1](../apps/filesquid/crates/server/resources/plan.md#phase-f5-browser-upload-mailbox-global-task-18) Ciphertext object sessions for browser uploads
    - [ ] [BE-1.2](../apps/filesquid/crates/server/resources/plan.md#phase-f5-browser-upload-mailbox-global-task-18) Minimum account/device auth for browser uploads
    - [ ] [CL-1.6](../apps/filesquid/crates/api/resources/plan.md#phases-f2-i1-and-f5-application-meaning-global-tasks-11-14-18) Browser replica queries (WASM)
    - [ ] [CL-1.8](../apps/filesquid/crates/api/resources/plan.md#phases-f2-i1-and-f5-application-meaning-global-tasks-11-14-18) Mutation publication as pending proposals
    - [ ] [UI-1.8](../apps/filesquid/ui/resources/plan.md#phase-f5-browser-host-global-tasks-fs-51-16-18) Minimum uploaded-ciphertext unlock and desktop-off path

### ImageSquid capabilities, part 2 (phases I1 to I7)

89. [ ] [Task 1.7](./implementation-plan.md#task-1.7) MVP capability verification gate
90. [ ] [Task 2.1](./implementation-plan.md#task-2.1) Multiple libraries, watched folders, and complete organize/export
    - [ ] [DE-2.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-i2-archive-and-migration-global-tasks-2125) Multiple libraries, watched folders, relocation
    - [ ] [UI-2.1](../apps/filesquid/ui/resources/plan.md#phase-i2-multiple-libraries-global-task-21) Multiple libraries and complete organize/export
91. [ ] [Task 2.2](./implementation-plan.md#task-2.2) Saved-query evaluation, bursts, metadata write, and C2PA scans
    - [ ] [DE-2.2](../apps/filesquid/crates/desktop/resources/plan.md#phase-i2-archive-and-migration-global-tasks-2125) Saved-query evaluation, bursts, metadata write, C2PA scans
92. [ ] [Task 2.3](./implementation-plan.md#task-2.3) Migration engine and file/export routes (M-A)
    - [ ] [DE-2.3](../apps/filesquid/crates/desktop/resources/plan.md#phase-i2-archive-and-migration-global-tasks-2125) Migration engine (M-A file/export)
    - [ ] [UI-I2.1](../apps/filesquid/ui/resources/plan.md#phases-i1i7-media-capabilities-in-the-default-ui-global-tasks-14-23-31-41-61-75) Default-UI import routes with preservation matrix
93. [ ] [Task 2.4](./implementation-plan.md#task-2.4) Source-aware web clipping and HTTP evidence (F-041)
    - [ ] [DE-2.4](../apps/filesquid/crates/desktop/resources/plan.md#phase-i2-archive-and-migration-global-tasks-2125) HTTP recorder and encrypted evidence
94. [ ] [Task 2.5](./implementation-plan.md#task-2.5) M-B native Apple acquisition (PhotoKit)
    - [ ] [DE-2.5](../apps/filesquid/crates/desktop/resources/plan.md#phase-i2-archive-and-migration-global-tasks-2125) M-B PhotoKit acquisition
95. [ ] [Task 3.1](./implementation-plan.md#task-3.1) Recipe documents and render workers (composition, tone, detail, RAW)
    - [ ] [CL-3.1](../apps/filesquid/crates/api/resources/plan.md#phases-i3-i4-and-l-later-meaning-slices-global-tasks-31-41-92) Recipe documents for the studio
    - [ ] [DE-3.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-i3-editing-workers-global-task-31) Recipe render worker (composition, tone, detail, RAW)
    - [ ] [UI-I3.1](../apps/filesquid/ui/resources/plan.md#phases-i1i7-media-capabilities-in-the-default-ui-global-tasks-14-23-31-41-61-75) Default-UI recipe indicator, version revert and RAW pairs
96. [ ] [Task 4.1](./implementation-plan.md#task-4.1) People, pets, places, trips, and semantic search indexes
    - [ ] [CL-4.1](../apps/filesquid/crates/api/resources/plan.md#phases-i3-i4-and-l-later-meaning-slices-global-tasks-31-41-92) Identity and discovery corrections
    - [ ] [DE-4.1](../apps/filesquid/crates/desktop/resources/plan.md#phase-i4-discovery-and-byo-ai-global-tasks-41-42) Local indexes (people, OCR, places)
    - [ ] [UI-I4.1](../apps/filesquid/ui/resources/plan.md#phases-i1i7-media-capabilities-in-the-default-ui-global-tasks-14-23-31-41-61-75) Default-UI identities, content search and location
97. [ ] [Task 4.2](./implementation-plan.md#task-4.2) BYO AI connections and per-task model choice
    - [ ] [DE-4.2](../apps/filesquid/crates/desktop/resources/plan.md#phase-i4-discovery-and-byo-ai-global-tasks-41-42) BYO model connections
98. [ ] [Task 5.6](./implementation-plan.md#task-5.6) Collaboration qualify (shared albums and family)
    - [ ] [DE-5.3](../apps/filesquid/crates/desktop/resources/plan.md#phase-f4-keys-sync-hosted-ocfl-global-tasks-51-52-54-de-53-in-global-task-56-phase-i5) Shared library key envelopes
99. [ ] [Task 6.1](./implementation-plan.md#task-6.1) Memory, slideshow, print, and project rendering
    - [ ] [DE-6.1](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) Memories and print/slideshow render
    - [ ] [UI-I5.1](../apps/filesquid/ui/resources/plan.md#phases-i1i7-media-capabilities-in-the-default-ui-global-tasks-14-23-31-41-61-75) Default-UI rendered memories and print or PDF
100. [ ] [Task 7.1](./implementation-plan.md#task-7.1) AI-assisted cleanup and styles (F-014)
    - [ ] [DE-7.1](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) AI-assisted cleanup worker (F-014)
101. [ ] [Task 7.2](./implementation-plan.md#task-7.2) Portrait, depth, Cinematic, and spatial media (F-015)
    - [ ] [DE-7.2](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) Portrait, depth, Cinematic, spatial workers (F-015)
102. [ ] [Task 7.3](./implementation-plan.md#task-7.3) Remaining Live Photo, burst, and motion workflows (F-016)
    - [ ] [DE-7.3](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) Remaining Live Photo and motion workers (F-016)
103. [ ] [Task 7.4](./implementation-plan.md#task-7.4) Video and audio editing (F-017)
    - [ ] [DE-7.4](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) LGPL FFmpeg video/audio worker (F-017)
104. [ ] [Task 7.5](./implementation-plan.md#task-7.5) Markup flattening and companion annotation (F-018 / F-036)
    - [ ] [DE-7.5](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) Markup flattening worker (F-018)
    - [ ] [UI-I6.1](../apps/filesquid/ui/resources/plan.md#phases-i1i7-media-capabilities-in-the-default-ui-global-tasks-14-23-31-41-61-75) Default-UI advanced media: AI marks, fallback previews, motion pairs, video properties, annotations
105. [ ] [Task 8.1](./implementation-plan.md#task-8.1) System sharing, native camera adapters, platform matrix, and M-D audit
    - [ ] [DE-8.1](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) System sharing, remaining camera adapters, M-D
106. [ ] [Task 8.2](./implementation-plan.md#task-8.2) C-7 paid C2PA publication and watermarking
    - [ ] [DE-8.2](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) C-7 publication coordinator
    - [ ] [BE-8.1](../apps/filesquid/crates/server/resources/plan.md#phases-i7-and-v-publication-extensions-load-tests-global-tasks-82-83-101) Publication job status API
    - [ ] [CO-8.1](../apps/filesquid/crates/core/resources/plan.md#phases-i7-and-l-publication-institutional-and-extension-types-global-tasks-82-84-92-95-superseded) Publication job types (C-7)
107. [ ] [Task 8.3](./implementation-plan.md#task-8.3) Optional service extensions (F-035)
    - [ ] [BE-8.2](../apps/filesquid/crates/server/resources/plan.md#phases-i7-and-v-publication-extensions-load-tests-global-tasks-82-83-101) Optional service entitlement stubs
108. [ ] [Task 8.4](./implementation-plan.md#task-8.4) Professional Article 50 disclosure (C-024)
    - [ ] [DE-8.4](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) Professional Article 50 disclosure rendering
    - [ ] [CO-8.2](../apps/filesquid/crates/core/resources/plan.md#phases-i7-and-l-publication-institutional-and-extension-types-global-tasks-82-84-92-95-superseded) Article 50 disclosure types

### Arkrim (phase A)

109. [ ] [Task 9.0](./implementation-plan.md#task-9.0) Post-consumer order of IIIF/GLAM, ProofMode, FileSquid, and Arkrim
110. [ ] [Task AR-1.1](./implementation-plan.md#task-ar-1.1) Arkrim distribution definition and scaffold
111. [ ] [Task AR-1.2](./implementation-plan.md#task-ar-1.2) Curation jobs module
    - [ ] [API-A.1](../apps/filesquid/crates/api/resources/plan.md#phase-a-arkrim-modules-global-tasks-ar-12ar-14) Curation job module and routes
112. [ ] [Task AR-1.3](./implementation-plan.md#task-ar-1.3) Parquet projection
    - [ ] [IO-A.1](../apps/filesquid/crates/ocfl/resources/plan.md#phase-a-parquet-projection-global-task-ar-13) Optional `parquet` feature
    - [ ] [API-A.2](../apps/filesquid/crates/api/resources/plan.md#phase-a-arkrim-modules-global-tasks-ar-12ar-14) Parquet projection routes
113. [ ] [Task AR-1.4](./implementation-plan.md#task-ar-1.4) FAIR reporting
    - [ ] [API-A.3](../apps/filesquid/crates/api/resources/plan.md#phase-a-arkrim-modules-global-tasks-ar-12ar-14) FAIR report routes
114. [ ] [Task AR-1.5](./implementation-plan.md#task-ar-1.5) Arkrim dashboard distribution

### Later candidates (phase L)

115. [ ] [Task 9.1](./implementation-plan.md#task-9.1) Confirm funded institutional interoperability profiles
116. [ ] [Task 9.2](./implementation-plan.md#task-9.2) IIIF-2 bounded institutional archive import
    - [ ] [CO-9.1](../apps/filesquid/crates/core/resources/plan.md#phases-i7-and-l-publication-institutional-and-extension-types-global-tasks-82-84-92-95-superseded) Institutional collection and IIIF transport types
    - [ ] [CL-9.1](../apps/filesquid/crates/api/resources/plan.md#phases-i3-i4-and-l-later-meaning-slices-global-tasks-31-41-92) Institutional collection mapping
    - [ ] [DE-9.1](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) IIIF-2 bounded import worker
    - [ ] [IO-9.1](../apps/filesquid/crates/ocfl/resources/plan.md#phase-l-later-objects-after-the-post-imagesquid-order-decision-global-task-92) Institutional import objects in OCFL
117. [ ] [Task 9.3](./implementation-plan.md#task-9.3) IIIF-3 institutional publishing and annual service
    - [ ] [DE-9.3](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) IIIF-3 projection and publish worker
    - [ ] [BE-9.1](../apps/filesquid/crates/server/resources/plan.md#phase-l-later-do-not-start-without-gates-global-tasks-93-94) Institutional service terms API
118. [ ] [Task 9.4](./implementation-plan.md#task-9.4) Later hosted private OSS inference (F-048)
    - [ ] [BE-9.2](../apps/filesquid/crates/server/resources/plan.md#phase-l-later-do-not-start-without-gates-global-tasks-93-94) Hosted private OSS inference service

### Verification and synthesis (phase V)

119. [ ] [Task 10.1](./implementation-plan.md#task-10.1) Performance and load tests
    - [ ] [DE-10.1](../apps/filesquid/crates/desktop/resources/plan.md#phases-i5i7-f3-l-and-v-projects-advanced-media-sharing-publication-installers-global-tasks-61-7x-8x-9x-101) Packaged desktop performance evidence
    - [ ] [BE-10.1](../apps/filesquid/crates/server/resources/plan.md#phases-i7-and-v-publication-extensions-load-tests-global-tasks-82-83-101) k6 load tests
120. [ ] [Task 10.2](./implementation-plan.md#task-10.2) README, Dockerization, and production handoff
121. [ ] [Task 10.3](./implementation-plan.md#task-10.3) Architecture synthesis from codebase reality
