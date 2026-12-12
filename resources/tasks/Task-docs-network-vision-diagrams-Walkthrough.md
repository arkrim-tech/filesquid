# Walkthrough: five technical diagrams in the network vision

Work on branch `docs/network-vision-diagrams`, 2026-12-12. Documents and images only. No file inside a crate or npm package changed, so the change scope is `docs`. TDD-ENFORCE: Not applicable - documentation update.

## What changed

Five SVG diagrams were added to [`resources/assets/archivesnetworkxyz/`](../assets/archivesnetworkxyz/) and embedded in the [network vision](../product-vision-archivesnetworkxyz.md). They use the palette, title panel, fonts, icons and arrows of the section illustrations already in that folder. Each is 1200 units wide and between 690 and 800 high, taller than the section illustrations, and carries a short key in its title panel.

| Diagram | File | Where it sits in the vision | What it shows |
|---|---|---|---|
| 01 | [`d-01-deployment-map.svg`](../assets/archivesnetworkxyz/d-01-deployment-map.svg) | [What a deployment is made of](../product-vision-archivesnetworkxyz.md#what-a-deployment-is-made-of) | The register, the depositor's source, devices, custodians and recovery custodians, the tunnel, the receiving node, the other nodes, the offline copy and the outside services |
| 02 | [`d-02-inside-a-node.svg`](../assets/archivesnetworkxyz/d-02-inside-a-node.svg) | [FileSquid's place](../product-vision-archivesnetworkxyz.md#filesquids-place) | The software on a node and the objects in a library |
| 03 | [`d-03-deposit-to-sealed-list.svg`](../assets/archivesnetworkxyz/d-03-deposit-to-sealed-list.svg) | [Core Features](../product-vision-archivesnetworkxyz.md#core-features) | A deposit from upload to signed receipt, then the daily holdings list to a sealed list |
| 04 | [`d-04-replicate-audit-exit.svg`](../assets/archivesnetworkxyz/d-04-replicate-audit-exit.svg) | [Core Features](../product-vision-archivesnetworkxyz.md#core-features) | Pull-only replication, audit and repair, node rebuild, exit, and removal under two signatures |
| 05 | [`d-05-sync.svg`](../assets/archivesnetworkxyz/d-05-sync.svg) | [Sync in outline](../product-vision-archivesnetworkxyz.md#sync-in-outline) | `fsquid sync` between two devices and a node, and how a working set becomes a deposit |

Each diagram also has a PNG rendering beside it, with the same file name and the extension `.png`, 2400 pixels wide, made from the SVG with Inkscape (`inkscape <file>.svg --export-type=png --export-width=2400 -o <file>.png`). The vision embeds the SVG files; the PNG files are for uses that cannot take SVG, and MUST be rendered again whenever their SVG changes.

The diagrams restate the vision and add no requirement. Diagram 05 is marked as a proposed outline, as the section it sits in is.

## Limits

- The vision does not state the order of signing, signature checking and timestamping of a holdings list. Diagram 03 shows sign, check, date; that order is the drafter's reading and is not a decision, and a note under the diagram in the vision says so.
- The hierarchy in diagram 02 is one example. A note under the diagram in the vision says that the vocabulary of aggregate types is open and states the virtual-collection rule.
- The SVG files were produced by a script that is not in the repository. They are edited by hand from here on, like the other illustrations in the folder.
- The root README's "About this project" section was reviewed and needs no change.

## Verification

Each file was rendered to PNG with Inkscape while it was drafted and checked by eye for text that overflowed or collided. The committed PNG of diagram 05, rendered after its last change, was checked the same way.

`xmllint --noout` prints nothing for a well-formed file, so the check ran in a loop that prints a marker for each file that passes, from the repository root:

```bash
for f in resources/assets/archivesnetworkxyz/d-0*.svg; do xmllint --noout "$f" && echo "ok $f"; done
```

Its output:

```text
ok resources/assets/archivesnetworkxyz/d-01-deployment-map.svg
ok resources/assets/archivesnetworkxyz/d-02-inside-a-node.svg
ok resources/assets/archivesnetworkxyz/d-03-deposit-to-sealed-list.svg
ok resources/assets/archivesnetworkxyz/d-04-replicate-audit-exit.svg
ok resources/assets/archivesnetworkxyz/d-05-sync.svg
```

`bash scripts/pre-commit.sh` on the content commit:

```text
checked 367 Markdown files: 0 broken link(s)
✅ All Pre-Commit Hooks Passed! Test scope: docs (21s)
```
