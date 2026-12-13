---
name: format-change
description: Use whenever a task touches a file format, field name, or folder layout for tasks, time entries, areas or projects.
---

# Format change

1. Update `docs/FORMAT.md` (schema, rules, and example) in the same change.
2. Update the Rust/TS parser and serializer.
3. Ensure unknown fields in frontmatter/JSON pass through untouched on rewrite.
4. Add or update a round-trip test verifying parse -> serialize preserves both known and unknown fields.
5. Mention the format change in the commit message and `CHANGELOG.md`.
6. Do not write migration code. Update fixtures/tests cleanly; if existing user data files would break, state that clearly.
7. Run the `verify` skill.
