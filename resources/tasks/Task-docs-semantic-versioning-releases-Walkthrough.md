# Task docs/semantic-versioning-releases: Walkthrough

Branch: `docs/semantic-versioning-releases`. Date: 2026-12-11 (UTC).

## What the owner asked

Verbatim: "I want to update our release wording. Please refer to MVP, Release 0.0.1, Release 0.0.2 as per proper standards."

The build configuration already holds `0.1.0` (`apps/filesquid/crates/desktop/tauri.conf.json`, the crates' `Cargo.toml` files and `apps/filesquid/ui/package.json`), and under Semantic Versioning a release that adds features raises the minor number. The owner was asked three questions and answered, verbatim:

| Question | Answer |
|---|---|
| Which version numbers should the releases carry? | "0.1.0, 0.2.0, 0.3.0 (Recommended)" |
| Should the later releases get version numbers too? | "Yes, we must adopt Semantic Versioning and stick to it strickly. Create a .agents/kb/semantic-versioning.md OKF file" |
| Where should the change be made? | "Separate branch off main (Recommended)" |

## Release names

| New name | Former name | Gate task |
|---|---|---|
| MVP (Release 0.1.0) | MVP | Task FS-3.9 |
| Release 0.2.0 | Release A, first backup release | Task FS-4.3 |
| Release 0.3.0 | Release B | Task FS-3.11 |
| Release 0.4.0 | Full backup release | Task FS-4.2 |
| Release 1.0.0 | Release 1, first consumer release | Task FS-3.5 |
| Release 1.1.0 (planned) | Release 2 | Task FS-C.3 |

No release changed its scope, order, tasks or gate. No version field in the code changed: they already hold `0.1.0`, the MVP's number.

## What changed

- **New knowledge-base concept:** [semantic-versioning.md](../../.agents/kb/semantic-versioning.md), a generic OKF v0.2 concept with the format, rules and precedence of Semantic Versioning 2.0.0, a decision table and twelve agent rules. It names no project, at the owner's request (verbatim: "Re-format the semantic-versioning.md file so that it has no mention of Filesquid. It should serve as a generic OKF format file for any agent looking to use semantic versioning properly."); the release name map lives in the implementation plan's release sequence. It is listed in the [bundle index](../../.agents/kb/index.md).
- **`AGENTS.md`:** section 10 gains a "Semantic Versioning 2.0.0" bullet. The "Release priority" bullet of section 12 uses the new names.
- **Implementation plan and checklist:** a "Release names" bullet in the release sequence records the decision and the map. Every "Release A", "Release B", "release 1" and "release 2" is renamed. The checklist sections are now "Release 0.2.0", "Release 0.3.0", "Release 0.4.0" and "Release 1.0.0".
- **Product vision, PRD and SRS:** C-025, F-050 and SRS-F-050 gain one sentence that requires a Semantic Versioning number for every release and names them. The PRD's release table names each row by its number and keeps the former description beside it.
- **Architecture document, ADRs 020, 029, 030, 032, 035, 037, 038 and 040, and the ADR index:** names only. ADR 037 gains a note that records the rename. Its file name keeps "release-2".
- **Module plans** of the `api`, `c2pa`, `core`, `desktop`, `metadata`, `ocfl` and `server` crates and of the default UI, the `desktop` SRS, the ImageSquid plan, PRD and vision, the capability register, the component diagram, the two mockup READMEs and the orchestrator hand-over: names only.
- **[pr-review-loop.md](../../.agents/rules/pr-review-loop.md):** the names in the "Current milestone" section. That section is the owner's; only the names changed there.
- **One code comment:** `apps/filesquid/crates/desktop/tests/e2e/specs/content-handles.e2e.mjs`.

## What did not change

- The owner's verbatim quotations, including the roadmap of 2026-12-10, which keeps "Release A" and "Release B".
- Walkthroughs under `resources/tasks/` and the module `tasks/` directories, and `resources/references/`.
- File names and anchors, including `037-c2pa-in-release-2.md`.
- The phrases "ImageSquid release", "second consumer release" and "desktop releases", which describe a release and do not name it.
- `README.md` at the repository root: its "About this project" section names no release by label.

## Readings the owner has not confirmed

1. **Release 1.1.0 for the former "release 2".** Content Credentials add routes to the API contract and remove none, so Semantic Versioning makes it a minor release. It becomes Release 2.0.0 only if that work breaks the contract. The plan marks the number as proposed.
2. **The WebKitGTK video limitation.** ADR 030 and API-F1.3 called it "a known limitation for release 1" when the Linux build was part of release 1. The Linux build and its fix (UI-F3.3, Task FS-3.11) are now Release 0.3.0, so those sentences say "until Release 0.3.0".
3. **Two historical sentences** (Task FS-3.11's status and ADR 020's amendment of 2026-10-29) keep "Release 1" in quotation marks with "(the name used then)", because the decision they record was replaced on 2026-12-10.
4. **The encrypted browser host, Arkrim and the later milestones have no number.** Their order is not decided ([C-052](../product-vision.md#release-sequence)).
5. **The names in the "Current milestone" section** of the review-loop rule were changed with the rest.

## Sync Execution Report

- Vision: C-025 in [product-vision.md](../product-vision.md#release-sequence).
- PRD: F-050 and the "Release order and dependency gates" section of [prd.md](../prd.md).
- SRS: SRS-F-050 in [srs.md](../srs.md).
- ADRs: names in ADRs 020, 029, 030, 032, 035, 037, 038 and 040. No new ADR: the change is a naming standard, recorded in `AGENTS.md` section 10 and the knowledge base, and no architecture decision changed.
- Feature scenarios: none changed. No behaviour or acceptance criterion changed.
- Plans: the global plan, the checklist and eight module plans.

TDD-ENFORCE: Not applicable - documentation update.

`Task-docs-semantic-versioning-releases-Plan.md` and `-ToDos.md` were not written: the work was a rename done in one pass, and both files would have been deleted with this walkthrough.

## Verification

`bash scripts/verify_docs.sh`, run from the repository root:

```text
Starting Documentation Validation...
🔍 ADR structure (ISO 42010)...
✔ stack ADRs exist with ISO 42010 sections and accepted vocabulary (8.072708ms)
✔ ADR markdown hrefs reject absolute destinations (0.069416ms)
✔ FileSquid ADRs 029-032 are indexed with the FileSquid header and expected status (0.315ms)
ℹ tests 3
ℹ pass 3
ℹ fail 0
✅ ADR structure (ISO 42010) passed.
🔍 PRD allocation...
FileSquid: 263 vision IDs, 263 allocated, 133 allocation rows
ImageSquid: 29 vision IDs, 29 allocated, 19 allocation rows
OK: every vision ID is allocated
✅ PRD allocation passed.
🔍 Plan traceability...
OK: every requirement is accounted for in a plan task
✅ Plan traceability passed.
🔍 Relative links and anchors...
checked 340 Markdown files: 0 broken link(s)
✅ Relative links and anchors passed.
🔍 FileSquid and ImageSquid document boundary...
checked 188 documents: 0 link(s) cross the FileSquid/ImageSquid boundary
✅ FileSquid and ImageSquid document boundary passed.
🔍 MVP queue and merge driver tests...
Ran 54 tests in 8.965s
OK
✅ MVP queue and merge driver tests passed.
🔍 MVP progress bar...
✅ MVP progress bar passed.
🔍 Task cleanup...
✅ Task cleanup passed.
✅ Documentation validation passed.
```

The change scope is `rust:` for every crate plus `npm:apps/filesquid/ui`, because module plans live inside the crates and the UI package. That scope requires `FULL=1 bash scripts/pre-commit.sh` before the pull request is marked ready.

This commit was made with `git commit --no-verify` at the owner's request (verbatim: "commit and push, avoid the hooks"). A full hook run was started before the commit and had not finished when the commit was made, so no full-suite result is recorded here. The full run is still owed before merge.
