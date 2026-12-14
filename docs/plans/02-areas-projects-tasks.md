# Plan 02 Draft: Areas, projects, and tasks

> **Status: draft for product decisions.** This draft is intentionally expansive. The existing product, format, architecture, and style documents were generated during earlier agent work and have not all been human-verified. Treat the details below as proposals, not as settled requirements. Items marked **[OPEN U#]** need the user's confirmation before this plan is finalized or implemented.

## Goal

Turn the Plan 01 shell into a dependable first working slice of Memento Mori: users can organize areas and projects, create and manage real tasks, and find tasks from both desktop and phone. The synced folder remains the source of truth. Every edit must preserve unknown YAML keys and Markdown content. The same behaviors should work on Linux and Android SAF, including after sync or app restart.

This milestone is intended to establish the everyday task and organization model. It should leave repeating tasks, reminder scheduling, richer dates, tag inheritance, calendar, and time tracking to later milestones unless the user explicitly brings one of those concerns into scope.

## Confidence and decision handling

- This is a **decision draft**, not an instruction to implement immediately.
- Current `docs/SPEC.md`, `docs/FORMAT.md`, `docs/ARCHITECTURE.md`, and `docs/DESIGN.md` contain useful starting points but are not fully human-verified.
- Confirm or revise all decisions U1–U12 below in one reply. Then replace this draft with a clean finalized plan, remove resolved markers, and update the plan index and `docs/prompts/02-areas-projects-tasks.md`.
- Do not add schema fields, lifecycle rules, or UI commitments solely because a prior AI-generated document states them.
- Keep this milestone focused enough to complete and test on both Linux and Android. If the confirmed scope becomes too large, split it into sequenced sub-milestones rather than silently dropping requirements.

## Decisions to confirm

| ID | Open decision | Proposed default |
|---|---|---|
| **U1** | How much task functionality belongs in this milestone? | Include Areas and Projects create/edit/archive; Tasks create/edit/complete/trash/restore; basic parent/child subtasks; notes; and Inbox/project/area views. Defer due/start dates, priority, tags, repeats, reminders, checklists beyond Markdown notes, and calendar behaviors. |
| **U2** | Which task links are valid, and how should subtasks inherit them? | A task is in exactly one of Inbox, a project, or an area directly. A project may belong to one area. A subtask inherits its parent's location and cannot override it in this milestone. |
| **U3** | What happens to a task when completed, deleted, or restored, and which lifecycle fields are stored? | Completion moves a non-repeating task to `tasks/done/YYYY-MM/` using the user's local completion month; trash moves it to `tasks/trash/`; restore returns it to the active task folder with status `open`. Store `created`, `completed`, `deleted`, and `updated` ISO timestamps. Use status `open`, `done`, or `deleted` to match the file location. Preserve ID, body, and unknown fields. |
| **U4** | What does archiving an area/project do when it still has tasks? | Archiving does not move or rewrite linked tasks. Archived containers disappear from new-task selectors but remain visible as historical links and can be unarchived. Containers are archived, never hard-deleted in this milestone. |
| **U5** | Should users reorder tasks manually in this milestone? | No persisted drag-and-drop ordering yet. Show stable lists sorted by creation time (newest first), then title and ID as tie-breakers; defer custom ordering until there is a clear cross-device sync rule. |
| **U6** | What should the phone quick-add flow create by default? | A title-only Inbox task, created from a prominent add action on Tasks. Save on explicit submit; support keyboard submit and clear/cancel. Do not add a task silently when the user leaves the form. |
| **U7** | When a parent task has incomplete subtasks, what happens on completion? | Allow completing the parent after a clear confirmation that open subtasks remain open. Do not implicitly complete, move, or trash children. |
| **U8** | How should the app protect edits from a second device or external sync changing the same file? | Capture a file revision token when opening an editor; before save, compare it with the current document. If it changed, do not overwrite silently; offer reload or cancel and explain that the synced file changed. Existing Syncthing conflict copies continue to block writes. |
| **U9** | Which navigation structure should this milestone use? | Keep the current Tasks and Projects shell tabs. Put Areas and Projects management together in Projects, with a clear Areas/Projects switcher; Tasks owns task collections and detail/edit flows. Keep Diagnostics available during this milestone. |
| **U10** | What should task search match? | Search task titles only in this milestone. Defer body search until its indexing and performance behavior are deliberately designed. |
| **U11** | Which Area/Project metadata and name rules should ship now? | Keep optional color and icon fields because they already exist in the draft format, but expose a small curated choice set. Allow duplicate names; show the Area/Project context to disambiguate them. |
| **U12** | How should lists and history be exposed? | Tasks shows Inbox and all active tasks first, with filters for an Area or Project. Inbox contains unassigned root tasks; children appear nested under their parent. Completed and Trash are separate secondary views. A project/area detail page shows its active tasks and archived/history metadata without duplicating task data. |

## Proposed scope

### Included

- Read, create, edit, and archive Areas.
- Read, create, edit, and archive Projects, including optional Area assignment.
- Read, create, edit, complete, move, trash, restore, and permanently delete a task only from Trash after an explicit confirmation.
- Basic parent/child task relationships and a simple subtask list on the parent task.
- A usable task collection screen with Inbox, all active tasks, completed tasks, Trash, and Area/Project scoped lists.
- A task detail/edit surface for title and Markdown note body, plus the confirmed relationship and lifecycle fields.
- A prominent quick-add affordance optimized for touch.
- Rust-owned file record operations and indexed queries with typed frontend wrappers.
- Unknown-field and note-body preservation across every write.
- Read-only detection and actionable handling for malformed or conflicted files.
- Linux and Android device testing for the core CRUD flows.

### Explicitly deferred by default

- Due dates, start dates, reminders, recurrence, priority, and tag inheritance (candidate Plan 03 scope).
- Time tracking and Pomodoro (candidate Plan 04 scope).
- Calendar and time blocking (candidate Plan 05 scope).
- Conflict resolution/merge UI beyond safe detection, blocked writes, and understandable messages.
- Task drag-and-drop ordering and reorderable areas/projects.
- Bulk editing, templates, imports, migrations, collaboration, accounts, and backend services.
- Rich-text editing, checklist-specific controls, and attachments.
- A settings/theme editor; keep CSS styling centralized per the current guidance, but do not build a theme UI.

> **[OPEN U1–U12]** The final scope depends on the answers above. The implementation must follow the finalized plan, not this provisional list where an answer differs.

## Product behavior proposal

### Areas and Projects

- An Area is a top-level organizing container with a name, optional notes, optional accent color/icon, active/archived state, and stable ID.
- A Project has a name, optional notes, optional Area, optional accent color/icon, and active/archived state.
- Each Project belongs to zero or one Area. Area assignment can be changed without rewriting its tasks.
- Area and Project names are required after trimming whitespace. Empty names are rejected inline; IDs and file paths are never derived from user-visible names.
- Allow duplicate names and disambiguate by context, per U11.
- Archive/unarchive is reversible. Archived containers remain discoverable in a dedicated section and keep existing task references intact.
- Container removal does not hard-delete files or cascade into tasks, per U4.
- Color and icon selection are optional. Use a constrained set of colors and existing Phosphor icon identifiers rather than unrestricted styling controls, per U11.

### Tasks

- A task has an immutable ID, required title, optional Markdown body, lifecycle status, and the confirmed location/parent fields.
- Creating a task starts with only the minimum required fields. Avoid writing empty/default fields unless needed by a confirmed schema.
- Empty or whitespace-only titles are invalid. Notes may be empty.
- The title can be edited inline in lists when that remains accessible and clear; the full editor handles body, parent, location, and lifecycle actions.
- Task IDs remain stable when moved, completed, trashed, or restored. Files are moved using the storage API; edits update the existing Markdown document while preserving unknown frontmatter blocks and body text.
- Existing unknown frontmatter and body content must survive edits even if the app does not understand the fields. If parsing fails, show a read-only error state and do not replace the source with a partial record.
- Task selection and navigation should use IDs, not stale array indexes or file names.
- **Subtasks [U1/U2/U7]:** A child is a normal task with a `parent` ID. Show child completion state under its parent and allow create/edit/complete/trash from that context. Do not add drag-and-drop hierarchy editing.

### Collections, filters, and search

- Inbox: active tasks with no Project or Area assignment and no parent; children appear nested beneath their visible parent, per U12.
- All Tasks: all active non-trashed tasks, with subtasks grouped under parents by default.
- Area and Project views: show active tasks scoped by direct or derived relationship, using the confirmed inheritance rules.
- Completed: list completed tasks, newest completion first if completion time is present; otherwise use the agreed stable fallback sort.
- Trash: list trashed tasks, newest first when deletion time is present; permit restore and explicit permanent deletion.
- Search matches titles and is local to indexed task metadata, per U10.
- Filters should be combinable only where their meaning is unambiguous. Do not introduce a large filter-builder UI in this milestone.
- Lists should display clear empty states with one useful next action (e.g. add task, create a project), without generic promotional or reassurance copy.
- Preserve selected list/filter state across in-app navigation where practical; persistence across app restarts is optional unless the user requests it.

### Lifecycle and safeguards

- Completing a task and deleting a task are distinct actions.
- Trash is reversible; permanent deletion requires an explicit confirmation and is available only from Trash.
- Completing, trashing, or restoring a parent does not silently cascade to children. The user is warned where children remain in another state.
- An archived Area/Project remains as a link target for existing tasks; it is excluded from active creation controls until restored.
- If a referenced parent/project/area file is missing, show the task in an understandable fallback list and allow removing or replacing the broken link without dropping other data.
- Writes must refuse to overwrite a Syncthing conflict path and surface the conflict to the user.
- With U8 accepted, compare the editor's source revision with the current file before save. If changed, stop and offer reload/cancel. Do not attempt an automatic merge in this milestone.
- On Android SAF, document writes occur through the provider and are not guaranteed atomic. Keep editor saves short, detect provider failures, and do not claim durability until the output stream closes successfully.

## Proposed file format changes

Any chosen changes must be made to `docs/FORMAT.md` in the same implementation commit, and the example must match actual behavior.

### Candidate Area record

```yaml
---
id: "a1b2c3d4"
name: "Health"
status: "active"
color: "#7a9e7e"
icon: "activity"
---
Area notes.
```

### Candidate Project record

```yaml
---
id: "p1q2r3s4"
name: "Run a 10K"
area: "a1b2c3d4"
status: "active"
---
Project notes.
```

### Candidate Task record

```yaml
---
id: "t1u2v3w4"
title: "Choose a training plan"
status: "open"
project: "p1q2r3s4"
parent: ""
created: "2026-12-13T12:00:00+00:00"
---
Notes stay in the Markdown body.
```

- **[OPEN U3]** Confirm whether new fields `created`, `completed`, `deleted`, and `updated` belong in this format or whether file timestamps and folder paths are enough for this milestone.
- **[OPEN U3]** Confirm complete-task archive path and whether completion month is based on UTC or the user's local date. Proposal: user's current local calendar date, stored with an ISO timestamp and moved to that `YYYY-MM` folder.
- **[OPEN U3]** Confirm status values. Proposal: `open`, `done`, `deleted`, with folder path reflecting `done` and `deleted` location; avoid duplicating lifecycle state unless useful for recovery/indexing.
- **[OPEN U2]** Confirm the assignment invariant: at most one direct `project` or `area`; a project's area is derived; subtasks inherit/lock their parent's location.
- **[OPEN U5]** If manual order is required, add a documented `order` field with a collision-safe, sync-aware strategy before implementation. Do not quietly add array position or filesystem enumeration order as a user-visible order.
- Preserve original unknown field blocks, YAML comments/scalar spelling, unknown keys, and Markdown body bytes where feasible. New/changed strings and dates follow the eventual verified format rules.

## UI and interaction proposal

### Desktop

- Keep the shell navigation compact: Tasks, Projects (including Areas), Time placeholder, Calendar placeholder, and Diagnostics while the foundation is being exercised.
- Tasks begins with an actionable Inbox/All Tasks surface; a left-side or top-level collection switcher gives access to Project, Area, Completed, and Trash views.
- Project/Area details show their name, status, notes, and task list. Include edit/archive controls in a contextual menu or detail header.
- Task details open in a side panel or modal so the user can return to the same list and scroll position.
- Avoid nested modal stacks. Save/cancel behavior is explicit, and unsaved changes are not discarded silently.

### Android

- Preserve the current bottom navigation and ensure every primary action is reachable with a thumb.
- Use a full-screen task detail/editor or bottom sheet sized to the keyboard and safe areas; do not require hover, right-click, or multi-select gestures.
- Keep quick add focused: title entry, optional location selection if confirmed, submit/cancel. Keyboard should be appropriate for short text and submission should not hide validation feedback.
- Keep touch targets at least 44 CSS pixels where feasible. Confirm scrolling, keyboard resize, navigation/back behavior, and dialogs on a real device.
- No requirement for offline-first remote calls: all data actions are local file operations, but explain unavailable workspace and sync conflicts clearly.

### Styling and copy

- Follow the dark-only visual direction provisionally, while treating `docs/DESIGN.md` as a proposal to verify against the built UI.
- Keep the main colors, text tones, surfaces, borders, and radii in a concise CSS variable set. Avoid creating a large theme-control surface.
- Do not add generic marketing or ownership reassurance copy. Use specific labels, state descriptions, and task-oriented empty states.
- Prefer a small number of reusable components over a UI framework. Keep appearance decisions easy to revise after real-device review.

## Technical design proposal

### Data access and module boundaries

- Keep modules under `src/modules/<name>/`. Areas and Projects are managed in the existing Projects module unless U9 changes this decision; task work lives in the Tasks module.
- Extend `AppContext` with typed record listing/query operations instead of importing another module's implementation or calling Tauri commands from components.
- Keep raw IPC strings in typed helpers under `src/lib/core/`.
- Rust remains responsible for path validation, file parsing/serialization, safe moves, revision checking, indexing, and conflict checks. Svelte components own form state and presentation.
- Use existing relative workspace paths. Never build a filesystem path from a user-editable entity name.
- Separate pure record transformations/validation from filesystem side effects so unit tests can exercise them without a device.

### Typed record API (candidate)

Exact names and shapes may change, but the UI should have equivalent typed operations:

- `listRecords({ kind, status, areaId, projectId, parentId, query, includeArchived })` with stable ordering and pagination/windowing if needed.
- `getRecord(kind, id)` returning fields, body, path, and revision token.
- `createArea(input)`, `updateArea(id, patch, expectedRevision)`, `archiveArea(id, expectedRevision)`, `restoreArea(id, expectedRevision)`.
- `createProject(input)`, `updateProject(...)`, archive/unarchive operations.
- `createTask(input)`, `updateTask(id, patch, expectedRevision)`, `completeTask(...)`, `trashTask(...)`, `restoreTask(...)`, `permanentlyDeleteTask(...)`.
- Every operation returns a typed result or a user-actionable error; no optimistic success before file operations finish.
- Consider a single domain command per compound operation (e.g. complete-and-move) so a partially successful sequence cannot leave the UI assuming the wrong path.
- Rebuild or incrementally update index state after successful mutations. Avoid scanning/parsing the whole workspace repeatedly for every keystroke or row render.

### Validation and errors

- Validate relative IDs, parent links, known entity kinds, and allowed transitions in Rust before mutating files.
- Validate required name/title and obvious self-parent/cycle cases in the UI for fast feedback and again at the command boundary for correctness.
- Do not accept a task as its own parent or create a parent cycle.
- Prevent assignment to trashed/deleted or archived entities unless a confirmed rule explicitly permits it.
- Surface specific distinctions: no workspace selected, workspace permission lost, record missing, malformed record, conflict copy exists, revision changed, permission denied, and write/move failed.
- Avoid converting missing fields or parsing errors into empty records and then saving them.
- Logging must not include full note bodies or other personal content.

### Index and external changes

- Query lists from the local index and read full file contents only for detail/edit operations.
- Ensure indexed rows include only the fields required for efficient listing. Add fields only after schema decisions are confirmed.
- Refresh/rescan after successful mutations, app resume, and explicit refresh. File-watcher integration on Android remains provider-dependent; do not assume a SAF watcher exists.
- External modifications may change size/mtime with low timestamp precision. For U8, consider a content hash or revision token in addition to mtime/size; choose the lightest safe mechanism and test it.
- Handle missing records between query and open by refresh + a clear message.

### Sorting and scalability

- Use stable deterministic sort keys; never rely on unspecified folder traversal order.
- Keep list rendering virtualized where long lists warrant it, reusing the existing component only after confirming it supports the required variable content/accessibility.
- Debounce search input and cancel stale query responses so an older result cannot replace a newer filter state.
- The first pass should remain simple for a personal workspace but should not load every Markdown body into UI state just to render titles.

## Implementation sequence (draft)

### 0. Confirm product and schema decisions

- [ ] Resolve U1–U12 with the user in one response.
- [ ] Inspect current storage/index behavior for any discrepancy with approved product decisions.
- [ ] Rewrite this draft into a final plan with precise fields, lifecycle paths, view navigation, and acceptance criteria.
- [ ] Update `docs/SPEC.md`, `docs/FORMAT.md`, `docs/ARCHITECTURE.md`, `docs/DESIGN.md`, and `docs/plans/README.md` only where a decision has actually been confirmed; label remaining uncertain text honestly.
- [ ] Finalize `docs/prompts/02-areas-projects-tasks.md` from the finalized plan.

### 1. Domain and format foundation

- [ ] Define typed Area, Project, and Task record models and allowed lifecycle states.
- [ ] Define validation and relationship invariants, including parent-cycle prevention and assignment inheritance.
- [ ] Define stable query/list DTOs and revision tokens.
- [ ] Add pure Rust validation/transition tests and codec round-trip tests using representative records with comments, unknown nested fields, unusual scalar forms, and Markdown bodies.
- [ ] Finalize `docs/FORMAT.md` examples from tested serializer output rather than hand-written assumptions.
- [ ] Define path helpers for active, completed, and trash locations; ensure IDs remain stable across moves.

### 2. Storage commands and index queries

- [ ] Add typed list/get/create/update/lifecycle operations with strict relative path handling.
- [ ] Implement save with expected revision checks and conflict-copy checks.
- [ ] Implement move-plus-content mutation safely for desktop and SAF, documenting platform differences.
- [ ] Ensure moves fail cleanly when destinations exist; never overwrite another record by accident.
- [ ] Update index records after mutations and verify deleted/moved old paths disappear.
- [ ] Add Rust tests for invalid paths, duplicate IDs/paths, missing linked records, malformed input, conflict refusal, stale revisions, completed month paths, restore collisions, and unknown-field preservation.
- [ ] Keep errors typed/actionable across Rust, Kotlin, and TypeScript boundaries.

### 3. Area and Project management

- [ ] Replace Projects placeholder with the confirmed Area/Project views.
- [ ] Add list, empty, loading, and error states.
- [ ] Add create/edit forms with validation, discard protection, and optional description/color/icon according to U1 and the confirmed schema.
- [ ] Add archive/unarchive and visibility rules per U4.
- [ ] Add project-to-area assignment controls and clear inherited context.
- [ ] Keep archived entries accessible for restoration but excluded from active assignment controls.
- [ ] Confirm selected entity is refreshed after external file change, missing file, or successful mutation.

### 4. Task collections and quick add

- [ ] Replace Tasks placeholder with Inbox and active task list.
- [ ] Add scoped Area and Project views with consistent inclusion rules for children.
- [ ] Add quick add optimized for touch and keyboard.
- [ ] Add list selection/navigation that preserves scroll position and selected filters.
- [ ] Add title search over the agreed fields and deterministic sorting.
- [ ] Add completed and Trash views according to U3/U10.
- [ ] Keep virtual rendering responsive on desktop and mobile for a 5,000-task synthetic dataset.

### 5. Task details and lifecycle

- [ ] Add detail/edit surface for title, Markdown body, assignment, and parent/child controls.
- [ ] Preserve Markdown bodies and unknown frontmatter across title-only and field edits.
- [ ] Add complete, reopen if allowed, trash, restore, and permanent-delete actions with explicit feedback.
- [ ] Add safe parent/subtask behavior and warnings for incomplete children.
- [ ] Add stale-revision reload/cancel UI if U8 is accepted.
- [ ] Ensure child tasks stay accessible if a parent is completed or trashed under the confirmed rules.

### 6. Accessibility, mobile behavior, and copy pass

- [ ] Ensure keyboard focus, labels, validation, modal/sheet dismissal, and accessible list actions work.
- [ ] Verify safe-area padding, scrolling, keyboard resizing, and Android back behavior.
- [ ] Remove generic placeholder and reassurance copy encountered in touched flows.
- [ ] Keep the visual system on a small set of CSS variables; do not introduce a large set of appearance toggles.
- [ ] Test long names, long notes, duplicate names, empty containers, and narrow screens.

### 7. Verification and milestone close

- [ ] Add/adjust unit tests for record transformations and list filtering.
- [ ] Run the repo `verify` skill: `pnpm check`, `pnpm test`, `pnpm build`, `cargo check`, and `cargo test`.
- [ ] Build the Android debug APK and install/run it on a real phone; test the primary flows using the installed app with USB disconnected after installation where possible.
- [ ] Test on Linux with an actual selected workspace.
- [ ] Manually test: create Area, Project, Inbox task, assigned task, and subtask; edit each; move assignment; complete/reopen; trash/restore/permanent-delete; archive/unarchive; restart app; external file change; conflict copy; Android workspace permission persistence.
- [ ] Check that all unknown fields and Markdown body content survive representative edits on Linux and Android SAF.
- [ ] Record platform-specific caveats and update `CHANGELOG.md` under `[Unreleased]`.
- [ ] Commit meaningful implementation slices on `feat/02-areas-projects-tasks` and merge only after the user confirms acceptance.

## Test matrix (candidate)

| Area | Linux desktop | Android debug install | Expected evidence |
|---|---|---|---|
| Workspace/listing | Select folder, show active data | Select SAF folder, relaunch app | Lists match source files |
| Area/Project CRUD | Create/edit/archive/restore | Same via touch UI | IDs stable; files valid; tasks still resolve |
| Task CRUD | Create/edit/move/complete/trash/restore | Same via touch UI | Source paths/status agree with UI |
| Unknown data | Edit known field on fixture | Edit same kind of fixture via SAF | Unknown YAML/body content preserved |
| Concurrency | Modify source externally while editor open | Sync/modify source while editor open | No silent overwrite under U8 |
| Conflicts | Add Syncthing-style conflict copy | Same | Mutation blocked with actionable notice |
| Scale | 5,000 synthetic tasks | 5,000 synthetic tasks where practical | Stable scrolling; no full-body bulk load |
| Errors | Remove/rename linked file | Revoke permission or remove file | Error shown; no destructive fallback |

## Done when (draft)

- Confirmed Plan 02 behaviors are usable on Linux and Android without relying on placeholder screens.
- Users can manage Areas, Projects, and tasks according to the confirmed relationships and lifecycle rules.
- Source files remain valid, stable-ID, unknown-field-preserving records after all supported mutations.
- No silent overwrite occurs for detected conflicts or stale edits if U8 is accepted.
- Main collection views are deterministic, searchable to the agreed scope, and performant on representative data.
- All required checks pass; Android debug build installs and the core flows are exercised on a real device.
- Documentation and changelog reflect implemented, human-verified behavior rather than draft assumptions.

## Candidate next milestones

- **Plan 03:** dates, repeat rules, reminders, tags, inheritance, and task scheduling details confirmed separately.
- **Plan 04:** time tracker, continuous “Other” time, edits/gap-overlap decisions, and Pomodoro.
- **Plan 05:** calendar and time blocking.
- **Plan 06:** conflict detection/resolution UI and broader phone polish.

These names and scopes are placeholders until their own planning conversations.
