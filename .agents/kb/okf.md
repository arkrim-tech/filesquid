---
type: Reference
title: Open Knowledge Format (OKF) 0.2 — Technical Reference
description: Agent-facing synthesis of Google OKF v0.2 for producing and consuming knowledge bundles of markdown concepts with provenance, trust, lifecycle, and attested computations.
resource: https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md
tags: [okf, knowledge-bundle, agents, provenance, attestation, markdown]
status: stable
generated:
  by: process:kb-synthesizer
  at: 2026-11-30T18:34:42Z
sources:
  - id: okf-spec-github
    resource: https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md
    title: OKF SPEC.md on GoogleCloudPlatform/knowledge-catalog
  - id: okf-full-spec-v2
    resource: ../../resources/references/okf-full-spec-v2.md
    title: Local OKF v0.2 full specification
kb-title: Open Knowledge Format (OKF) 0.2 — Technical Reference
source-url: https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md
spec-version: "0.2"
last-updated: 2026-11-30T18:34:42Z
domain: Knowledge Representation, Agents, Provenance, Attestation
---

# Open Knowledge Format (OKF) 0.2

**Purpose:** Synthesized reference for AI agents implementing or consuming **OKF v0.2** knowledge corpora. Covers bundle layout, concept frontmatter, provenance/trust/lifecycle, actors, indexes, logs, and Attested Computations. This file is itself a conformant OKF concept (`type` required; optional families present).[^okf-spec-github]

**Version check (2026-11-30):** Upstream [OKF SPEC.md](https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md) and the local snapshot [`resources/references/okf-full-spec-v2.md`](../../resources/references/okf-full-spec-v2.md) are the same document, both headed **Version 0.2**. No newer OKF revision is declared in either source. v0.2 supersedes v0.1.[^okf-full-spec-v2]

**TL;DR:** OKF is a **directory of UTF-8 markdown files with YAML frontmatter**. No schema registry, no central authority, no required SDK. A **Knowledge Bundle** distributes **Concepts** (one `.md` file each). Only always-required frontmatter key is `type`. v0.2 makes five consumer questions first-class: what it was created from (**provenance**), how much to trust it (**trust**), whether it is still true (**freshness**), whether it is current (**lifecycle**), and whether a number was produced the sanctioned way (**attestation**). Every timestamp-valued key is an ISO 8601 datetime with an explicit UTC offset.

---

## Novice Mental Model

| Everyday idea | OKF equivalent |
|---------------|----------------|
| A shippable knowledge package | **Knowledge Bundle** — directory tree of markdown |
| One topic / table / metric / playbook page | **Concept** — single `.md` with frontmatter + body |
| Stable identity of a concept | **Concept ID** — path within bundle, **without** `.md` |
| YAML header | **Frontmatter** — `---` … `---` at file start |
| “Where did this claim come from?” | **sources** + footnote labels = `sources[].id` |
| “Who wrote vs who checked it?” | **generated** vs **verified** (distinct) |
| How much to trust (advisory) | **Trust tier** derived from `verified` actors |
| Is it still current? | **status** + **stale_after** (absolute UTC instant; stale when `now >= stale_after`) |
| Objective facts about a source | **Credibility signals** — `author`, `usage_count`, `last_modified`. No stored score |
| Who performed an action | **Actor** — `<producer>/<version>`, `human:<id>`, or `process:<id>` |
| Relationship beyond the folder tree | Markdown **links** (`/bundle-relative` or relative); kind is prose |
| Directory table of contents | **index.md** (reserved; progressive disclosure) |
| Changelog for a folder | **log.md** (reserved; newest first; day headings `YYYY-MM-DD`) |
| Blessed way to compute a metric | **type: Attested Computation** + executor/attester |
| Code that runs it | **Executor** — `executor.resource`; returns a **receipt** |
| Deterministic check of that run | **Attester** — no LLM; consumer-side; verdict **not** stored |
| Evidence from one run | **Receipt** — field names in `executor.receipt`; runtime only |

**Key insight:** OKF standardizes a **small structural surface** so agent-maintained corpora stay self-describing. It does **not** define taxonomies, storage/query infrastructure, or packaging of executor/attester code. Directory nesting is the implicit parent/child hierarchy; links express every other relationship. (Source: §1, §2)

### Terminology the consumer must not collapse (Source: §2)

| Term | Means |
|------|--------|
| **Source** | One material in `sources` (external or inside the bundle) |
| **Provenance** | The whole `sources` set for a concept |
| **Credibility signal** | A per-source fact (`author`, `usage_count`, `last_modified`). Inferred, never a stored verdict |
| **Trust tier** | Derived only from `verified` actors: `unverified`, `machine-confirmed`, `human-reviewed` |
| **Concept ID** | Bundle path with `.md` removed (`tables/customers`, not `tables/customers.md`) |

---

## Design Goals and Non-Goals (Source: §1)

**Goals**

1. Universal write format for people, agents, and export pipelines.
2. Inform how consumers (agents, UIs, indexes, deterministic code) read and traverse.
3. Enable exchange across systems and organizations.
4. Standardize the few frontmatter fields that make an agent-maintained corpus trustable — without prescribing a runtime.

**Non-goals**

- Fixed taxonomy of concept types.
- Prescribing storage, serving, or query infrastructure.
- Replacing domain schemas (Avro, Protobuf, OpenAPI, …) — OKF **references** them.
- Packaging/invocation standard for executor or attester code — OKF fixes the **interface**, not packaging.

**Readable / parseable / diffable / portable** without bespoke SDKs. (Source: §1 Motivation)

---

## Bundle Structure (Source: §3)

```
path/to/bundle/
  index.md                 # Optional. Progressive disclosure listing
  log.md                   # Optional. Chronological update history
  <concept>.md             # Concept at bundle root
  <subdirectory>/
    index.md
    <concept>.md
    <subdirectory>/
      ...
```

- Directory layout is **domain-independent**; producers organize as they wish. (Source: §3)
- Distribution MAY be: git repo (**recommended**), tarball/zip, or a subdirectory of a larger repo. (Source: §3)

### Reserved filenames (Source: §3.1)

| Filename | Purpose | Rule |
|----------|---------|------|
| `index.md` | Directory listing (§8) | MUST NOT be used as a concept document |
| `log.md` | Update history (§9) | MUST NOT be used as a concept document |

All other `.md` files **are** concept documents. Tags are frontmatter (`tags`), not a separate aggregation file format. (Source: §3.1)

### `references/` convention (Source: §6.3)

Optional naming convention (not required): mirror external material, run instructions, or code as first-class concepts under `references/` (e.g. `references/attesters/revenue.py`). Sources, executors, and attesters commonly point there.

---

## Concept Documents (Source: §4)

Every concept is a UTF-8 markdown file with:

1. YAML frontmatter: opening `---` alone on first line, closing `---` alone on its line.
2. Markdown **body** after frontmatter.

### Required frontmatter (Source: §4.1)

| Key | Rule |
|-----|------|
| `type` | **REQUIRED.** Non-empty short string for routing/filtering/presentation. **Not** centrally registered. Producers SHOULD pick descriptive values; consumers **MUST** tolerate unknown types (treat as generic). |

`type` alone is fully conformant. (Source: §4.1, §11)

Example type values from the spec (illustrative, not a closed enum): `BigQuery Table`, `BigQuery Dataset`, `API Endpoint`, `Metric`, `Playbook`, `Reference`, `Attested Computation`.

### Recommended frontmatter (Source: §4.1)

| Key | Purpose |
|-----|---------|
| `title` | Display name; if omitted, consumers MAY derive from filename |
| `description` | One-line summary for indexes, search, previews |
| `resource` | Canonical URI of the underlying asset; omit for pure abstractions |
| `tags` | YAML list of short strings for cross-cutting categories |

Optional families: provenance / trust / lifecycle (§5); computation fields for Attested Computation (§10).

**Two concept shapes (Source: §4.3–4.4):**

- **Bound to an asset:** set `resource` to the canonical URI (a BigQuery console URL, an API). Body often uses `# Schema` and bundle-relative links for joins.
- **Not bound:** omit `resource` for playbooks, processes, and other abstractions. Identity is the concept file, not an external asset.

`generated.by: human:<id>` on a hand-authored playbook is valid. A machine-written table uses `<producer>/<version>`. Trust tier still comes only from `verified`, not from `generated.by`.

### Extensions (Source: §4.1)

- Producers **MAY** include any additional keys.
- Consumers **SHOULD** preserve unknown keys when round-tripping.
- Consumers **MUST NOT** reject documents with unrecognized fields.

Project KB metadata keys such as `kb-title`, `source-url`, `spec-version` are valid **extensions** under this rule.

### Body conventions (Source: §4.2)

- No required body sections.
- Producers **SHOULD** favor structural markdown (headings, lists, tables, fences) over freeform prose.
- Conventional headings when applicable:

| Heading | Purpose |
|---------|---------|
| `# Schema` | Columns/fields of an asset |
| `# Examples` | Concrete usage, often fenced code |
| `# Computation` | Sanctioned computation for Attested Computation (§10) |

Per-claim attribution uses **markdown footnotes** keyed to `sources[].id`, not a body citations list. (Source: §4.2, §5.1)

---

## Provenance, Trust, and Lifecycle (Source: §5)

All families optional. Absence is meaningful (e.g. unverified ≠ rejected). (Source: §5, §11)

### Timestamp values (Source: §5)

Every **timestamp-valued key** is an ISO 8601 datetime with an **explicit UTC offset**, for example `2026-06-30T14:00:00Z`.

| Key | What it times |
|-----|----------------|
| `generated.at` | Last meaningful change to **this concept’s content** |
| `verified[].at` | When that check happened. “How recently verified” = the **latest** `at` |
| `sources[].last_modified` | When the **source** last changed (not when the concept was written) |
| `usage_window.from` / `.to` | Datetime range that frames `usage_count` |
| `stale_after` | Instant on/after which the concept is stale (`now >= stale_after`) |

`log.md` date headings are the exception: they MUST be calendar dates `YYYY-MM-DD`, not instants. (Source: §9)

Do not write `stale_after`, `last_modified`, or `usage_window` as bare `YYYY-MM-DD`.

### Provenance: `sources` (Source: §5.1)

```yaml
sources:
  - id: ga4-schema
    resource: https://developers.google.com/analytics/bigquery/export-schema
    title: GA4 BigQuery Export schema
    author: team:ga4-docs
    usage_count: 5000
    last_modified: 2026-05-30T00:00:00Z
usage_window: { from: 2026-06-01T00:00:00Z, to: 2026-06-30T00:00:00Z }
```

| Field | Requirement | Notes |
|-------|-------------|--------|
| `resource` | **REQUIRED** within each entry | Absolute URL, bundle-relative `/…` path, path into `references/`, **or** a non-path **scope descriptor** (e.g. `all queries in BigQuery project X`, `dashboards/exec-revenue`) |
| `id` | Optional; **SHOULD** when body cites source | Stable join key for footnotes |
| `title` | Optional | Human label |
| `author` | Optional credibility signal | Authority of the source. Spec examples use `team:<id>` as well as §7 actor forms. Trust tiers do **not** read `author` |
| `usage_count` | Optional | Exercises of `resource` over `usage_window` |
| `last_modified` | Optional | Source recency as a UTC datetime (≠ `generated.at`) |
| `usage_window` | Sibling of the `sources` list, or per-entry override | `{ from, to }` **datetimes** framing every `usage_count` unless an entry overrides it |

**`usage_count` semantics (Source: §5.1):**

- Single artifact: that artifact’s own exercise count (dashboard views, query executions, page reads).
- Scope descriptor: how many exercises **inside that scope** touch the concept.
- Comparable only as alive-vs-dead, order of magnitude, or against the **same source’s history**. A scheduled query’s runs and a human’s dashboard views are not the same weight.
- Consumers SHOULD read it as **liveness and trend**, not as a score. OKF stores no credibility score: a score is subjective, unportable, and goes stale.

**Lineage:** Through markdown links and `resource` pointing at other concepts — no dedicated `derived_from` in v0.2. When `resource` points at another OKF concept, a consumer MAY recurse into that concept’s `sources` and let credibility propagate. External leaves carry only their own signals. Explicit external `derived_from` and data lineage are out of scope. (Source: §5.1)

**Per-claim attribution:**

```markdown
The `events_` table is sharded daily as `events_YYYYMMDD`.[^ga4-schema]

[^ga4-schema]: GA4 BigQuery Export schema
```

Footnote **label** = `sources[].id`. Resolve attribution via the matching entry, not footnote prose. Prefer stable `id` over positional `sources[0]` (agents reorder lists). (Source: §5.1)

### Trust: `generated` and `verified` (Source: §5.2)

Kept distinct: who wrote ≠ who confirmed.

```yaml
generated: { by: reference_agent/gemini-2.5-pro, at: 2026-06-20T22:53:05Z }

verified:
  - { by: human:jdoe, at: 2026-06-25T09:00:00Z }
  - { by: process:finance-nightly, at: 2026-06-26T02:00:00Z }

# Bare mapping MUST be treated as a one-element list:
verified: { by: human:jdoe, at: 2026-06-25T09:00:00Z }
```

| Field | Rule |
|-------|------|
| `generated.by` | **REQUIRED** within `generated`. Actor (§7) |
| `generated.at` | UTC datetime of last meaningful content change. Use it to tell a recent edit from a stale fact |
| `verified` | List of `{ by, at }` events; bare mapping ≡ one-element list. Multiple entries = independent checks (human sign-off **and** a nightly process) |
| Recency of verification | The **latest** `verified[].at`, not `generated.at` |
| Independence | Content can change without re-verify; can re-verify without regenerate |

### Trust tiers (Source: §5.3) — **derived by consumer**, not stored

| Condition | Tier |
|-----------|------|
| No `verified` key | `unverified` |
| `verified` only by non-`human:` actors | `machine-confirmed` |
| Any `verified` by `human:<id>` | `human-reviewed` |

Advisory only — **not** access control. Missing trust frontmatter is still consumable; consumers **MUST NOT** reject. (Source: §5.3, §11)

### Lifecycle: `status` (Source: §5.4)

```yaml
status: stable   # draft | stable | deprecated
```

| Value | Meaning |
|-------|---------|
| `draft` | Not yet reviewed; possibly incomplete |
| `stable` | Ready for consumption |
| `deprecated` | Kept for links/history; no longer current |

**Absent `status` ⇒ `stable`.** (Source: §5.4)

### Lifecycle: `stale_after` (Source: §5.5)

```yaml
stale_after: 2026-09-23T00:00:00Z   # stale on/after this instant
```

Optional absolute **instant**. The concept is stale when `now >= stale_after`. An instant, not a relative TTL, so the check does not depend on when the file was read. (Source: §5.5)

---

## Cross-Linking and Paths (Source: §6)

### Links (Source: §6.1)

| Form | Example | Notes |
|------|---------|--------|
| Absolute (bundle-relative) | `[customers](/tables/customers.md)` | **Recommended**; stable when files move within a subdir |
| Relative | `[neighbor](./other.md)` | Standard markdown relative path |

- A link asserts a relationship **beyond** the implicit parent/child directory tree. The kind (parent/child, references, joins-with, depends-on) is **prose**, not typed link metadata.
- Graph consumers typically treat links as directed **untyped** edges.
- Consumers **MUST** tolerate broken links. A missing target is not malformed; it may be knowledge not written yet. (Source: §6.1)

### Path-valued fields (Source: §6.2)

Apply to: `resource`, `sources[].resource` (unless it is a scope descriptor), `computation`, `executor.resource`, `attester.resource`.

Each accepts:

1. Absolute URL (`https://…`)
2. Bundle-relative path starting with `/`
3. Relative path (`../computations/revenue.md`)

---

## Actor Convention (Source: §7)

| Pattern | Use |
|---------|-----|
| `<producer>/<version>` | Agents/tools, e.g. `reference_agent/gemini-2.5-pro` |
| `human:<id>` | Person, e.g. `human:jdoe` |
| `process:<id>` | Automated process, e.g. `process:finance-nightly` |

Trust classification keys off the `human:` prefix on **`verified` actors** — producers **MUST** use it for hand-authored or human-confirmed content. `sources[].author` is an authority signal on the source; spec examples also use `team:<id>` (`team:ga4-docs`, `team:finance-fpa`). Do not treat `author` as a trust-tier input. (Source: §5.1, §7)

---

## Index Files (Source: §8)

- `index.md` MAY appear in any directory (including bundle root).
- **No frontmatter**, except bundle-root `index.md` MAY have `okf_version` only (§12).
- Body: sections under headings; bullet entries:

```markdown
# Section / Group Heading

* [Title 1](relative-url-1) - short description of item 1
* [Subdirectory](subdir/) - short description of the subdirectory
```

- Entries SHOULD include the linked concept’s `description`.
- Producers MAY auto-generate; consumers MAY synthesize when missing. (Source: §8)

---

## Log Files (Source: §9)

- `log.md` MAY appear at any hierarchy level for that scope’s history.
- Flat list, **newest first**, date headings **MUST** be ISO 8601 `YYYY-MM-DD`:

```markdown
# Directory Update Log

## 2026-05-22
* **Update**: Added … [Customer Metrics](/tables/customer-metrics.md).
* **Creation**: Established …

## 2026-05-15
* **Initialization**: Created foundational directory structure.
```

Leading bold words (`**Update**`, `**Creation**`, `**Deprecation**`) are convention, not required. (Source: §9)

---

## Attested Computations (Source: §10)

**Problem:** Provenance answers “where did this claim come from?”; attestation answers “was this number produced the way we said it must be?” OKF records the computation and check interface; it does **not** execute anything. (Source: §10)

### Standalone concept (Source: §10.1)

- `type: Attested Computation` is its **own** concept.
- Metrics and tables **link** to it with normal markdown links. They do not embed the sanctioned SQL.
- Three reasons it is not a list inside another concept:
  1. **`runtime` defines what `parameters` mean.** The same `{ name, type, required }` entry is a SQL bind variable (`bigquery`, `@year`), a dbt var (`{{ var('year') }}`), or a Python argument, depending on `runtime`.
  2. **One computation, many consumers.** A metric, a dashboard concept, and a report can link the same file.
  3. **Trust is per computation.** `verified`, `stale_after`, and one `attester` describe one figure. Revenue, profit, and margin are three concepts, not three entries in one frontmatter.

### Contract fields (Source: §10.2)

In addition to §5 families:

| Field | Requirement | Role |
|-------|-------------|------|
| `runtime` | **REQUIRED** for this type | How to run, and therefore how parameters bind. Examples (not a registry): `bigquery`, `postgres`, `dbt`, `python`, `Looker` |
| `parameters` | List of `{ name, type, required }` | The only holes an agent may fill. `type` values in the spec (`integer`, `string`) are illustrative |
| `computation` | Optional path (§6.2) | External computation file. Absent ⇒ the body `# Computation` fence **is** the computation |
| `executor` | `resource` + `receipt` | `resource` is run instructions or code (an agent or deterministic consumer follows it). `receipt` is the **list of field names** a run must return, e.g. `[job_id, executed_sql, result]` or `[run_id, compiled_sql, result]` |
| `attester` | `resource` | Deterministic code (**no LLM**) that takes a receipt and returns a verdict. Meant to run **consumer-side** |

Packaging behind `resource` (Skill, script, container) is out of scope. OKF does **not** define receipt or verdict wire formats, an attester ABI, or sandboxing (§12). `executor.receipt` names fields; it is not a JSON Schema. Do not invent a normative receipt document and store it in the bundle. (Source: §10.2, §1, §12)

### Minimal Attested Computation shape (Source: §10.2–10.3)

Frontmatter (contract):

```yaml
type: Attested Computation
title: Revenue for fiscal year
description: Recognized revenue for a fiscal year, per Finance's definition.
status: stable
runtime: bigquery
parameters:
  - { name: year, type: integer, required: true }
executor:
  resource: references/skills/run-on-bq.md
  receipt: [job_id, executed_sql, result]
attester:
  resource: references/attesters/revenue.py
generated: { by: reference_agent/gemini-2.5-pro, at: 2026-06-20T22:53:05Z }
verified: { by: human:jdoe, at: 2026-06-25T09:00:00Z }
stale_after: 2026-09-23T00:00:00Z
sources:
  - id: rev-policy
    resource: https://wiki.example.com/finance/revenue-recognition
    title: Revenue recognition policy
```

Body (inline form under conventional heading):

- Heading: `# Computation`
- One fenced code block holding the sanctioned SQL/dbt/python (agent must not edit this text)
- Example body SQL: `SELECT SUM(amount) AS revenue FROM finance.recognized_revenue WHERE fiscal_year = @year`

**Computation delivery (Source: §10.3)**

1. **Inline:** one fenced block under `# Computation`. Best when the computation is short and reviewed next to the contract.
2. **File:** set `computation:` to a §6.2 path and omit the body fence. Best for a long or generated computation, or a file already shared with non-OKF tooling.

```yaml
runtime: bigquery
computation: references/computations/lib/revenue.sql
parameters:
  - { name: year, type: integer, required: true }
```

**Hard agent rule:** The agent MAY only supply **values** for declared `parameters`. It **MUST NOT** author or edit the computation. The consumer binds those values into the executable artifact. The attester independently re-derives the same binding and compares it to the **expanded, compiled** artifact in the receipt (`executed_sql`, `compiled_sql`). A rewritten query, a swapped computation file, or a mutated dependency fails that check. The parameter-only surface is what makes the check mechanical. (Source: §10.3)

### Consumer flow — informative (Source: §10.5)

Runtime artifacts (**receipt**, verdict) are **not** stored in the bundle.

1. **Discover** `type: Attested Computation` (a frontmatter signal that can be lifted into `index.md`), or follow a link from a concept that uses the value.
2. **Load** the contract from frontmatter and the computation from the `# Computation` fence or the `computation` file.
3. **Parameterize** with declared parameters only.
4. **Execute** via the executor. The receipt’s fields are exactly `executor.receipt`.
5. **Attest** on the consumer side:
   - **Provenance of the run:** the computation that ran equals the sanctioned computation bound with the claimed parameters (not agent-authored SQL).
   - **Fidelity:** the displayed value matches the receipt’s authoritative source, re-read by job id, not copied from the agent’s prose.
6. **Gate:** refuse a failing attestation; warn or refuse when `now >= stale_after`. On success, surface the verdict (for example a link to the job log).

### Verification vs attestation (Source: §10.6)

| Mechanism | Confirms | When | Stored in bundle? |
|-----------|----------|------|-------------------|
| `verified` | Definition matches policy | Doc-level, slow | **Yes** |
| Attestation | One run used the sanctioned computation | Per-call, runtime | **No** |

Both needed: stale definition can still attest; fresh verification still requires per-run attestation. (Source: §10.6)

---

## Conformance Checklist (Source: §11)

A bundle is **conformant OKF v0.2** if:

1. Every non-reserved `.md` file has a **parseable YAML frontmatter** block.
2. Every frontmatter has a **non-empty `type`**.
3. Every present reserved file (`index.md`, `log.md`) follows §8 / §9 structure.

When optional families are present, producers **SHOULD** follow §5–§10. Consumers:

| Rule | Strength |
|------|----------|
| Treat bare `verified` mapping as one-element list | **MUST** |
| Not reject for missing optional families | **MUST NOT** reject |
| Derive trust tiers and staleness only from specified fields | **SHOULD** |
| Surface, not silently drop, failing attestation | **SHOULD** |

Consumers **MUST NOT** reject a bundle because of:

- Missing optional frontmatter
- Unknown `type` values
- Unknown additional frontmatter keys
- Broken cross-links
- Missing `index.md` files

---

## Versioning (Source: §12)

- Spec version **0.2** (current). Revisions are `<major>.<minor>`.
- **Minor:** backward-compatible additions (optional fields, conventional headings).
- **Major:** breaking (rename required fields, change reserved filenames).
- v0.2 is published as a **minor** bump, plus two deliberate breaks in §13. A v0.1 bundle stays consumable under those fallbacks. Omitting every additive v0.2 key yields a plain v0.1 concept. (Source: §13)
- Bundles MAY declare target with root `index.md` frontmatter only:

```yaml
---
okf_version: "0.2"
---
```

- Consumers that do not understand the declared version **SHOULD** attempt best-effort consumption, not refuse.

### Deferred to future revisions (Source: §12)

- Receipt and verdict **wire formats**, and the attestation lifecycle around a run. Field names in `executor.receipt` are in scope; bytes on the wire are not.
- Attester ABI, portability, and sandboxing (expected alongside serving and Skills).
- Attestation caching.
- Semantic-layer templates (Looker, dbt) where the attester comparison moves from SQL equality to **model-and-binding** equality. Until that revision, dbt still attests on `compiled_sql`.

---

## Changes from v0.1 (Source: §13)

### Breaking (with v0.2 consumer fallbacks)

| v0.1 | v0.2 | Consumer fallback |
|------|------|-------------------|
| `timestamp` (e.g. `'2026-05-28T22:53:05+00:00'`) | `generated.at` inside `generated: { by, at }` | MAY use legacy `timestamp` only when `generated` is absent |
| Body `# Citations` URL list | Frontmatter `sources` + footnote ids | SHOULD read `sources`; MAY still parse a legacy `# Citations` list |

### Additive

- `sources` + credibility signals + `usage_window`
- `generated`, `verified`, `status`, `stale_after`
- Type `Attested Computation` + `runtime`, `parameters`, `computation`, `executor`, `attester`
- Body heading `# Computation`
- Actor convention (§7)

Everything else (bundle structure, reserved names, required `type`, recommended title/description/resource/tags, linking, index/log, permissive conformance) carried forward. (Source: §13.2)

---

## Architecture: Bundle Graph

```mermaid
flowchart TB
    subgraph bundle [Knowledge Bundle]
        Index[index.md optional]
        Log[log.md optional]
        Metric[Concept type Metric]
        AC[Concept type Attested Computation]
        Refs[references/ convention]
    end

    Metric -->|markdown link| AC
    AC -->|executor.resource| Refs
    AC -->|attester.resource| Refs
    Metric -->|sources footnotes| Sources[(sources frontmatter)]
    AC -->|runtime parameters| Exec[Executor run - outside bundle]
    Exec -->|receipt not stored| Attest[Attester verdict - outside bundle]
```

---

## Agent Implementation Rules

1. **Write conformant concepts:** every concept `.md` gets YAML frontmatter with non-empty `type`. Never name concepts `index.md` or `log.md`.
2. **Prefer structural bodies** and bundle-relative links starting with `/` for stable graphs.
3. **Record provenance** with `sources` + footnote `id`s when claims derive from materials; do not invent a citations body list for new content.
4. **Split write vs confirm:** set `generated` when content changes; append `verified` only when something actually checked against sources/resource.
5. **Use actor prefixes correctly** so trust tiers work (`human:` for people).
6. **Default lifecycle:** omit `status` only when `stable` is intended. Set `stale_after` as an absolute UTC instant (`2026-09-23T00:00:00Z`) for facts that expire. Stale means `now >= stale_after`.
7. **Never reject** optional-field absence, unknown types, extra keys, or broken links when consuming. Other constraints are soft guidance.
8. **Normalize `verified`:** bare mapping → one-element list before processing. Trust tier uses actor prefixes on that list only.
9. **Attested numbers:** put SQL/dbt/python in `Attested Computation` concepts; narrative Metrics **link** to them. Agents only fill `parameters`. The attester compares the receipt’s expanded SQL (`executed_sql` / `compiled_sql`) to the sanctioned binding.
10. **Do not persist receipts or verdicts** in the bundle. Do not invent a receipt wire schema; `executor.receipt` is a list of field names.
11. **v0.1 interop:** if `generated` is absent, MAY read legacy `timestamp` as the content time. SHOULD read `sources`; MAY still parse `# Citations`.
12. **This KB file:** uses OKF `type: Reference` plus project extension keys (`kb-title`, `source-url`, …) — valid under §4.1 extensions.

### Success criteria for an OKF writer/reader

| Check | Pass condition |
|-------|----------------|
| Concept parse | Frontmatter YAML parses; `type` non-empty |
| Reserved files | `index.md` / `log.md` never treated as concepts; structure matches §8/§9 if present |
| Links | Broken targets do not fail the bundle |
| Trust | Tiers computed only from `verified` + actor prefixes |
| Staleness | `now >= stale_after` when the instant is set |
| Timestamps | `generated.at`, `verified[].at`, `last_modified`, `usage_window`, `stale_after` are UTC datetimes; log headings stay `YYYY-MM-DD` |
| Attestation | Parameters-only binding; attester compares expanded `executed_sql` / `compiled_sql`; failing attestation is surfaced |
| Conformance | Soft guidance only beyond §11 hard rules |

---

## Worked Pattern: Income Statement, v0.1 to v0.2 (Source: Appendix A)

**Do not write new bundles in the v0.1 shape.** That shape is one `Metric` whose body holds both SQL snippets in prose (so an agent can rewrite them), a `# Citations` URL list, and a single `timestamp: '2026-05-28T22:53:05+00:00'`. Placeholders like `<year>` are not declared `parameters`.

v0.2 splits each figure into its own computation. The narrative only links them. Full documents are in the local spec appendix; the consumer-relevant contrast is:

```
bundles/finance/
  metrics/income-statement.md          # type: Metric — narrates, links both
  computations/revenue.md              # Attested Computation, runtime: bigquery
  computations/profit.md               # Attested Computation, runtime: dbt
  references/skills/run-on-bq.md
  references/skills/run-dbt.md
  references/attesters/sql-equality.py
  references/attesters/dbt-binding.py
```

| | Narrative | Revenue | Gross profit |
|--|-----------|---------|----------------|
| `type` | `Metric` | `Attested Computation` | `Attested Computation` |
| Role | Links both figures; does not hold SQL | Sanctioned BigQuery SQL | Sanctioned dbt model |
| `parameters` | — | `year: integer` required | `year: integer`, `segment: string`, both required |
| `executor.receipt` | — | `job_id`, `executed_sql`, `result` | `run_id`, `compiled_sql`, `result` |
| `attester.resource` | — | `references/attesters/sql-equality.py` | `references/attesters/dbt-binding.py` |
| `verified` | `human:ahormati` | `human:ahormati` → **human-reviewed** | `process:finance-nightly` only → **machine-confirmed** |
| `stale_after` | `2026-12-31T00:00:00Z` | `2026-12-31T00:00:00Z` (fresh in the example) | `2026-06-15T00:00:00Z` (already past; still `status: stable`) |
| `sources` | `fpa-handbook` | Policy plus a dashboard source with `usage_count: 5000` and a shared `usage_window` | `cost-alloc` only |

- Trust and staleness live **on each computation**, not only on the narrative. One consumer therefore reaches two verdicts.
- Revenue’s dashboard source shows credibility signals (`author: team:finance-fpa`, `usage_count`, `last_modified`) and a bundle-level `usage_window` of `{ from: 2026-06-01T00:00:00Z, to: 2026-06-30T00:00:00Z }`.
- A concept can be `status: stable` and still be past `stale_after`. Deprecation and staleness are different fields.
- Co-location under `computations/` (with its own `index.md`) is a directory choice, not a frontmatter requirement. (Source: §10.4, Appendix A)

---

## Related Resources

| Resource | Role |
|----------|------|
| [OKF SPEC.md](https://github.com/GoogleCloudPlatform/knowledge-catalog/blob/main/okf/SPEC.md) | Upstream normative source (Version 0.2) |
| [`resources/references/okf-full-spec-v2.md`](../../resources/references/okf-full-spec-v2.md) | Local full text, including Appendix A |
| [.agents/kb/agent-skills-1.0.md](./agent-skills-1.0.md) | Agent Skills packaging (may back `executor.resource`) |

---

## Quick Decision Table

| Question | Answer (OKF v0.2) |
|----------|-------------------|
| What’s the unit of knowledge? | One concept = one `.md` file |
| What’s always required? | Non-empty frontmatter `type` |
| Can I add custom frontmatter? | Yes; consumers must not reject |
| How do I cite a claim? | `sources` + footnote label = `sources[].id` |
| How is trust stored? | Events in `verified`; tier is **derived** from the `human:` prefix |
| What times a source? | `last_modified` plus optional `usage_count` over `usage_window` (UTC datetimes) |
| Default status? | `stable` if omitted |
| When is it stale? | `now >= stale_after` (UTC instant). Independent of `status` |
| How do paths work? | URL, `/bundle-root…`, or relative. Scope descriptors are not paths |
| Reserved names? | `index.md`, `log.md` only |
| Where is computation defined? | `Attested Computation` body fence or `computation` path |
| May agents invent SQL? | **MUST NOT** — parameter values only |
| Are receipts in git? | **No** — runtime only. Wire format is deferred |
| Latest OKF version? | **0.2** |
| v0.1 `timestamp`? | Prefer `generated.at`; MAY fall back only if `generated` is absent |

[^okf-spec-github]: OKF SPEC.md on GoogleCloudPlatform/knowledge-catalog (Version 0.2)
[^okf-full-spec-v2]: Local snapshot `resources/references/okf-full-spec-v2.md`, same Version 0.2 text
