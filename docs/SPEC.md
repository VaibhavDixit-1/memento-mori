# Spec

This document records the product decisions confirmed in [Plan 02](plans/02-areas-projects-tasks.md). That plan takes precedence over older proposals elsewhere in the repository.

## Product and data

Memento Mori is a local-first personal organizer. Plain files in one user-selected synced folder are the source of truth. There is no backend or account service. Store links by stable IDs and preserve unknown YAML fields and Markdown bodies on edits.

Hierarchy paths include `Area → Project → Task → Subtask`, `Area → Task`, and unassigned Inbox tasks. Subtasks are Tasks linked by `parent`; nesting can continue multiple levels. Resolve inherited properties from IDs at read time, nearest explicit level first. A Task may override inherited context locally. A Project's Area is derived and is not copied into its Tasks.

Areas and Projects can be edited and archived or unarchived. They are never hard-deleted in Plan 02. Archived containers remain readable as link targets but cannot receive new assignments. Duplicate names are allowed and list context includes IDs and Area information where needed.

## Tasks

Tasks support titles, Markdown notes, parent/Area/Project links, an optional red, yellow, green, or blue flag, and status history for `open`, `done`, and `wont`. The most recent timestamp in each status entry determines current status. Flags are markers, not ordering scores.

Inbox contains unassigned root Tasks. Subtasks appear under their visible parent. The task destinations are Inbox, All Active, Flagged, Area, Project, Completed, and Trash. Search matches titles. Lists sort newest-created first, then title and ID; new records store `created`, and existing records without it use indexed file modification time as a fallback.

Completing a parent with open children requires choosing `done`, `wont`, or cancel for those children. Trashing a parent with children requires reparenting, trashing the subtree, or canceling. No parent operation silently cascades or orphans children. Trash is reversible; permanent deletion is only available from Trash after confirmation.

Completed and won't-do Tasks use `tasks/done/YYYY-MM/` based on the user's local completion month. Trash uses `tasks/trash/`. Restore returns a Task to a valid active path and sets status to `open`.

An eligible root Task can be promoted to a Project. The stable ID, title/name, body, and Area are retained. Immediate child Tasks become top-level Tasks in the new Project; deeper descendants keep their parent links. Promotion must not overwrite existing files.

## Navigation

The shell has three product tabs: Act, Time, and View. Act has separate Areas, Projects, and Tasks screens. Time remains a placeholder until Plan 04. View contains Calendar and Stats placeholders until Plan 05. Diagnostics remains available as a development utility outside the three product tabs.

## Keyboard and command access

Desktop workflows should support keyboard-centric use, favoring letter-based and sequential shortcuts where they fit. Provide a command palette and dedicated search, each available from a keyboard shortcut; exact sequences and command scope will be settled with those modules. Keyboard access complements touch-first phone navigation, and core actions must remain usable without a physical keyboard.

Plan 02 does not include a dedicated quick-add feature, custom ordering, due/start dates, tags, repeats, reminders, calendar behavior, statistics, time tracking, or Pomodoro.

## Safe edits

When an editor opens a record, it captures a content hash. Save compares the current file hash with that revision and stops if the file changed; the user can reload or cancel. Syncthing conflict copies block writes. Android SAF writes are in-place and are reported successful only after the provider stream closes.

Malformed files are read-only. Missing ancestor links remain visible as broken context rather than being silently removed. Linux and Android must follow the same record and lifecycle rules.
