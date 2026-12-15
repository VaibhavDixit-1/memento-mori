# Next chat prompt: implement Plan 02

```text
Continue Memento Mori from the finalized Plan 02 on main.

Read AGENTS.md and docs/plans/02-areas-projects-tasks.md before changing code. Plan 02 records the user's confirmed scope and product rules. Treat older docs as working notes where they conflict; update them to the confirmed decisions when implementation establishes the actual format and behavior.

Before editing, inspect git status and branch state, preserve unrelated user changes, and create feat/02-areas-projects-tasks from current main. Work in reviewable slices and commit/push completed checkpoints according to AGENTS.md.

Core confirmed rules:
- Three top-level tabs: Act, Time, View. Act has distinct Areas, Projects, and Tasks sub-screens; don't cram them together.
- Valid hierarchy is Area → Project → Task → Subtask or Area → Task. A subtask is a normal task linked by parent ID.
- Resolve inherited properties dynamically by IDs in nearest-ancestor order. Do not copy inherited values to children. A child may override a value locally. Editing an ancestor changes descendants that have no local override. Archive Areas/Projects instead of deleting them so links remain resolvable.
- Use flags instead of priorities. Initial flag field is boolean; no priority scale.
- Status history is a nested YAML mapping from status names to ISO timestamps. Current status is the latest timestamp. Initial statuses are open, done, and wont. Confirm exact serialization with tests before finalizing docs/FORMAT.md.
- Completing a parent with open children requires a choice: mark children done, mark them wont, or cancel. Trashing a parent with children requires an explicit subtree-trash or reparent choice. Never silently orphan children.
- Eligible root tasks can be promoted to Projects, preserving identity and moving immediate children into the Project as described in Plan 02.
- No dedicated quick-add now, no manual reorder now, title-only search, no dates/tags/repeats/reminders/calendar/time features in this milestone.
- Protect stale edits with a source-content hash: if the record changed since opening, refuse the save and offer reload/cancel. No automatic merge. Syncthing conflict copies block writes.
- Keep unknown YAML fields and Markdown bodies intact. Rust owns parsing, file operations, validation, index updates, and relationship operations; use typed IPC wrappers and Svelte 5 runes.

First audit Plan 01 storage/index/SAF behavior against Plan 02, then implement a complete vertical slice. Keep Linux and Android behavior aligned and manually test on both. Run the repo verify skill before reporting done, and distinguish automated checks from real-device testing. Do not ask the user to repeat confirmed decisions; only ask if a genuine new product conflict cannot be resolved from AGENTS.md or the finalized plan.
```
