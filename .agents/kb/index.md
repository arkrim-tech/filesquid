---
okf_version: "0.2"
---

# Agent Knowledge Bundle

Progressive disclosure listing for `.agents/kb/` — an [OKF v0.2](./okf.md) Knowledge Bundle. Open a concept only when the task needs that domain.

# Bundle orientation

* [Knowledge Base Bundle Guide](./README.md) - Purpose of this directory vs `resources/references/` and OKF conventions.
* [Open Knowledge Format (OKF) 0.2](./okf.md) - How to produce and consume OKF concepts (required reading for kb-synthesizer).

# Project standards

* [Agent Skills 1.0](./agent-skills-1.0.md) - Progressive disclosure, vendor neutrality, multi-tool support.
* [Conventional Commits 1.0.0](./conventional-commits.md) - Required Git commit message format.
* [Semantic Versioning 2.0.0](./semantic-versioning.md) - Version number format, increment rules and precedence for releases, packages and API contracts.
* [RFC 2119 requirement keywords](./rfc-2119-req-terms.md) - MUST / SHOULD / MAY for PRDs and SRS.
* [RFC 3339 date and time](./rfc-3339-date-and-time.md) - Internet timestamps; UTC default.
* [IETF RFC 9562 UUID](./ietf-9562-uuid.md) - UUID formats and generation.
* [ISO/IEC/IEEE 29148 SRS](./iso-29148-srs.md) - Unambiguous, complete, verifiable, consistent, traceable requirements.
* [ISO/IEC/IEEE 42010 ADRs](./iso-42010-adr.md) - Nine required information items for architecture decisions.

# Implementation playbooks

* [Rust in FileSquid](./rust.md) - Rust language model, FileSquid crate layout, link rules, gate commands, and delivery targets for agents writing or reviewing Rust in this repository.
* [Tauri 2](./tauri-2.md) - Optional Rust/JS + Tauri stack playbook: desktop host capabilities, IPC, plugins, testing, and distribution (stable major 2).

# Reference specifications

* [C2PA (Content Credentials)](./c2pa.md) - Manifest lifecycle, assertions, validation states, trust model, and UX obligations for Content Credentials.
* [DCMI Metadata Terms](./dcmi-terms.md) - Dublin Core properties, classes, encoding schemes, and type vocabulary.
* [IETF RFC Style Guide](./ietf-rfc-style-rules.md) - Formatting, structure, and style rules for IETF RFC documents.
* [JSON Schema 2020-12](./json-schema.md) - Writing, reading and validating JSON Schema (dialect 2020-12), with draft-by-draft differences.
* [JSON-LD 1.1](./json-ld.md) - Keywords, data model, conformance rules, container types, and security considerations.
* [Oxford Common File Layout (OCFL) 1.1](./ocfl.md) - Object layout, inventory, digests, storage roots, versioning, and S3-compatible object store mapping.
* [PROV-O](./prov-o.md) - W3C provenance ontology: classes, properties, and the qualification pattern.
* [Schema.org](./schema-org.md) - Structured data type system, data model, serialisation formats, and type hierarchy.
* [SKOS](./skos.md) - Classes, properties, constraints, and mapping vocabulary for knowledge organization systems.
