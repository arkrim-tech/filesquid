---
type: Project Standard
title: Semantic Versioning 2.0.0
description: Version number format, increment rules and precedence for releases, packages and API contracts.
resource: https://semver.org/spec/v2.0.0.html
tags:
- versioning
- semver
- releases
- standards
status: stable
generated:
  by: process:kb-synthesizer
  at: '2026-12-11T07:00:00Z'
sources:
- id: semver-spec
  resource: https://semver.org/spec/v2.0.0.html
  title: Semantic Versioning 2.0.0
  author: human:tom-preston-werner
kb-title: Semantic Versioning 2.0.0
source-url: https://semver.org/spec/v2.0.0.html
spec-version: 2.0.0
last-updated: '2026-12-11T07:00:00Z'
domain: Release Management, Standards
---

# Semantic Versioning 2.0.0

**Purpose:** This document defines how a version number is written and when each part of it increases. All AI agents MUST name releases, tag builds and set version fields according to it.[^semver-spec]

**TL;DR:** A version is `MAJOR.MINOR.PATCH`. Raise MAJOR for an incompatible API change, MINOR for functionality added in a backward compatible way, and PATCH for a backward compatible bug fix. A released version never changes.[^semver-spec]

## Mental model

| Question | Answer |
| :--- | :--- |
| What does the number promise? | Whether an upgrade can break a consumer of the public API. |
| What is versioned? | Anything with a declared public API: a product release, a library, a package, an API contract. Each has its own number. |
| Who decides the next number? | The change itself: what it does to the public API decides which part increases. |

## Version format

```
MAJOR.MINOR.PATCH[-PRERELEASE][+BUILD]
```

| Part | Example | Rule |
| :--- | :--- | :--- |
| `MAJOR.MINOR.PATCH` | `1.4.2` | Non-negative integers with no leading zeroes. Each increases numerically (`1.9.0`, then `1.10.0`). (Source: §2) |
| `-PRERELEASE` | `1.0.0-alpha.1` | Optional. Dot-separated identifiers of ASCII letters, digits and hyphens. No identifier is empty, and a numeric one has no leading zeroes. (Source: §9) |
| `+BUILD` | `1.0.0+20130313144700` | Optional build metadata, with the same identifier characters. (Source: §10) |

## Specification rules

The section numbers are those of the specification.[^semver-spec]

| § | Rule |
| :--- | :--- |
| 1 | Software that uses Semantic Versioning MUST declare a public API, in code or in documentation. |
| 2 | A normal version MUST have the form `X.Y.Z`, as in the format table above. |
| 3 | Once a version is released, its contents MUST NOT be modified. Any change MUST be released as a new version. |
| 4 | Major version zero (`0.y.z`) is for initial development. Anything MAY change, and the public API SHOULD NOT be considered stable. |
| 5 | Version `1.0.0` defines the public API. Later increments depend on how that API changes. |
| 6 | PATCH MUST be incremented when a release holds only backward compatible bug fixes. |
| 7 | MINOR MUST be incremented when backward compatible functionality is added to the public API, and when any public API functionality is marked deprecated. PATCH MUST be reset to 0. |
| 8 | MAJOR MUST be incremented when a backward incompatible change is made to the public API. MINOR and PATCH MUST be reset to 0. |
| 9 | A pre-release version MAY be marked by a hyphen and identifiers after PATCH. It has lower precedence than its normal version and signals that the release may be unstable. |
| 10 | Build metadata MAY follow a plus sign. It MUST be ignored when precedence is determined. |
| 11 | Precedence is the order of versions, as in the next section. |

## Precedence (Source: §11)

1. Compare MAJOR, then MINOR, then PATCH, numerically. The first difference decides: `1.0.0 < 2.0.0 < 2.1.0 < 2.1.1`.
2. When those three are equal, a pre-release ranks below the normal version: `1.0.0-alpha < 1.0.0`.
3. Two pre-releases of the same version compare identifier by identifier, left to right:
   - Numeric identifiers compare numerically.
   - Identifiers with letters or hyphens compare in ASCII order.
   - A numeric identifier ranks below a non-numeric one.
   - When all earlier identifiers are equal, the longer list ranks higher.
4. Build metadata never affects the order.

Example: `1.0.0-alpha < 1.0.0-alpha.1 < 1.0.0-alpha.beta < 1.0.0-beta < 1.0.0-beta.2 < 1.0.0-beta.11 < 1.0.0-rc.1 < 1.0.0`.

## Decision table

| The change | Next version from `1.4.2` | From `0.4.2` |
| :--- | :--- | :--- |
| Backward compatible bug fix only | `1.4.3` | `0.4.3` |
| New backward compatible functionality | `1.5.0` | `0.5.0` |
| Public API functionality marked deprecated | `1.5.0` | `0.5.0` |
| Backward incompatible change to the public API | `2.0.0` | `0.5.0` (anything may change before `1.0.0`) |
| First release with a stable public API | not applicable | `1.0.0` |
| Release candidate of the next minor version | `1.5.0-rc.1` | `0.5.0-rc.1` |

## Guidance from the specification's FAQ

- Initial development starts at `0.1.0`, and each later release raises MINOR.[^semver-spec]
- Software that is used in production, or whose users depend on a stable API, should be `1.0.0`.
- A deprecation is documented first and released in a MINOR version. The functionality is removed in a later MAJOR version.
- A backward incompatible change released by mistake in a MINOR version is corrected by a new MINOR version that restores compatibility. The released version is never modified.
- `v1.2.3` is not a semantic version. A tag name MAY be `v1.2.3`; the version is `1.2.3`.

## Agent rules

1. Before assigning a version, name the public API it describes (§1). If none is declared, declare it first.
2. Write every version with all three numbers: `0.2.0`, never `0.2` or `v0.2`.
3. Name a release by its version ("Release 0.2.0"). MUST NOT name releases with letters or ordinals ("Release A", "Release 2").
4. MUST NOT use a PATCH number for a release that adds functionality. `0.0.1` and `0.0.2` are bug-fix numbers below `0.1.0`.
5. While MAJOR is 0, each feature release raises MINOR, and a release that only fixes bugs raises PATCH.
6. From `1.0.0` on, a breaking change to the public API MUST raise MAJOR (§8) and an addition MUST raise MINOR (§7).
7. A version planned for future work is provisional. It is final when the release ships, and it changes if another release ships first or if the work turns out to break the public API.
8. MUST NOT change or re-tag a released version (§3). Ship the correction as a new version.
9. Use a pre-release identifier for a build that precedes a planned release (`0.2.0-rc.1`), never a number of its own.
10. A git tag MAY carry a `v` prefix (`v0.2.0`). Version fields in manifests hold the bare number (`0.2.0`).
11. Give each independently published component its own version. A product release pins the component versions it ships.
12. With [Conventional Commits](./conventional-commits.md), `fix:` maps to PATCH, `feat:` to MINOR, and a `!` breaking change to MAJOR once the version is `1.0.0` or above.

[^semver-spec]: Semantic Versioning 2.0.0
