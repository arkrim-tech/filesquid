# Walkthrough: carry the ArchivesNetworkXYZ decisions into the PRD, SRS, ADRs and plan

Work on branch `docs/filesquid-network` (owner request 2026-12-11). Documents only; no code. Committed on this pull request's branch for the owner's review.

## What changed

| Document | Change |
|---|---|
| [ADR 043](../architecture/043-archive-node-and-network-deployments.md) | New: archive node host, archive layer crate, deployments and their settings, node profiles, kit, custody, exit |
| [ADR 044](../architecture/044-second-cryptographic-suite-through-openssl.md) | New: suite `fsq-arch-2026a` through OpenSSL 3.5 or later on native node builds |
| [ADR 045](../architecture/045-archive-layer-sync-with-rsync-over-openssh.md) | New: sync in the archive layer with `rsync` inside OpenSSH |
| ADRs 009, 029, 032, 035, 036 and the [ADR index](../architecture/README.md) | Amendment notes and index rows |
| [PRD](../prd.md) | F-068 to F-073; amendments to the summary, F-046, F-050, F-057, F-059, NFR-010, TC-002, the technology stack and the release order table; an allocation table for the ArchivesNetworkXYZ vision (U-90 to U-121, C-058 to C-098) |
| [SRS](../srs.md) | SRS-F-068 to SRS-F-073; amendments to SRS-F-046, SRS-F-050, SRS-F-057, SRS-F-059, SRS-NFR-010, SRS-TC-002; matrix rows |
| [FileSquid vision](../product-vision.md) | C-025 amended: the network releases come directly after the MVP |
| [Implementation plan](../implementation-plan.md) | Release sequence bullet; phases AN1 (Tasks AN-1.0 to AN-1.9) and AN2 (Tasks AN-2.1 to AN-2.9); status notes on Tasks FS-2.10, FS-2.11, FS-3.3 and FS-3.4; timeline rows |
| [Checklist](../implementation-plan-checklist.md) | New ArchiveNetwork section (items 29 to 47); later items renumbered by 19 |

## Requirements covered

## SRS-F-068: Archive node and sovereign deployments
## SRS-F-069: Deposit by raw folder with a verified receipt
## SRS-F-070: Signed holdings lists and proof of date
## SRS-F-071: Replication, audit, repair, recovery and exit
## SRS-F-072: Restricted collections and removal under two signatures
## SRS-F-073: File syncing through an archive deployment

## Left open

- The new tasks have no hour estimates and no feature files.
- This branch still said "Release A" and "Release B" in older text while `main` used version numbers. Closed on 2026-12-11: `main` was merged and the releases were renumbered ([walkthrough](./Task-docs-release-renumbering-Walkthrough.md)).

## Verifier output

Rerun on 2026-12-11 after `origin/main` was merged into the branch and the releases were renumbered ([walkthrough](./Task-docs-release-renumbering-Walkthrough.md)). The pre-commit summary line (`Test scope:`) for the head commit is in the pull request description.

```
$ bash scripts/verify_docs.sh
✅ ADR structure (ISO 42010) passed.
FileSquid: 263 vision IDs, 263 allocated, 133 allocation rows
ImageSquid: 29 vision IDs, 29 allocated, 19 allocation rows
OK: every vision ID is allocated
✅ PRD allocation passed.
OK: every requirement is accounted for in a plan task
✅ Plan traceability passed.
checked 359 Markdown files: 0 broken link(s)
✅ Relative links and anchors passed.
checked 187 documents: 0 link(s) cross the FileSquid/ImageSquid boundary
✅ FileSquid and ImageSquid document boundary passed.
Ran 54 tests in 3.896s
OK
✅ MVP queue and merge driver tests passed.
✅ MVP progress bar passed.
✅ Task cleanup passed.
✅ Documentation validation passed.

$ bash scripts/verify_srs_traceability.sh
✅ Traceability Validation passed: 102 PRD requirements, 91 resolved SRS references.

$ bash scripts/verify_relative_links.sh
Starting Portable Documentation Validation...
(exit 0)
```
