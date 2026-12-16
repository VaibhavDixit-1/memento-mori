# File formats

The selected synced folder is the source of truth. Paths are relative to its root. Records use Markdown files with YAML frontmatter; notes remain in the Markdown body.

## Shared rules

- IDs are short, stable, URL-safe strings generated once. File paths use IDs, never editable names.
- New timestamps use quoted ISO 8601 values with an explicit UTC offset.
- A writer must preserve unknown YAML keys, nested values, comments, scalar spelling, and the Markdown body when changing known fields.
- Malformed records are read-only until corrected. Never save a partially parsed record.
- Desktop writes use temporary-file replacement. Android SAF writes update the selected document in place and count as successful only after the provider stream closes.
- Syncthing conflict copies are indexed and block writes to the affected record.
- No migration or schema rewrite is performed when opening existing files.

## Folder layout

```text
areas/<id>.md
projects/<id>.md
tasks/<id>.md
tasks/done/YYYY-MM/<id>.md
tasks/trash/<id>.md
time/YYYY-MM.<device>.jsonl
```

Areas and Projects can be archived without moving their files. Tasks in the `done` and `trash` folders retain their IDs and frontmatter.

## Area

```yaml
---
id: "a1b2c3d4"
name: "Health"
status: "active" # active | archived
created: "2026-12-15T09:00:00+05:30"
color: "green"
icon: "activity"
---
Area notes.
```

`color` and `icon` are optional curated display fields. `created` is written on new records to support deterministic newest-created-first lists. Existing records without it use indexed file modification time as the ordering fallback.

## Project

```yaml
---
id: "p1q2r3s4"
name: "Run a 10K"
status: "active" # active | archived
created: "2026-12-15T09:05:00+05:30"
area: "a1b2c3d4" # optional Area ID
color: "blue"
icon: "briefcase"
---
Project notes.
```

A Project belongs to zero or one Area. Existing links to archived Areas remain valid. New or changed assignments can target active Areas only.

## Task

```yaml
---
id: "t1u2v3w4"
title: "Choose a training plan"
created: "2026-12-15T09:10:00+05:30"
area: "a1b2c3d4" # direct Area assignment, or empty/omitted
project: "" # direct Project assignment, or empty/omitted
parent: "" # parent Task ID, or empty/omitted
flag: "red" # red | yellow | green | blue; omit when unflagged
status:
  open: "2026-12-15T09:10:00+05:30"
---
Task notes remain in the Markdown body.
```

A Task has at most one direct `area` or `project` assignment. With neither set, a child inherits the nearest explicit assignment from its parent chain; a child may override inherited context with its own assignment. A Project's Area is derived through the Project and is not copied onto its Tasks.

Task `flag` is optional and accepts `red`, `yellow`, `green`, or `blue`; omit it to leave the task unflagged.

`status` is a mapping from `open`, `done`, and `wont` to the most recent ISO timestamp for each status. The current status is the entry with the latest instant. It is status history by state, not a full event log. New tasks start with `open`. Reopening adds or updates the `open` timestamp.

Completed and won't-do tasks are stored under `tasks/done/YYYY-MM/`, using the user's local completion month. Trashed tasks are stored under `tasks/trash/`; the path represents the trash state and does not add a `deleted` status to the history mapping. Restore moves the Task to its valid active path and sets status to `open`. Permanent deletion is allowed only from Trash after confirmation.

Children remain separate Task files. Parent completion requires an explicit choice to mark open children `done`, mark them `wont`, or cancel. Trashing a parent with children requires reparenting, trashing the subtree, or canceling.

## Time entry

Time entries remain one JSON object per line in a per-device monthly file. Unknown JSON keys survive edits.

```jsonl
{"id":"e1a2b3","start":"2026-12-15T09:00:00+05:30","end":"2026-12-15T09:25:00+05:30","task":"t1u2v3w4","note":"","tags":[]}
```

Time tracking fields are outside Plan 02; this example documents the existing storage layout only.
