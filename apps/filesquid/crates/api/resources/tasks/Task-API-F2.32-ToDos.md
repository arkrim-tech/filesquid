# Task API-F2.32 ToDos

- [ ] 1. Route and action `files.write`
- [ ] 2. The UI's exact body accepted
- [ ] 3. Committed outcome with `{collection_id, title}`
- [ ] 4. One snapshot version with its PROV-O activity (desktop test)
- [ ] 5. Journaled once as `library.collection.create` with opaque IDs only
- [ ] 6. `navigation.change` raised
- [ ] 7. Unknown library: 404 `not_found`, journaled `library_not_found`
- [ ] 8. Other scope and malformed inputs: `invalid_request`
- [ ] 9. Stale revision: 409 `conflict`, nothing changed
- [ ] 10. Repeated operation ID: first outcome, no second collection
- [ ] 11. No library registry: 503 `unavailable`
- [ ] 12. Desktop serves it
- [ ] 13. Contract 0.42.0 and regenerated types
- [ ] Cucumber steps, walkthrough, plan and checklist boxes, FULL=1
