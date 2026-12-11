# Task API-F2.35 Conflict: the API's `Send` bounds against the engine's wasm32 contract

Task row: [API-F2.35](../plan.md) (Restore the wasm32 build of filesquid-api). Requirement: [API-S-010](../srs.md). Raised 2026-12-11 under [sync-logic.md](../../../../../../.agents/rules/sync-logic.md) for the owner's decision. No code beyond the two dependency fixes below is written until it is settled.

## Owner resolution (2026-12-11)

**Option 1.** Owner decision, verbatim: "Implement your recommendations for each", answering the orchestrator's recommendation, verbatim: "narrow the row to the two dependency fixes already on the branch, and move the Send work and the hook check to API-F5.1, the browser host. The wasm32 build then stays broken through the MVP and is listed as an open gap at the gate."

- [API-F2.35](../plan.md) is narrowed to the two dependency fixes below and done ([walkthrough](./Task-API-F2.35-Walkthrough.md)).
- The `Send` work and the hook's wasm32 check of `filesquid-api` are part of [API-F5.1](../plan.md#phase-f5-browser-host-global-task-fs-51), the browser host (Task FS-5.1).
- [API-S-010](../srs.md) keeps its requirement and records the build failure as a known gap.

This conflict is settled. The sections below are kept as the record of what was decided.

## Conflict Description

`cargo check -p filesquid-api --target wasm32-unknown-unknown --locked` failed on `origin/main` at `ef1e9a8` with 49 errors. All of them were in `mio`, which Tokio's networking pulls in through axum's default `tokio` and `http1` features. Once those two features and getrandom's browser backend are fixed (see "What this branch already fixes"), the crate's own code fails with 625 errors of one kind:

```text
error[E0277]: `impl futures_util::Future<Output = Result<(), StorageError>> + MaybeSend` cannot be sent between threads safely
   --> crates/api/src/journal/seal/object.rs:202:9
202 |         Box::pin(async move { self.commit(segment).await })
note: required because it's used within this `async` fn body
   --> crates/ocfl/src/change/area.rs:210:65
```

They fall in `files/handle.rs`, `files/download.rs`, `journal/seal/object.rs`, `local_library/operations.rs` and `ocfl_validation/handle.rs`. On wasm32 `filesquid-ocfl` deliberately drops `Send`: `StorageBackend: MaybeSend + MaybeSync`, and its async methods return `impl Future + MaybeSend`, which is no bound at all on wasm32. The API requires `Send` throughout:

- its service traits are `Send + Sync` (`FileOperations`, `OcflValidation`, `JournalNames` and others);
- its boxed futures are `Pin<Box<dyn Future + Send>>` (`FileFuture`, `NameFuture`, `SealFuture` and others);
- the axum router requires its state to be `Send + Sync` (`MethodRouter<ApiState>`) and every handler future to be `Send`.

`src/` carries 72 lines with such bounds in 44 files, counted on 2026-12-11 after the merge of `main` at 10d84fd as the non-comment lines that `grep -rnE '\b(Send|Sync)\b' src --include=*.rs` finds in `crates/api` (first counted as "55 bounds in 38 files" by another method).

So the API cannot hold the engine's futures on wasm32 without dropping `Send` on wasm32. Dropping it then breaks axum's `Send` requirement on the router. The build is not a regression to restore: it has not passed since at least Task CL-0.1 ([walkthrough](./Task-CL-0.1-Walkthrough.md#wasm32), October 2026), and the axum and `mio` failure hid the `Send` failure behind it.

## PRD/SRS Reference

- [API-S-010](../srs.md): "The crate MUST build for `wasm32-unknown-unknown` with the `ocfl` and `metadata` modules for the encrypted browser host, without native processing."
- Task row [API-F2.35](../plan.md): "`filesquid-api` builds again for `wasm32-unknown-unknown` … The local hook gains a wasm32 check of the crate", estimated at 4 hours.

## ADR Reference

- [ADR 025](../../../../../../resources/architecture/025-client-side-filesquid-engines.md): "The trait is **async and runtime-agnostic**. The engine MUST NOT depend on a specific executor. `Send` bounds MUST NOT be required on `wasm32`."
- [ADR 030](../../../../../../resources/architecture/030-filesquid-api-and-transports.md): one transport-agnostic router, mounted unchanged by every host. The browser transport (Service Worker or worker shim) is chosen in its S1 spike and is built by [API-F5.1](../plan.md) (24 hours).

## Recommended Resolution

1. **Recommended: narrow API-F2.35 to the dependency fixes and move the `Send` work into API-F5.1.** This branch keeps the two fixes below, which every option needs. API-F5.1 already builds the API for wasm32 and chooses the browser transport, and how the router holds non-`Send` state belongs with that transport choice. The wasm32 hook gate is added in API-F5.1, when the crate first builds. Artifacts to update: the API-F2.35 and API-F5.1 rows of [plan.md](../plan.md) (Description and Estimated Time); the API-F2.35 line of [resources/implementation-plan.md](../../../../../../resources/implementation-plan.md) (Task FS-2.5 Description and Estimated Time) and of [resources/implementation-plan-checklist.md](../../../../../../resources/implementation-plan-checklist.md); API-S-010 is unchanged.
2. **Do the `Send` work now in API-F2.35.**
   - On wasm32, the API takes the engine's `MaybeSend` and `MaybeSync` for its 55 bounds and its boxed futures; native builds keep `Send`.
   - On wasm32 only, the router state and handler futures are wrapped in a single-thread `Send` wrapper (for example the `send_wrapper` crate, which is not in the lockfile and has no ADR yet), so axum still compiles. A browser runs the API on one thread.
   - Then the hook gate is added.
   - Estimate: 2 to 3 days rather than 4 hours, a new dependency and an ADR 030 amendment.
   - Artifacts to update: ADR 030 (or a new ADR) for the wasm32 router; [plan.md](../plan.md) API-F2.35 (Estimated Time); the implementation plan's Task FS-2.5 estimate; API-S-010 unchanged.
3. **Require `Send` on wasm32 in the engine.** This is rejected here: it contradicts ADR 025, and it is module work in `filesquid-ocfl`, outside this lane.

## Impact Assessment

- If option 1 is chosen: the MVP (macOS desktop) is unaffected, because the browser host is not in the MVP. `filesquid-api` still does not build for wasm32 until API-F5.1, and no hook gate guards it until then. The two dependency fixes already remove `mio` and the getrandom failure from the wasm32 graph.
- If option 2 is chosen: the MVP's Task FS-2.5 grows by 2 to 3 days. The router change touches every service trait in the crate, so the lanes working in `crates/api` will see conflicts.
- If nothing is decided: API-F2.35 cannot finish as written. A hook gate added now would fail on every commit.

## What this branch already fixes

- `crates/api/Cargo.toml`: axum without its `tokio` and `http1` features. The api crate is a router, and the hosts that serve HTTP (`filesquid-server`, `filesquid-desktop`) enable axum's defaults themselves. This removes `hyper-util`'s server, Tokio's networking and `mio` from the wasm32 graph.
- `crates/api/Cargo.toml`: on `wasm32-unknown-unknown` only, getrandom with its `wasm_js` backend, which reads `crypto.getRandomValues` ([ADR 021](../../../../../../resources/architecture/021-uuid-v4-identifiers.md): "browser/WASM uses `crypto.getRandomValues`"). Native hosts keep the operating system's CSPRNG. The backend's crates (`wasm-bindgen`, `js-sys`) were already in the lockfile.
