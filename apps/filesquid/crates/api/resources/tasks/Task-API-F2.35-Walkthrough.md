# Task API-F2.35 Walkthrough: Dependency fixes for the wasm32 build of filesquid-api

Task row: [API-F2.35](../plan.md). Global task: Task FS-2.5 ([implementation plan](../../../../../../resources/implementation-plan.md)). Conflict artifact: [Task-API-F2.35-Conflict.md](./Task-API-F2.35-Conflict.md), settled.

## Owner decision

The row was narrowed on 2026-12-11. Owner decision, verbatim: "Implement your recommendations for each". It adopts option 1 of the conflict artifact, in the orchestrator's words, verbatim: "narrow the row to the two dependency fixes already on the branch, and move the Send work and the hook check to API-F5.1, the browser host. The wasm32 build then stays broken through the MVP and is listed as an open gap at the gate."

## Changes

The two dependency fixes were committed by the lane that started the task (commit 2d60f90). This walkthrough verifies them and records the documents that follow from the decision.

- **`crates/api/Cargo.toml`:** axum without its `tokio` and `http1` features: `default-features = false`, keeping `form`, `json`, `matched-path`, `multipart`, `original-uri`, `query`, `tower-log` and `tracing`. The crate is a router. The hosts that serve HTTP keep axum's default features in their own manifests: `filesquid-server` (`axum = { version = "0.8", features = ["ws"] }`) and `filesquid-desktop` (`axum = "0.8"`). Cargo's feature unification gives them the same axum as before.
- **`crates/api/Cargo.toml`:** on `wasm32-unknown-unknown` only, getrandom 0.4 with its `wasm_js` backend, which reads `crypto.getRandomValues` ([ADR 021](../../../../../../resources/architecture/021-uuid-v4-identifiers.md)). Native hosts keep the operating system's CSPRNG.
- **Plans** (no "when" in the SRS, per decoupled-execution.md):
  - the API-F2.35 row is narrowed, retitled "Dependency fixes for the wasm32 build of filesquid-api", and set to 2 hours (proposed);
  - the API-F5.1 row takes the `Send` work and the hook's wasm32 check of `filesquid-api`, and grows from 24 to 44 hours (proposed);
  - in the implementation plan: Task FS-2.5 drops from 216 to 214 hours, Task FS-5.1 rises from 48 to 68 hours, the MVP total drops from 1,183 to 1,181 hours, and the Summary Timeline rows move by the same amounts (Phase F2 from 786 to 784, Phase F5 from 100 to 120, the latter now the sum of its tasks; Cubic round 1);
  - the MVP-cut note and the gate (Task FS-3.9) list the wasm32 build as an open gap;
  - the checklist carries the new title.
- **SRS:** [API-S-010](../srs.md) keeps its requirement and gains a "Known gap" note in the style of OCFL-S-018, naming the remaining cause.
- **Conflict artifact:** an "Owner resolution (2026-12-11)" section at the top, in the style of Task-UI-1.3-Conflict.md. The artifact is kept as the record.
- **Not changed:** no hook gate, nothing under `scripts/`, no contract change.

## SRS mapping

## API-S-010: The crate MUST build for wasm32-unknown-unknown with the ocfl and metadata modules for the encrypted browser host, without native processing

Partly met, and recorded as a known gap.

- **Met:** the wasm32 graph no longer contains the HTTP server, Tokio networking or `mio`, and getrandom uses the browser's CSPRNG.
- **Not met:** the crate still fails to build on its `Send` bounds. That work is API-F5.1's.

Evidence below.

## Verification

**`mio` is gone from the wasm32 graph.** On `origin/main` (e1a47b4), Tokio's networking pulls `mio` in through axum, hyper and hyper-util:

```text
$ cargo tree -p filesquid-api --target wasm32-unknown-unknown -i mio --locked   (origin/main)
mio v1.2.4
└── tokio v1.53.3
    ├── axum v0.8.9
    │   └── filesquid-api v0.1.0 (crates/api)
    ├── filesquid-api v0.1.0 (crates/api)
    ├── hyper v1.12.0
    │   ├── axum v0.8.9 (*)
    │   └── hyper-util v0.1.21
    │       └── axum v0.8.9 (*)
    ├── hyper-util v0.1.21 (*)
    └── tower v0.5.3
        └── axum v0.8.9 (*)
```

On this branch, after the merge of `origin/main`:

```text
$ cargo tree -p filesquid-api --target wasm32-unknown-unknown -i mio --locked
error: package ID specification `mio` did not match any packages
```

**getrandom on wasm32:**

```text
$ cargo tree -p filesquid-api --target wasm32-unknown-unknown -e features --locked | grep getrandom (deduplicated)
getrandom feature "default"
getrandom feature "wasm_js"
getrandom v0.4.3 (*)
```

**What remains on wasm32.** `cargo check -p filesquid-api --target wasm32-unknown-unknown --locked` ends with "error: could not compile `filesquid-api` (lib) due to 624 previous errors". The artifact counted 625 before the merge of `main`. Every error is a thread-safety bound:

| Error | Count |
|---|---|
| `error[E0277]`: "cannot be sent between threads safely" | 399 |
| `error[E0277]`: "cannot be shared between threads safely" | 14 |
| "error: future cannot be sent between threads safely" | 211 |
| **Total** | **624** |

The `E0277` errors fall in five files: `files/handle.rs` (320), `local_library/operations.rs` (46), `journal/seal/object.rs` (29), `ocfl_validation/handle.rs` (11) and `files/download.rs` (7). No error mentions `mio` or getrandom; getrandom 0.4.3 compiles. Two samples:

```text
error[E0277]: `B` cannot be shared between threads safely
   --> crates/api/src/files/handle.rs:201:34
    |
201 | impl<B, R, S> FileOperations for FileService<B, R, S>
    |                                  ^^^^^^^^^^^^^^^^^^^^ `B` cannot be shared between threads safely
    |
    = note: required for `Arc<B>` to implement `Sync`

error: future cannot be sent between threads safely
   --> crates/api/src/files/handle.rs:208:9
    |
208 |         Box::pin(self.listing(query))
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ future returned by `listing` is not `Send`
```

**Native builds and both hosts.** The `FULL=1` hook builds and tests every crate natively, both hosts included (`filesquid-server`, and `filesquid-desktop` with `test-webdriver`). Its summary line is recorded in the pull request body.

## Test-first evidence

TDD-ENFORCE: not applicable. This task changes dependency manifests and documentation only; the existing native suites, run by the `FULL=1` hook, cover the hosts' behaviour. No `Task-API-F2.35-Plan.md` or `-ToDos.md` was written.

## Mocked Environment Variables

None.
