# filesquid-archive

The archive layer of FileSquid: what an archive node adds above the generic OCFL engine (`filesquid-ocfl`) and the FileSquid library layout. It ships in the one `fsquid` binary, on native Linux and macOS builds only ([ADR 043](../../../../resources/architecture/043-archive-node-and-network-deployments.md), [ADR 036](../../../../resources/architecture/036-single-fsquid-cli.md)).

**Standing.** The crate is a skeleton. Its eight modules (`deposit`, `holdings`, `replicate`, `audit`, `restore`, `sync`, `crypto`, `hooks`) are empty and documented, and its two commands, `fsquid deposit` and `fsquid sync`, answer that they are not built yet. Nothing of the archive node is built or tested.

- Requirements: [resources/srs.md](./resources/srs.md) (rows `AR-S-001` to `AR-S-063`).
- Plan: [resources/plan.md](./resources/plan.md) (rows `AR-1.<n>`).
- Feature files: [tests/features/](./tests/features/). Each scenario is tagged with the SRS rows it tests.

## Rules

- The only FileSquid crate this crate depends on is `filesquid-ocfl`, and it never opens, writes or renames a path inside a library itself.
- Only `filesquid-cli` depends on this crate, in its Linux and macOS target table. `scripts/verify_archive_isolation.sh` fails the pre-commit hook otherwise, and a `wasm` build of this crate is a compile error.
- No OpenSSL is linked yet. It arrives behind the `crypto` module for native archive node builds ([ADR 044](../../../../resources/architecture/044-second-cryptographic-suite-through-openssl.md)).
- No daemon, no listening socket, no user interface.

## Commands

Run from `apps/filesquid/`:

```sh
cargo test -p filesquid-archive --locked                  # unit tests and feature files
cargo test -p filesquid-archive --locked --test features  # feature files only; unbuilt scenarios are reported as skipped
cargo run -p filesquid-cli --locked -- archive help       # the command group in fsquid
```

---
© Pieter Van Garderen (2026)
