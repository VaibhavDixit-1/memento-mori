# File formats

The synced data folder is the source of truth. Paths below are relative to its root.
Each area, project, and task is stored as one Markdown file with YAML frontmatter. Fields may evolve as features are built, so parsers and serializers **must preserve unknown fields untouched** on every rewrite.

## Rules
- **IDs**: short random URL-safe strings (e.g. `k3x9a2`), generated once and never changed.
- **Timestamps**: ISO 8601 strings with UTC offset (e.g. `"2026-12-02T18:00:00+00:00"`).
- **Dates**: `"YYYY-MM-DD"` strings (always quoted in YAML so parsers do not coerce them into native date types).
- **YAML strings**: always quoted when written.
- **Unknown fields**: unchanged YAML field blocks (key, value, comments, and scalar spelling) are preserved verbatim when another field is edited. New or changed YAML strings, including dates, are written quoted. JSONL records retain unknown keys when decoded and re-encoded.
- **Atomic writes**: write via temp-and-replace where supported so Syncthing never syncs a partial file.
- **Conflicts**: Syncthing conflict files (`*.sync-conflict-*`) are never overwritten silently; they are surfaced to the app.

## Folder layout
```
areas/<id>.md                   active & archived areas
projects/<id>.md                active & archived projects
tasks/<id>.md                   open/active tasks (including subtasks & repeating tasks)
tasks/done/YYYY-MM/<id>.md      completed non-repeating tasks, archived by completion month
tasks/trash/<id>.md             soft-deleted tasks (`status: "deleted"`) until manual empty
time/YYYY-MM.<device>.jsonl     time entries, one JSON object per line, per device per month
```
`<device>` is a short persistent device ID generated once per install and stored in app-private storage (not in this synced folder).
The app also keeps a rebuildable local index cache in app-private storage (never inside this synced folder).

## Minimal core fields vs. feature fields
Core storage and indexing only rely on a tiny stable subset (`id`, `status`, `title`/`name`, `start`/`end`). All feature-specific fields below are valid defaults and can be extended per milestone.

## Task (`tasks/<id>.md`)
YAML frontmatter, then Markdown body (notes and `- [ ]` checklists).
```markdown
---
id: "k3x9a2"
title: "Circuits problem set"
status: "open"            # open | done | deleted
parent: ""                # parent task id, or empty
project: "p7q1jx"         # project id, or empty
area: ""                  # area id, or empty (used when there is no project)
tags: ["gate"]
start: "2026-12-01"
due: "2026-12-04"
blocks: ["2026-12-02T18:00:00+00:00/2026-12-02T19:30:00+00:00"]
repeat: ""                # iCalendar RRULE, e.g. "FREQ=WEEKLY;BYDAY=MO"
repeat_from: "due"        # due | completion | catchup
remind: "2026-12-04T09:00:00+00:00"
done: []                  # completion timestamps/dates for repeating tasks
---
Note text.
- [ ] Question 1
```

## Area (`areas/<id>.md`) and Project (`projects/<id>.md`)
YAML frontmatter, then Markdown notes.
```markdown
---
id: "g4t1ar"
name: "Guitar"
color: "#e8a33d"
icon: "music-notes"       # Phosphor icon name
status: "active"          # active | archived
tags: []
pomodoro:
  work: 25
  break: 5
---
```
A project also supports `area: "<area id>"`, `due: "YYYY-MM-DD"`, and an optional `pomodoro` override.

## Time entry (`time/YYYY-MM.<device>.jsonl`)
One JSON object per line. `end: null` means the timer is currently running. Link fields (`task`, `project`, `area`) are optional (at most one set). Unknown keys must be preserved on line edits.
```jsonl
{"id":"e1a2b3","start":"2026-12-02T18:00:00+00:00","end":"2026-12-02T18:25:00+00:00","task":"k3x9a2","note":"","tags":[]}
{"id":"e1a2b4","start":"2026-12-02T18:25:00+00:00","end":null,"note":"","tags":[]}
```
Project, area, and inherited tags are resolved via the linked task/project/area at read time, not duplicated on the time entry.
