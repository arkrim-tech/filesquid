---
type: Reference
title: Rust in FileSquid — Language and Workspace Reference
description: Rust language model, FileSquid crate layout, link rules, gate commands, and delivery targets for agents writing or reviewing Rust in this repository.
resource: https://www.rust-lang.org/
tags: [rust, cargo, ownership, wasm, tauri, axum, workspace, coding-agents]
status: stable
generated:
  by: process:kb-synthesizer
  at: 2026-12-11T04:42:56Z
stale_after: 2027-06-11T00:00:00Z
sources:
  - id: rust-briefing
    title: Rust language developer briefing (revised 2026-12-10; retired from the repository on 2026-12-11, so it cannot be opened here)
  - id: cargo-workspace
    resource: ../../apps/filesquid/Cargo.toml
    title: FileSquid Cargo workspace manifest
  - id: rust-toolchain
    resource: ../../apps/filesquid/rust-toolchain.toml
    title: Pinned Rust toolchain
  - id: verify-tests
    resource: ../../scripts/verify_tests.sh
    title: Local lint and test gate
  - id: adr-035
    resource: ../../resources/architecture/035-macos-first-desktop-mvp.md
    title: ADR 035 — macOS-first desktop MVP
kb-title: Rust in FileSquid — Language and Workspace Reference
source-reference: resources/references/rust-language-dev-briefing.md
source-url: https://doc.rust-lang.org/book/
spec-version: "1.99.1"
last-updated: 2026-12-11T04:42:56Z
domain: Rust, Systems Programming, Cargo Workspaces, WebAssembly
---

# Rust in FileSquid

**Purpose:** What an agent must know before writing, reviewing, or planning Rust here: the language model, which crate may link what, the commands the local gate runs, and where Rust is the wrong tool. Synthesized from the developer briefing[^rust-briefing] and checked against the workspace on 2026-12-11.

**TL;DR:** Rust is a compiled, statically typed systems language with no garbage collector. Ownership and borrowing replace both the GC and manual frees, and make data races a compile error. FileSquid uses one Cargo workspace at `apps/filesquid/` whose crates compile into three runtimes: the Tauri desktop host, the Axum servers (the owner-operated `filesquid-server` and the separate ciphertext-only `*.filesquid.tech` service), and a browser WASM subset. Crate boundaries are the privacy boundary. **TypeScript paints; Rust decides, persists, and proves.**[^rust-briefing]

---

## Mental Model

| Concept | Rough analogue | What differs |
|---------|----------------|--------------|
| Ownership | (none) | Every value has one owner; it is dropped when the owner leaves scope |
| `&T` / `&mut T` | references | Many shared borrows **or** one mutable borrow, never both |
| Lifetimes | (none) | A borrow cannot outlive the value it points at |
| Move | assignment | A moved value cannot be used again |
| `Send` / `Sync` | thread-safety docs | Checked by the compiler; unsafe sharing does not compile |
| `struct` / `enum` | classes / tagged unions | `match` must cover every variant |
| `Option<T>` / `Result<T, E>` | nullable / exceptions | Absence and failure are values; `?` propagates; no `null` |
| Traits | interfaces | Also generic bounds (`T: Clone + Send`), operators, async |
| Generics | templates | Monomorphized (fast, larger binary) unless `dyn Trait` |
| `async` / `.await` | promises | Cooperative; the server runs on Tokio |
| `unsafe` | C | Allowed, isolated, reviewed; FFI lives here |
| Cargo | npm + CMake + pip | Build, test, docs, lockfile, features, workspaces |

**Key insight:** the design bet is to make illegal states unrepresentable at compile time. Model a domain rule as an enum (`Incomplete { expected, head }` vs `Published { head }`), not a boolean. When the borrow checker refuses two mutable aliases, it is usually restating a protocol rule (one lease, then publish).[^rust-briefing]

---

## Why Rust Here

| Reason | Consequence |
|--------|-------------|
| One systems language | Rust + TypeScript only. No Python, Elixir, or third language ([ADR 001](../../resources/architecture/001-shared-rust-core-with-tauri-and-axum-hosts.md)) |
| Work that must be native | OCFL on disk and S3, SHA-256, AES-GCM envelopes, SQLite, libvips, FFmpeg, LibRaw, OS adapters |
| Same contracts in three runtimes | Desktop host, hosted service, browser WASM |
| Bounded memory and CPU | No GC pauses while decoding or hashing large media |
| `Result` on every failure | A digest mismatch must be decided, not thrown and hoped for |

The hosted `*.filesquid.tech` service is **not** a media backend. It stores and relays ciphertext, accounts, and opaque IDs. Private meaning is computed in the owner's process, never on that service ([ADR 004](../../resources/architecture/004-axum-hosted-ciphertext-mailbox.md)).[^rust-briefing]

---

## Workspace Layout

One product-local workspace at `apps/filesquid/`. There is no `Cargo.toml` at the repository root ([ADR 013](../../resources/architecture/013-cargo-svelte-workspaces.md), [ADR 029](../../resources/architecture/029-filesquid-unified-product-and-distributions.md)).[^cargo-workspace]

| Path under `apps/filesquid/crates/` | Cargo package | Role |
|-------------------------------------|---------------|------|
| `core/` | `filesquid-core` | Portable contracts: opaque IDs, jobs, crypto envelopes |
| `ocfl/` | `filesquid-ocfl` | OCFL 1.1 engine ([ADR 016](../../resources/architecture/016-rust-ocfl-library.md), [ADR 023](../../resources/architecture/023-filesquid-ocfl-engine-and-parquet.md)) |
| `metadata/` | `filesquid-metadata` | Metadata module and stores |
| `prov/` | `filesquid-prov` | PROV-O history ([ADR 040](../../resources/architecture/040-prov-o-history.md)) |
| `c2pa/` | `filesquid-c2pa` | C2PA engine, implemented from scratch ([ADR 026](../../resources/architecture/026-filesquid-provenance-engine.md)) |
| `native/` | `filesquid-native` | Native processing adapters |
| `api/` | `filesquid-api` | The single FileSquid API: routes, contract, auth, events ([ADR 030](../../resources/architecture/030-filesquid-api-and-transports.md)) |
| `cli/` | `filesquid-cli` | The `fsquid` command-line tool ([ADR 036](../../resources/architecture/036-single-fsquid-cli.md)) |
| `server/` | `filesquid-server` | Axum host |
| `desktop/` | `filesquid-desktop` | Tauri 2 host ([Tauri 2 KB](./tauri-2.md)) |

- The UI is `apps/filesquid/ui/` (vanilla TypeScript + Vite, not Cargo; [ADR 031](../../resources/architecture/031-vanilla-typescript-ui-and-white-label-theming.md)). Distributions such as `apps/imagesquid/` contain no Rust.
- Rust import names use underscores: Cargo `filesquid-ocfl` is `filesquid_ocfl` in code.
- A package holds one library crate (`src/lib.rs`), zero or more binaries, and tests.

### Workspace facts

| Fact | Value |
|------|-------|
| Toolchain | `1.99.1`, pinned in `rust-toolchain.toml`, with `rustfmt` and `clippy`[^rust-toolchain] |
| Extra target | `wasm32-unknown-unknown`[^rust-toolchain] |
| Edition | `2021` (`[workspace.package]`)[^cargo-workspace] |
| Resolver | `2`[^cargo-workspace] |
| Licence | MIT. Bundled C libraries are not covered by it[^rust-briefing] |
| Channel | Stable only. Do not require nightly[^rust-briefing] |

Edition 2024 is the language's current edition. The workspace declares 2021. Follow the manifest; changing the edition is a separate decision.

---

## Link Rules

The split is a privacy and capability architecture, not a style preference ([ADR 001](../../resources/architecture/001-shared-rust-core-with-tauri-and-axum-hosts.md)).[^rust-briefing]

| Library family | Tauri desktop | `filesquid-server` (Axum, owner-operated) | `*.filesquid.tech` service (ciphertext only) | WASM |
|----------------|-------|------|------|------|
| Portable contracts | Yes | Yes | Yes | Yes |
| Private client | Yes | Yes | **Never** | Yes |
| Native processing | Yes | Yes | **Never** | **Never** |

The owner-operated `filesquid-server` links `filesquid-api` and the modules and MAY process plaintext; its operator can read what it stores. The "portable contracts only" rule applies to the separate ciphertext-only `*.filesquid.tech` service ([ADR 001](../../resources/architecture/001-shared-rust-core-with-tauri-and-axum-hosts.md) as amended, [ADR 032](../../resources/architecture/032-hosting-and-privacy-model.md)).

- Module crates (`core`, `ocfl`, `metadata`, `prov`, `c2pa`) **MUST NOT** depend on Axum, Tauri, or `filesquid-api`. Hosts link `filesquid-api`.
- A module crate **MUST NOT** take a default dependency on another module. The two optional exceptions are in [AGENTS.md §15](../../AGENTS.md).
- Each module crate **MUST** build and test alone (`cargo test -p <crate>`).[^cargo-workspace]
- libvips, FFmpeg, and OCFL disk access **MUST NOT** appear in the dependency graph of the ciphertext-only `*.filesquid.tech` service binary. ADR 001 requires the gate to fail if they do.
- Native processing **MUST NOT** be a dependency of the WASM graph ([ADR 008](../../resources/architecture/008-browser-wasm-scope.md)).
- Cargo features are additive and unify across the dependency tree. A feature **MUST NOT** be the only privacy boundary. Use separate crates and explicit executable dependencies. Features gate optional backends (filesystem vs S3), never "enable private search on the server".

---

## Commands

Run from `apps/filesquid/`.

Setup:

```sh
rustup toolchain install
rustup component add rustfmt clippy
rustup target add wasm32-unknown-unknown
```

What the local gate runs:[^verify-tests]

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo test -p <crate> --locked
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps --locked
```

- Quality gates are local (`scripts/pre-commit.sh`). There is no hosted CI ([AGENTS.md §5](../../AGENTS.md)).
- Clippy warnings are errors ([ADR 019](../../resources/architecture/019-coding-style-and-lint.md)). Rustdoc warnings are errors ([ADR 018](../../resources/architecture/018-inline-docs-generators.md)).
- Always pass `--locked`. Every dependency is pinned.

---

## Coding Rules

| Topic | Rule |
|-------|------|
| Errors | Library and IPC boundaries return `Result`. Tauri commands serialize errors; they do not crash the host |
| Panics | Only for bugs. `unwrap` belongs in tests |
| Sharing | Prefer owned snapshots or `Arc<T>` for immutable data. `Arc<Mutex<T>>` is a last resort, not a default |
| `clone()` | Acceptable for owned snapshots. Not a substitute for understanding the borrow |
| `unsafe` | Localized, reviewed, with a one-line safety comment naming the invariant upheld |
| RAII | Use `Drop` guards for locks and temp workspaces. Do not `mem::forget` a guard |
| Blocking FFI | Never call blocking libvips/FFmpeg work on the Tokio runtime. Isolate it in workers |
| Docs | `///` on every public item, written as if another team is the caller |
| Macros | Use the ecosystem's (`serde` derives, `#[tauri::command]`, `tokio::main`). Write few |
| Tests | Unit tests beside the code (`#[cfg(test)]`); integration tests under `tests/` ([ADR 017](../../resources/architecture/017-test-runners-and-reporting.md)). Property tests and golden OCFL fixtures suit this codebase |
| Supply chain | `cargo audit` / `cargo deny` for advisories and licences. The default installer stays LGPL-FFmpeg-clean ([ADR 011](../../resources/architecture/011-native-media-adapters-and-ffmpeg-license.md)) |
| Performance | Measure `--release` or packaged artifacts. Debug builds are slow and prove nothing |

The repository's general code rules (linear flow, bounded loops, 60-line functions, named side effects) are in [AGENTS.md §21–§26](../../AGENTS.md) and apply to Rust.

### Libraries the ADRs name

These are the sanctioned choices.[^rust-briefing] Not every one is in a manifest yet; check the crate's `Cargo.toml` before assuming it is available.

| Need | Library |
|------|---------|
| HTTP server | Axum on Tokio |
| PostgreSQL (server) | SQLx |
| SQLite (local) | `rusqlite` with bundled SQLite ([ADR 005](../../resources/architecture/005-sqlite-local-postgres-hosted.md)) |
| Serialization | serde |
| Content credentials | `filesquid-c2pa`, the in-repo engine. The official `c2pa` crate and `c2patool` are test oracles only, never a runtime dependency ([ADR 026](../../resources/architecture/026-filesquid-provenance-engine.md)) |
| Browser bindings | wasm-bindgen |
| C interop | `bindgen`, `cc`, `pkg-config` |

Check the ADRs before adding a dependency not listed here ([adr-verification](../rules/adr-verification.md)).

### Do not add

- Phoenix, FastAPI, Celery, Oban, Electron, Flutter, ImageMagick.
- A second OCFL engine. `rocfl` is a test oracle, not the library.
- The official `c2pa` crate as an implementation or runtime dependency. C2PA cryptographic primitives still come from established crates, never home-grown ones.
- A `.git` directory inside an OCFL storage root.
- Gallery or private-content logic in an Axum handler.
- Background decode or upload that keeps running after quit. Default is checkpoint and resume on next launch.

---

## Where Rust Is the Wrong Tool

| Situation | Use instead |
|-----------|-------------|
| Sketching UI, layout, product feel | The TypeScript UI |
| Codecs, RAW develop, 4K transcode in the browser | Prepared derivatives. Do not compile native processing to WASM |
| Filesystem OCFL, libvips, FFmpeg, PhotoKit in WASM | Not available. WASM is a subset |
| Proving a performance requirement | Measurement. Language choice is not evidence ([ADR 007](../../resources/architecture/007-durable-jobs-and-interactive-performance.md)) |

**Costs to plan for:** a learning curve of weeks, slow release builds with LTO and linked C libraries, FFI that can still segfault, installer size, and licence review of the linked inventory.[^rust-briefing]

---

## Delivery Targets

| Surface | Rust form | UI | Native media / OCFL disk |
|---------|-----------|----|--------------------------|
| Desktop | Tauri host + workers | TypeScript UI in the OS webview, over IPC (no local HTTP server; [ADR 002](../../resources/architecture/002-tauri2-desktop-shell.md)) | Yes |
| Owner-operated server | `filesquid-server` binary (Axum); links `filesquid-api` and the modules; SQLx → PostgreSQL; local or S3-compatible OCFL root | Serves the static SPA only; no SSR of private HTML | Yes ([ADR 032](../../resources/architecture/032-hosting-and-privacy-model.md)) |
| Hosted service (`*.filesquid.tech`) | A separate deployable from `filesquid-server`; S3-compatible ciphertext storage | None of its own; clients encrypt before upload | No |
| Browser / mobile web | WASM subset (envelopes, hashes, replica queries) on workers | Same TypeScript SPA | No |
| Native iOS / Android | Not in accepted ADRs | — | — |

- macOS is the first desktop target; Ubuntu (GNOME) and Windows follow.[^adr-035]
- One binary for all operating systems is not required. Installers are per OS.
- The webview never receives raw filesystem paths or SQL.
- Crypto suite parity is mandatory: SHA-256, AES-256-GCM, and HKDF on native Rust, WASM, and WebCrypto; Ed25519, X25519, and Argon2id on native Rust and WASM, with shared test vectors ([ADR 009](../../resources/architecture/009-cryptography-webcrypto-compatible-suite.md)). If they drift, the browser cannot open what the desktop sealed.

---

## Performance and Concurrency

| Area | Rule |
|------|------|
| CPU work | Data parallelism or explicit worker pools for hashing and thumbnails |
| Network | Tokio for S3 multipart and the hosted service |
| Queues | Bounded. ADR 007 defaults: ≤4 active transfers, ≤2 CPU-heavy workers, 10 GiB staging cap, ≤2 GiB migration memory, warm interaction p95 ≤100 ms |
| Jobs | Persist identity; resume from canonical OCFL receipts, not from UI state |
| OCFL writes | Reserve `vN` before object-root bytes; root inventory sidecar last; S3 heads use compare-and-swap. Readers treat incomplete `vN` as unpublished ([ADR 016](../../resources/architecture/016-rust-ocfl-library.md)) |

**What usually goes wrong:** decoded-image RAM, cache keys that forget edit versions, prefetch that never cancels, blocking FFI on the async runtime, and conclusions drawn from debug builds.[^rust-briefing]

---

## Agent Implementation Rules

1. **Read first:** ADRs 001, 002, 004, 007, 008, 013, 016, 029, 030, 031 in [resources/architecture/](../../resources/architecture/README.md) before creating or restructuring a crate.
2. **Place code by who may run it.** A rule needed on desktop and in the browser, and forbidden on the server, belongs in a portable or private-client crate. Not in TypeScript, not in an Axum handler.
3. **Never widen a dependency graph silently.** Adding a dependency to `core`, `api`, or `server` can pull native or private code into the hosted binary or WASM.
4. **Never use a Cargo feature as a privacy switch.**
5. **Return `Result` across every crate, IPC, and API boundary.** No panics for expected failures.
6. **Keep blocking work off the async runtime.**
7. **Document every public item** and keep `cargo doc` warning-free.
8. **Run the gate commands above** before claiming a Rust change is done.
9. **Stay on the pinned stable toolchain and the declared edition.**
10. **Do not reach for another ecosystem's tool** when a listed crate or ADR already covers the need.

---

## Quick Decision Table

| Question | Answer |
|----------|--------|
| Where is the Cargo workspace? | `apps/filesquid/` — never the repository root |
| Which toolchain? | Stable `1.99.1` from `rust-toolchain.toml` |
| Which edition? | `2021`, per the workspace manifest |
| May the ciphertext-only `*.filesquid.tech` service link libvips, FFmpeg or the modules? | **No** |
| May the owner-operated `filesquid-server` link the modules? | Yes ([ADR 032](../../resources/architecture/032-hosting-and-privacy-model.md)) |
| May WASM link native processing? | **No** |
| May a module crate depend on `filesquid-api`, Axum, or Tauri? | **No** |
| Is a Cargo feature enough to hide private logic from the server? | **No** — use a separate crate |
| Where does UI prototyping go? | TypeScript UI |
| How do I share data across workers? | `Arc<T>` for immutable data; channels or a lock only when needed |
| What does a failure look like? | A `Result` value, handled or returned |
| Is nightly allowed? | No |
| Where do I learn the language? | [The Rust Programming Language](https://doc.rust-lang.org/book/), then [Rust by Example](https://doc.rust-lang.org/rust-by-example/); the Tokio tutorial after synchronous code is comfortable |

[^rust-briefing]: Rust language developer briefing (revised 2026-12-10; retired from the repository on 2026-12-11, so it cannot be opened here)
[^cargo-workspace]: FileSquid Cargo workspace manifest
[^rust-toolchain]: Pinned Rust toolchain
[^verify-tests]: Local lint and test gate
[^adr-035]: ADR 035 — macOS-first desktop MVP
