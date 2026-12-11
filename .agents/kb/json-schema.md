---
type: Reference
title: JSON Schema 2020-12 — Technical Reference
description: Agent-facing synthesis of the json-schema.org documentation for writing, reading, and validating JSON Schema (dialect 2020-12), with draft-by-draft differences.
resource: https://json-schema.org/docs
tags: [json-schema, validation, json, schema, dialect-2020-12, meta-schema, vocabulary]
status: stable
generated:
  by: claude/claude-fable-5-2
  at: 2026-12-09T15:00:00Z
stale_after: 2027-06-09T00:00:00Z
sources:
  - id: js-docs
    resource: https://json-schema.org/docs
    title: JSON Schema documentation home
  - id: js-overview
    resource: https://json-schema.org/overview/what-is-jsonschema
    title: What is JSON Schema?
  - id: js-learn
    resource: https://json-schema.org/learn
    title: Get Started (step-by-step guide, basics, examples)
  - id: js-glossary
    resource: https://json-schema.org/learn/glossary
    title: JSON Schema glossary
  - id: js-reference
    resource: https://json-schema.org/understanding-json-schema
    title: Understanding JSON Schema (reference, keywords index, structuring)
  - id: js-spec
    resource: https://json-schema.org/specification
    title: JSON Schema Specification page (2020-12)
  - id: js-spec-links
    resource: https://json-schema.org/specification-links
    title: Specification links (all published drafts)
  - id: js-release-2020-12
    resource: https://json-schema.org/draft/2020-12/release-notes
    title: 2020-12 release notes (changes from 2019-09)
kb-title: JSON Schema 2020-12 — Technical Reference
source-url: https://json-schema.org/docs
spec-version: "2020-12"
last-updated: 2026-12-09T15:00:00Z
domain: Data Validation, Schema Languages, API Contracts
---

# JSON Schema 2020-12

**Purpose:** Synthesized reference for AI agents that author, read, or validate **JSON Schema**. It covers schema basics, every keyword in the 2020-12 dialect grouped by vocabulary, type-specific rules, composition, conditionals, schema identification and referencing, dialects and meta-schemas, and the differences between drafts. This file is a conformant OKF v0.2 concept (`type` present; provenance, trust, and lifecycle families included).[^js-docs]

**Version check (2026-12-09):** The Specification page names **2020-12** as the current version and **2019-09** as the previous one.[^js-spec] The next version is listed as an unreleased work in progress with its identifiers still to be decided.[^js-spec-links] `stale_after` is set six months out for that reason.

**Scope note:** This reference covers JSON Schema, not JSON-LD. The two are unrelated specifications.

**TL;DR:** JSON Schema is a declarative language for describing the structure and constraints of JSON data.[^js-overview] A schema is itself JSON: an **object** of keywords, or the booleans `true` (accept everything) and `false` (accept nothing).[^js-learn] The language alone does nothing; a **validator** takes a schema plus an instance and returns a result.[^js-overview] Declare the dialect with `$schema`, identify the schema with `$id`, constrain with `type` and type-specific keywords, compose with `allOf` / `anyOf` / `oneOf` / `not`, and reuse with `$ref` + `$defs`. Most keywords are **permissive by default**: unlisted properties and extra array items are allowed unless you close them off.

---

## Novice Mental Model

| Everyday idea | JSON Schema equivalent |
|---------------|------------------------|
| The rulebook | **Schema** — a JSON object or boolean describing instances |
| The data being checked | **Instance** |
| One rule in the rulebook | **Keyword** — a property of a schema object |
| A rulebook inside a rulebook | **Subschema** — whether a value is one depends on the keyword above it |
| Which edition of the rules | **Dialect**, declared by `$schema` |
| The rulebook that checks rulebooks | **Meta-schema** |
| A reusable group of rules | **Vocabulary** |
| The schema's name | `$id` — an absolute URI, not necessarily fetchable |
| "Use that other rulebook here" | `$ref` |
| A drawer of reusable parts | `$defs` |
| Notes that don't affect pass/fail | **Annotations** (`title`, `description`, `default`, …) |
| Software that runs the check | **Tooling** (older term: implementation) |
| Pass/fail plus details | **Validation result** |

(Source: glossary)[^js-glossary]

**Key insight:** A keyword only constrains the instance type it is about. `minLength` on a number, or `properties` on a string, is silently irrelevant. Pair type-specific keywords with `type` when you mean to restrict the type.

### Terminology an agent must not collapse (Source: glossary)[^js-glossary]

| Term | Means |
|------|-------|
| **Draft** | A finished, released version of the specification. Not a preliminary text |
| **Dialect** | The keyword set and semantics a schema is evaluated under; each release is a new dialect |
| **Vocabulary** | A related group of keywords with its own specification, reusable across dialects |
| **Meta-schema** | A schema for schemas; its identifier is what `$schema` holds |
| **Normative** | Sets standardized behaviour. The docs site and its glossary are informational; the specification is normative |

---

## Documentation Map (Source: docs home)[^js-docs]

| Section | URL | Use it for |
|---------|-----|-----------|
| Introduction | https://json-schema.org/overview/what-is-jsonschema | Definition, benefits, history |
| Get Started | https://json-schema.org/learn | First schema, glossary, examples, interactive tour |
| Guides | https://json-schema.org/learn/guides | Implementer material |
| Reference | https://json-schema.org/understanding-json-schema | Keyword-by-keyword behaviour |
| Specification | https://json-schema.org/specification | Normative documents, meta-schemas, release notes |
| Tools | https://json-schema.org/tools | Validators and other tooling |

Reference sub-pages:[^js-reference]

| Topic | URL |
|-------|-----|
| Keyword index | https://json-schema.org/understanding-json-schema/keywords |
| Basics | https://json-schema.org/understanding-json-schema/basics |
| Types | https://json-schema.org/understanding-json-schema/reference/type |
| String | https://json-schema.org/understanding-json-schema/reference/string |
| Regular expressions | https://json-schema.org/understanding-json-schema/reference/regular_expressions |
| Numeric | https://json-schema.org/understanding-json-schema/reference/numeric |
| Object | https://json-schema.org/understanding-json-schema/reference/object |
| Array | https://json-schema.org/understanding-json-schema/reference/array |
| Boolean | https://json-schema.org/understanding-json-schema/reference/boolean |
| Null | https://json-schema.org/understanding-json-schema/reference/null |
| Dialect and vocabulary declaration | https://json-schema.org/understanding-json-schema/reference/schema |
| Enumerated and constant values | https://json-schema.org/understanding-json-schema/reference/generic |
| Annotations | https://json-schema.org/understanding-json-schema/reference/annotations |
| Comments | https://json-schema.org/understanding-json-schema/reference/comments |
| Conditionals | https://json-schema.org/understanding-json-schema/reference/conditionals |
| Composition (overview) | https://json-schema.org/understanding-json-schema/reference/composition |
| Boolean combination | https://json-schema.org/understanding-json-schema/reference/combining |
| Non-JSON data in strings | https://json-schema.org/understanding-json-schema/reference/non_json_data |
| Structuring a complex schema | https://json-schema.org/understanding-json-schema/structuring |

The keyword index links each keyword to an external site, Learn JSON Schema (https://www.learnjsonschema.com/2020-12/), which the reference describes as maintained by TSC members.[^js-reference]

---

## Schema Basics (Source: basics)[^js-learn]

| Schema | Behaviour |
|--------|-----------|
| `{}` | Accepts any JSON value |
| `true` | Accepts any JSON value |
| `false` | Rejects every JSON value |
| `{ "type": "string" }` | Accepts strings only |

- `$schema` is optional but recommended. Use a specific version URI.
- `$id` is recommended. Prefer a URL on a domain you control.
- Boolean schemas and `$id` arrived in Draft 6. Draft 4 spelled the identifier keyword `id`.

# Examples

A minimal, well-formed 2020-12 schema:

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://example.com/schemas/invoice",
  "title": "Invoice",
  "description": "A billing record sent to a customer.",
  "type": "object",
  "properties": {
    "number":   { "type": "string", "pattern": "^INV-[0-9]{6}$" },
    "total":    { "type": "number", "exclusiveMinimum": 0 },
    "currency": { "enum": ["EUR", "USD", "GBP"] },
    "lines": {
      "type": "array",
      "minItems": 1,
      "items": { "$ref": "#/$defs/line" }
    }
  },
  "required": ["number", "total", "currency"],
  "additionalProperties": false,
  "$defs": {
    "line": {
      "type": "object",
      "properties": {
        "sku": { "type": "string" },
        "qty": { "type": "integer", "minimum": 1 }
      },
      "required": ["sku", "qty"]
    }
  }
}
```

### Authoring order used by the official walkthrough (Source: step-by-step guide)[^js-learn]

1. Top-level declaration: `$schema`, `$id`, `title`, `description`, `type`.
2. Add `properties`, each with a `description` and `type`.
3. Add value constraints, then list mandatory names in `required`.
4. Add optional properties by leaving them out of `required`.
5. Nest objects with their own `properties` and `required`.
6. Split shared structures into a separate schema with its own `$id`, and point at it with `$ref`.
7. Run a validator from the Tools page against a schema and an instance.

---

## Keyword Index by Vocabulary (Source: keywords index)[^js-reference]

The 2020-12 dialect has 58 indexed entries (`format` is listed twice, once per format vocabulary).

| Vocabulary | Keywords |
|------------|----------|
| **Core** | `$schema`, `$id`, `$ref`, `$anchor`, `$dynamicRef`, `$dynamicAnchor`, `$defs`, `$vocabulary`, `$comment` |
| **Applicator** | `properties`, `patternProperties`, `additionalProperties`, `propertyNames`, `dependentSchemas`, `items`, `prefixItems`, `contains`, `allOf`, `anyOf`, `oneOf`, `not`, `if`, `then`, `else` |
| **Unevaluated** | `unevaluatedProperties`, `unevaluatedItems` |
| **Validation** | `type`, `enum`, `const`, `minLength`, `maxLength`, `pattern`, `minimum`, `maximum`, `exclusiveMinimum`, `exclusiveMaximum`, `multipleOf`, `required`, `dependentRequired`, `minProperties`, `maxProperties`, `minItems`, `maxItems`, `uniqueItems`, `minContains`, `maxContains` |
| **Format Annotation** | `format` (annotation; default) |
| **Format Assertion** | `format` (assertion; opt-in) |
| **Content** | `contentEncoding`, `contentMediaType`, `contentSchema` |
| **Meta-Data** | `title`, `description`, `default`, `examples`, `deprecated`, `readOnly`, `writeOnly` |

---

## Types (Source: type reference)[^js-reference]

| `type` value | Accepts |
|--------------|---------|
| `string` | Unicode text |
| `number` | Any numeric value, integral or not, including exponent notation |
| `integer` | Integral values. `1.0` passes because it equals `1` |
| `object` | JSON objects |
| `array` | JSON arrays |
| `boolean` | Only `true` and `false`. `1`, `0`, and `"true"` fail |
| `null` | The `null` value |

- **Single string:** the instance must be that type. `"42"` is not a number.
- **Array of strings:** the instance passes if it matches any listed type, e.g. `{ "type": ["string", "null"] }`.
- JSON has no separate integer and float types; `integer` is a JSON Schema distinction based on value.

### String (Source: string, regular expressions)[^js-reference]

| Keyword | Rule |
|---------|------|
| `minLength`, `maxLength` | Non-negative numbers bounding string length |
| `pattern` | ECMA-262 regular expression. **Unanchored**: it passes if the expression matches anywhere |
| `format` | Semantic hint such as `date-time` or `email`. Annotation by default (see below) |

Always wrap patterns in `^…$` unless a partial match is intended.

**Regular expression subset to stay inside.** Full ECMA-262 is not widely supported, so the reference recommends this portable subset:

| Feature | Tokens |
|---------|--------|
| Literals | Any Unicode character matching itself |
| Wildcard | `.` (any character except line breaks) |
| Anchors | `^`, `$` |
| Grouping, alternation | `(…)`, `|` |
| Character classes | `[abc]`, `[a-z]`, `[^abc]`, `[^a-z]` |
| Quantifiers | `+`, `*`, `?`, `{x}`, `{x,y}`, `{x,}` |
| Lazy quantifiers | `+?`, `*?`, `??`, `{x,y}?`, `{x,}?` |
| Lookahead | `(?=x)`, `(?!x)` |
| Escapes | Standard ones only (`\n`, `\r`, `\t`) |

Avoid flags and modifiers, avoid assumptions about what counts as a line break, and remember that backslashes are doubled inside JSON strings (`"^\\d+$"` in the file is `^\d+$` to the engine).

**`format`.** By default `format` is an annotation and does not change the validation outcome; a validator may be configured to assert it.[^js-reference] In 2020-12 this choice is expressed through two vocabularies: `format-annotation` (default, required by the standard meta-schema) and `format-assertion`.[^js-release-2020-12]

Formats the reference tags with the draft that introduced them:[^js-reference]

| Introduced | Formats |
|-----------|---------|
| Draft 6 | `uri-reference`, `uri-template`, `json-pointer` |
| Draft 7 | `time`, `date`, `idn-email`, `idn-hostname`, `iri`, `iri-reference`, `relative-json-pointer`, `regex` |
| 2019-09 | `duration`, `uuid` |

Earlier formats such as `date-time`, `email`, `hostname`, `ipv4`, `ipv6`, and `uri` predate those tags.

### Numeric (Source: numeric)[^js-reference]

| Keyword | Rule |
|---------|------|
| `multipleOf` | Any positive number, including fractions (`0.01` accepts `4.02`, rejects `4.021`) |
| `minimum` | x ≥ value |
| `exclusiveMinimum` | x > value |
| `maximum` | x ≤ value |
| `exclusiveMaximum` | x < value |

Combining `minimum` with `exclusiveMinimum` (or the two maximum forms) is legal but pointless. **Draft 4 difference:** the exclusive keywords were booleans that modified the sibling `minimum` / `maximum` and had no meaning alone.

### Object (Source: object)[^js-reference]

| Keyword | Rule |
|---------|------|
| `properties` | Name → subschema. Listed names are **optional**; unlisted names are ignored by this keyword |
| `patternProperties` | Regex → subschema, applied to every matching name. Unanchored; use `^…$` |
| `additionalProperties` | Governs names matched by neither `properties` nor `patternProperties` **in the same schema object**. Default allows; `false` forbids; a schema constrains their values |
| `unevaluatedProperties` | Like `additionalProperties`, but also recognises properties successfully validated inside `allOf`, `if`/`then`, and other subschemas |
| `required` | Array of unique names that must be present. A property set to `null` is present |
| `propertyNames` | Schema applied to each property **name** (names are always strings) |
| `minProperties`, `maxProperties` | Non-negative integer bounds on property count |

**Closed-schema trap.** `additionalProperties` cannot see properties declared in a sibling `allOf` branch, so extending a closed base schema rejects valid data. Two fixes:

1. Preferred (2019-09+): use `unevaluatedProperties: false` on the extending schema.
2. Portable: put `additionalProperties: false` on the extending schema and redeclare the base property names there (a value of `true` is enough).

Properties contributed by a `then` branch count as evaluated only when its `if` matched.

Draft notes: `propertyNames` arrived in Draft 6, `unevaluatedProperties` in 2019-09. Draft 4 required `required` to hold at least one name.

### Array (Source: array)[^js-reference]

| Keyword | Rule |
|---------|------|
| `items` | One schema every item must match (list validation). With `prefixItems` present, it governs only the items **after** the prefix; `false` forbids them |
| `prefixItems` | Array of schemas matched by position (tuple validation). Shorter arrays pass; extra items are allowed unless `items` restricts them |
| `unevaluatedItems` | Applies to items not successfully evaluated by `items`, `prefixItems`, or `contains`, including those evaluated inside `allOf` / `anyOf` / `oneOf` |
| `contains` | At least one item must match |
| `minContains`, `maxContains` | Bounds on how many items match `contains`. Zero is allowed |
| `minItems`, `maxItems` | Non-negative bounds on length |
| `uniqueItems` | `true` forbids equal items |

An empty array passes `items`, and passes `uniqueItems`.

```json
{
  "type": "array",
  "prefixItems": [
    { "type": "number" },
    { "enum": ["N", "S", "E", "W"] }
  ],
  "items": false
}
```

Draft notes: before 2020-12, tuples were written as an array-valued `items` and the tail was governed by `additionalItems`. `contains` arrived in Draft 6; `minContains`, `maxContains`, and `unevaluatedItems` in 2019-09.

---

## Enumerated and Constant Values (Source: generic keywords)[^js-reference]

| Keyword | Rule |
|---------|------|
| `enum` | The instance must equal one of a fixed list of values |
| `const` | The instance must equal exactly one value; a single-value `enum` |

Neither needs a `type`; the listed values carry their own types.

---

## Annotations and Comments (Source: annotations, comments)[^js-reference]

Annotations never affect validation. Each may appear at most once per schema object, at any depth.

| Keyword | Value | Notes | Since |
|---------|-------|-------|-------|
| `title` | string | Short label | — |
| `description` | string | Longer explanation of purpose | — |
| `default` | any | A hint for docs and form generators. Validators do **not** fill in missing values. Should validate against the schema, but that is not enforced | — |
| `examples` | array | Sample values; should validate, not enforced | Draft 6 |
| `readOnly` | boolean | Value should not be modified (API responses) | Draft 7 |
| `writeOnly` | boolean | Value may be set but is hidden on retrieval (passwords) | Draft 7 |
| `deprecated` | boolean | Value should not be used and may be removed later | 2019-09 |
| `$comment` | string | Notes for schema maintainers; invisible to applications using the schema | — |

---

## Schema Composition (Source: composition, combining)[^js-reference]

| Keyword | Value | Instance must be valid against | Logic |
|---------|-------|-------------------------------|-------|
| `allOf` | array of schemas | every subschema | AND |
| `anyOf` | array of schemas | one or more subschemas | OR |
| `oneOf` | array of schemas | exactly one subschema | XOR |
| `not` | a single schema | not the subschema | NOT |

Rules and pitfalls:

- **`allOf` is not inheritance.** Subschemas are not merged; each is applied independently to the same instance.
- **Impossible schemas are easy to write.** `allOf` over `{ "type": "string" }` and `{ "type": "number" }` accepts nothing.
- **Factor shared constraints out.** A `type` repeated in every branch can be hoisted to the parent with identical meaning.
- **Prefer `anyOf` to `oneOf`.** `oneOf` must test every branch and rejects instances that satisfy two of them (a multiple of both 3 and 5 fails a `oneOf` over those two multiples).
- Recursive schemas can make evaluation time grow sharply.
- For closing an extended object, see the closed-schema trap above.

---

## Conditional Validation (Source: conditionals)[^js-reference]

### `dependentRequired`

Object mapping a property name to an array of names that become required **when that property is present**. One-directional; declare the reverse explicitly if needed.

```json
{
  "type": "object",
  "dependentRequired": { "card_number": ["billing_address"] }
}
```

### `dependentSchemas`

Object mapping a property name to a subschema applied to the whole instance when that property is present. Behaves like a conditional `allOf` branch.

### `if` / `then` / `else` (Draft 7+)

| `if` result | Applied | Ignored |
|-------------|---------|---------|
| valid | `then` | `else` |
| invalid | `else` | `then` |

- A missing `then` or `else` acts as `true`.
- `then` / `else` without `if` are ignored.
- For several cases, put multiple `if`/`then` pairs inside `allOf`.
- Put `required` inside each `if`. Otherwise an absent property satisfies the `if` vacuously and the `then` fires with misleading errors.

```json
{
  "type": "object",
  "properties": { "country": { "type": "string" }, "postcode": { "type": "string" } },
  "allOf": [
    {
      "if":   { "properties": { "country": { "const": "NL" } }, "required": ["country"] },
      "then": { "properties": { "postcode": { "pattern": "^[0-9]{4} ?[A-Z]{2}$" } } }
    },
    {
      "if":   { "properties": { "country": { "const": "US" } }, "required": ["country"] },
      "then": { "properties": { "postcode": { "pattern": "^[0-9]{5}(-[0-9]{4})?$" } } }
    }
  ]
}
```

### Implication (pre-Draft 7 technique)

"A implies B" equals "not A, or B", written as `anyOf` over a `not` schema and the consequence. Park these in `$defs` under descriptive names because they are hard to read.

Draft notes: before 2019-09, `dependentRequired` and `dependentSchemas` were one keyword, `dependencies` (array value → required names; schema value → subschema).

---

## Non-JSON Data in Strings (Source: non-JSON data)[^js-reference]

| Keyword | Rule | Since |
|---------|------|-------|
| `contentMediaType` | Media type of the string's content (e.g. `image/png`, `text/html`) | Draft 7 |
| `contentEncoding` | How the content is encoded: `quoted-printable`, `base16`, `base32`, `base64`. Omitted ⇒ same encoding as the enclosing JSON document | Draft 7 |
| `contentSchema` | Schema for the decoded content. Ignored unless `contentMediaType` is present and the instance is a string | 2019-09 |

Validators are **not required** to check string contents against these keywords. Treat them as annotations and decode and validate in application code when it matters.

---

## Identification, Referencing, and Reuse (Source: structuring)[^js-reference]

### URIs

| Concept | Rule |
|---------|------|
| Identifier | Schemas are identified by absolute URIs. They need not be network-addressable; tooling usually preloads schemas into a registry |
| Anonymous schema | Has no identifier and cannot be referenced from elsewhere |
| Retrieval URI | The URI a schema was fetched from |
| Base URI | Defaults to the retrieval URI; `$id` overrides it. Relative references resolve against it (RFC 3986 §5) |

### Keywords

| Keyword | Rule |
|---------|------|
| `$id` | At the root: sets the base URI. A URI-reference **without a fragment**. Use absolute URIs. Inside a subschema: declares an **embedded schema resource** |
| `$anchor` | Names a subschema, referenced as `#name`. Start with a letter; then letters, digits, `-`, `_`, `:`, `.` |
| `$ref` | URI-reference resolved against the base URI; the target schema is applied to the instance |
| `$defs` | Conventional container for reusable subschemas, addressed as `#/$defs/<name>` |
| JSON Pointer fragment | `#/properties/address` walks keys from the document root |

### Recursion

- `{ "$ref": "#" }` or a reference to an ancestor creates a recursive structure (trees, nested comments).
- A `$ref` that resolves to another `$ref` that resolves back to the first, with nothing in between, is disallowed.

### Bundling (compound schema documents)

- A subschema carrying `$id` is its own Schema Resource; a file containing several is a Compound Schema Document.
- References must resolve identically whether or not schemas are bundled. Reference an embedded schema by **its URI**, never by its position (`#/$defs/address`).
- Official guidance: embed referenced schemas under `$defs` and leave every `$ref` untouched.[^js-release-2020-12]
- Each embedded resource may declare its own `$schema` in 2020-12; without one it inherits the parent's dialect. A compound document cannot be validated against one meta-schema as a whole; validate each resource against its own.[^js-release-2020-12]
- Prefer a bundling tool to hand-written embedding.

### Dynamic references (Source: 2020-12 release notes)[^js-release-2020-12]

`$dynamicRef` and `$dynamicAnchor` replace 2019-09's `$recursiveRef` and `$recursiveAnchor` and are more general: a dynamic anchor has a name, may sit anywhere, and may be referenced from other schemas. A `$dynamicRef` uses a named fragment (`#node`), not a bare `#`. The reference site does not yet document these keywords in tutorial form; consult the Core specification.

Draft notes:

| Drafts | Behaviour |
|--------|-----------|
| 4 | `id` instead of `$id`; anchors also declared through `id` |
| 4–7 | Keywords beside `$ref` are **ignored**. A subschema `$id` only changes the base URI. `$schema` allowed at root only. `definitions` is the conventional container |
| 2019-09+ | `$defs`, `$anchor`, sibling keywords next to `$ref` are evaluated |
| 2020-12 | Embedded resources may use a different dialect from the parent |

---

## Dialects, Meta-Schemas, and Vocabularies (Source: dialect declaration, specification)[^js-reference][^js-spec]

### `$schema`

- Declares the dialect and names the meta-schema that can check the schema itself.
- Belongs at the **root of a schema resource** and applies to that whole resource.
- Does **not** carry over to externally referenced schemas; each declares its own.
- If absent, behaviour is implementation-defined: tooling may assume a version or take one from configuration. Always declare it.
- The unversioned `http://json-schema.org/schema#` is deprecated.

### 2020-12 identifiers (Source: specification)[^js-spec]

| Artifact | URI |
|----------|-----|
| Core/Validation dialect meta-schema (use as `$schema`) | `https://json-schema.org/draft/2020-12/schema` |
| Hyper-Schema dialect meta-schema | `https://json-schema.org/draft/2020-12/hyper-schema` |
| Recommended output meta-schema | `https://json-schema.org/draft/2020-12/output/schema` |
| Core specification | `https://json-schema.org/draft/2020-12/json-schema-core.html` |
| Validation specification | `https://json-schema.org/draft/2020-12/json-schema-validation.html` |

Single-vocabulary meta-schemas, all under `https://json-schema.org/draft/2020-12/meta/`: `core`, `applicator`, `unevaluated`, `validation`, `format-annotation`, `format-assertion`, `content`, `meta-data`.

Relative JSON Pointer is published alongside but is not used in any significant way by Core or Validation. No Hyper-Schema draft was released for 2020-12; the 2019-09 Hyper-Schema is paired with 2020-12 validation.[^js-spec][^js-spec-links]

### Custom dialects and keywords (Source: dialect declaration)[^js-reference]

1. Copy the meta-schema of the version you are extending and edit the copy.
2. Give it a URI that is not an official identifier, on a domain you own.
3. Use that URI as `$schema`.

Not every validator supports custom meta-schemas or keywords. Interoperability, best to worst:

| Kind of custom keyword | Effect in a validator that does not know it |
|------------------------|---------------------------------------------|
| Pure metadata (e.g. `units`) | None; the schema still validates the same |
| New assertion that neither applies subschemas nor alters other keywords | The extra check is skipped; everything else works |
| Applies subschemas or changes existing keywords | The schema may become nearly useless |

Vocabularies were introduced in 2019-09. The reference marks its `$vocabulary` documentation as still to come, so the Core specification is the only source for that keyword.

---

## Published Drafts (Source: specification links)[^js-spec-links]

| Draft | Published | Meta-schema |
|-------|-----------|-------------|
| **2020-12** | 16 June 2022 (current revision) | `https://json-schema.org/draft/2020-12/schema` |
| 2019-09 | 17 September 2019 | `https://json-schema.org/draft/2019-09/schema` |
| Draft 7 | 19 March 2018 | `https://json-schema.org/draft-07/schema` |
| Draft 6 | 21 April 2017 | `https://json-schema.org/draft-06/schema` |
| Draft 5 | 13 October 2016 | None of its own; reuses Draft 4's |
| Draft 4 | 31 January 2013 | `https://json-schema.org/draft-04/schema` |
| Draft 3 | 22 November 2010 | `https://json-schema.org/draft-03/schema` |
| Draft 2 | 23 March 2010 | `https://json-schema.org/draft-02/schema` |
| Draft 1 | 5 December 2009 | `https://json-schema.org/draft-01/schema` |
| Draft 0 | 5 December 2009 | `https://json-schema.org/draft-00/schema` |

- The table gives meta-schema links. The dialect page writes the Draft 4 `$schema` value as `http://json-schema.org/draft-04/schema#` (http scheme, trailing `#`); match the exact string your validator expects for pre-2019-09 drafts.[^js-reference]
- "Draft 5" was a no-change revision of Draft 4, so look under Draft 4 for its behaviour.[^js-reference]
- History: the first proposal dates to 2 October 2007.[^js-overview]

### Migration cheat sheet

| Change | From | To | In |
|--------|------|----|----|
| Identifier keyword | `id` | `$id` | Draft 6 |
| Boolean schemas | — | `true` / `false` | Draft 6 |
| Exclusive bounds | boolean modifiers | standalone numbers | Draft 6 |
| New keywords | — | `const`, `contains`, `propertyNames`, `examples` | Draft 6 |
| Conditionals | implication via `anyOf`/`not` | `if` / `then` / `else` | Draft 7 |
| Content, access hints | — | `contentMediaType`, `contentEncoding`, `readOnly`, `writeOnly` | Draft 7 |
| Dependencies | `dependencies` | `dependentRequired`, `dependentSchemas` | 2019-09 |
| Reusable definitions | `definitions` | `$defs` | 2019-09 |
| `$ref` siblings | ignored | evaluated | 2019-09 |
| New keywords | — | `$anchor`, `$vocabulary`, `unevaluatedProperties`, `unevaluatedItems`, `minContains`, `maxContains`, `contentSchema`, `deprecated` | 2019-09 |
| Tuples | array-form `items` + `additionalItems` | `prefixItems` + `items` | 2020-12 |
| Dynamic recursion | `$recursiveRef`, `$recursiveAnchor` | `$dynamicRef`, `$dynamicAnchor` | 2020-12 |
| Format behaviour | configurable | `format-annotation` / `format-assertion` vocabularies | 2020-12 |
| Unevaluated keywords | applicator vocabulary | own vocabulary | 2020-12 |

(Sources: reference draft notes; 2020-12 release notes)[^js-reference][^js-release-2020-12]

Further 2020-12 changes:[^js-release-2020-12]

- Items matching `contains` now count as evaluated for `unevaluatedItems`. Some 2019-09 schemas combining `contains` and `items` need rewriting.
- Regular expressions are expected, though not strictly required, to support Unicode.
- The `schema` media-type parameter was dropped.
- Annotation-collecting implementations should report unknown keywords as annotations in verbose output.

Release notes for earlier transitions: [Draft 7 → 2019-09](https://json-schema.org/draft/2019-09/release-notes), [Draft 6 → 7](https://json-schema.org/draft-07/json-schema-release-notes), [Draft 4 → 6](https://json-schema.org/draft-06/json-schema-release-notes).[^js-spec]

---

## Architecture: Validation Flow

```mermaid
flowchart LR
    Schema[Schema document] -->|$schema| Dialect[Dialect / meta-schema]
    Dialect -->|$vocabulary| Vocabs[Vocabularies]
    Schema -->|$ref, $dynamicRef| Registry[(Schema registry keyed by $id)]
    Registry --> Schema
    Schema --> Validator
    Instance[JSON instance] --> Validator
    Vocabs --> Validator
    Validator --> Result[Validation result: valid flag, errors, annotations]
```

---

## Agent Implementation Rules

1. **Always emit `$schema`** with `https://json-schema.org/draft/2020-12/schema` for new schemas. When editing an existing schema, keep its declared dialect and use only that dialect's keywords.
2. **Give every shared schema an absolute `$id`.** Never put a fragment in `$id`.
3. **State `type` explicitly** wherever type-specific keywords appear.
4. **Remember the defaults are open.** Properties are optional until listed in `required`; unknown properties and extra items pass until closed with `additionalProperties` / `unevaluatedProperties` / `items: false` / `unevaluatedItems`.
5. **Close extended objects with `unevaluatedProperties: false`**, not `additionalProperties: false`, when `allOf`, `$ref`, or `if`/`then` contribute properties.
6. **Anchor every regex** with `^…$` in `pattern` and `patternProperties`, stay within the portable subset, and double the backslashes.
7. **Do not rely on `format` to reject data.** Add a `pattern` or validate in code unless the validator is known to assert formats.
8. **Do not expect `default` to be applied.** Validation never mutates the instance.
9. **Prefer `anyOf` over `oneOf`** unless exclusivity is a real requirement; make `oneOf` branches mutually exclusive with a `const` discriminator.
10. **Guard every `if` with `required`** for the properties it tests.
11. **Reuse through `$defs` + `$ref`**; reference other resources by URI, not by a pointer into their file.
12. **Write tuples as `prefixItems`** in 2020-12, and as array-form `items` only for 2019-09 and earlier.
13. **Keep custom keywords to metadata** unless the consuming validator is known to support them.
14. **Treat the reference site as informational.** Where it is silent, the Core and Validation specifications decide.

### Success criteria for a schema author/validator

| Check | Pass condition |
|-------|----------------|
| Dialect | `$schema` present and matches the keywords used |
| Self-validation | Schema validates against its meta-schema |
| Identity | Absolute `$id`; all `$ref` targets resolve |
| Strictness | Each object's openness is a deliberate choice |
| Patterns | Anchored, portable subset, correctly JSON-escaped |
| Composition | No unsatisfiable `allOf`; `oneOf` branches cannot overlap |
| Conditionals | Each `if` includes `required` |
| Fixtures | At least one valid and one invalid instance tested per constraint |

---

## Gaps in the Documentation Site (as read on 2026-12-09)

These are not covered by the reference pages; go to the specification for them.

| Topic | Status on the docs site |
|-------|-------------------------|
| `$vocabulary` | Marked as coming soon |
| `$dynamicRef` / `$dynamicAnchor` | Release notes only; no tutorial page |
| Unit counted by `minLength` / `maxLength` | Not stated on the string page |
| Output formats | Listed as meta-schema links only |
| Guides | Index currently links only to implementer material and examples |

The type page's per-type keyword lists still show the legacy names `additionalItems` and `dependencies`; the array and conditionals pages give the 2020-12 names used in this document.[^js-reference]

---

## Related Resources

| Resource | Role |
|----------|------|
| [Docs home](https://json-schema.org/docs) | Entry point |
| [Understanding JSON Schema](https://json-schema.org/understanding-json-schema) | Informational reference |
| [Specification](https://json-schema.org/specification) | Normative documents and meta-schemas |
| [Specification links](https://json-schema.org/specification-links) | Every published draft |
| [Glossary](https://json-schema.org/learn/glossary) | Terminology |
| [Step-by-step guide](https://json-schema.org/learn/getting-started-step-by-step) | First schema walkthrough |
| [Examples](https://json-schema.org/learn/miscellaneous-examples) | Sample schemas |
| [Tour of JSON Schema](https://tour.json-schema.org/) | Interactive lessons |
| [Tools](https://json-schema.org/tools) | Validators and other tooling |
| [Learn JSON Schema](https://www.learnjsonschema.com/2020-12/) | Per-keyword detail linked from the keyword index |

---

## Quick Decision Table

| Question | Answer (2020-12) |
|----------|------------------|
| What is a schema? | A JSON object of keywords, or `true` / `false` |
| What does `{}` accept? | Everything |
| Which `$schema`? | `https://json-schema.org/draft/2020-12/schema` |
| Is `1.0` an integer? | Yes |
| Are properties required by default? | No — list them in `required` |
| Are extra properties allowed by default? | Yes |
| How do I forbid extras across `allOf`? | `unevaluatedProperties: false` |
| Is `pattern` anchored? | No — add `^` and `$` |
| Does `format` reject bad values? | Not by default |
| Does `default` fill in values? | No |
| Nullable string? | `{ "type": ["string", "null"] }` |
| Tuple? | `prefixItems`, plus `items: false` to fix the length |
| Exactly one of several shapes? | `oneOf`, but prefer `anyOf` when overlap is harmless |
| Conditional rule? | `if` / `then` / `else`, with `required` in the `if` |
| Property B needed when A is present? | `dependentRequired` |
| Reusable fragment? | `$defs` + `$ref` |
| Keywords beside `$ref`? | Evaluated in 2019-09+; ignored in Draft 4–7 |
| Base64 payload in a string? | `contentEncoding` + `contentMediaType` (not enforced) |
| Latest version? | **2020-12**; next version unreleased |

[^js-docs]: JSON Schema documentation home
[^js-overview]: What is JSON Schema?
[^js-learn]: Get Started (step-by-step guide, basics, examples)
[^js-glossary]: JSON Schema glossary
[^js-reference]: Understanding JSON Schema (reference, keywords index, structuring)
[^js-spec]: JSON Schema Specification page (2020-12)
[^js-spec-links]: Specification links (all published drafts)
[^js-release-2020-12]: 2020-12 release notes (changes from 2019-09)
