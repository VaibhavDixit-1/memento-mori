# Plan 02: Areas, Projects, Tasks, and Flags

## Goal

Build the first usable organization and task workflow on top of Plan 01. Users can manage Areas, Projects, and Tasks; navigate their hierarchy across desktop and Android; review completed and trashed work; and promote suitable tasks into Projects. The synced files remain the source of truth. Unknown YAML fields and Markdown bodies must survive edits.

This plan records decisions confirmed by the user on 2026-12-15. Other existing docs remain working notes unless this plan explicitly confirms their rules. Do not re-open confirmed decisions without discovering a real contradiction in implementation.

## Confirmed product rules

### Hierarchy and inherited properties

- Valid task paths are `Area → Project → Task → Subtask` and `Area → Task`; Inbox tasks without an Area are also valid.
- A subtask is an ordinary Task with a `parent` link. The link may continue through deeper task nesting.
- Store relationships by stable ID. Do not copy inherited properties onto descendant files. Resolve effective properties dynamically, in precedence order from the nearest level: Area, Project, ancestor Task, current Task. The closest explicit value wins; a child may override it locally.
- Editing an ancestor property therefore changes the effective value for descendants that have not overridden it.
- Areas and Projects are archived, not hard-deleted, so existing links remain resolvable. Archived parents stay readable for descendants but are unavailable for new assignments.
- Tasks must not silently lose inherited context when a parent is trashed. If a parent has children, the user must choose to reparent them, trash the subtree, or cancel. Never cascade invisibly.

### Flags

- Use **flags**, not priority levels. A flag is a lightweight user-set marker and is not an ordering score.
- The task UI supports an optional `flag` color (`red`, `yellow`, `green`, or `blue`), quick toggle/cycle, and a Flagged collection. Flags are not a priority score.

### Status and completion

- Represent status history as a nested YAML mapping from status names to ISO timestamps. The current status is the status with the latest timestamp. Initial statuses are `open`, `done`, and `wont` (won't do); trash is a separate reversible lifecycle location/state.
- A status transition updates the timestamp for the new status. Because a map has one timestamp per status, it records the most recent entry into each state rather than a complete event log; append a separate event history only if a future feature needs it.
- Completing a parent with open children must ask what to do with those children: mark them `done`, mark them `wont`, or cancel completing the parent. Do not leave open children silently under a completed parent.
- Completed tasks move to `tasks/done/YYYY-MM/` using the user's local completion month. Trashed tasks move to `tasks/trash/`. Restore returns a task to its valid active location and sets status to `open`.
- Trash is reversible. Permanent deletion is available only from Trash, after explicit confirmation. Parent/child operations must explain their scope before applying.

### Areas, Projects, Tasks

- Areas and Projects can be created, edited, archived, and unarchived. Projects may optionally belong to one Area.
- Tasks may be Inbox tasks, assigned directly to an Area, or assigned to a Project. When assigned to a Project, the Area is derived through the Project.
- Tasks have title, Markdown body, status history, parent/area/project relationship, and flag. Dates, tags, repeat rules, reminders, checklist-specific controls, and time tracking are deferred to later plans.
- Areas and Projects retain optional color and Phosphor icon fields, exposed through small curated choices. Duplicate names are allowed and must be disambiguated by context.
- Tasks can be promoted to Projects. Promotion is available for root Tasks not already inside a Project. It converts the task record to a Project while preserving its stable ID, name/body, and Area; immediate child Tasks become top-level tasks in the new Project, while deeper descendants remain attached to their task parents. The operation must be transactional from the user's perspective and must not overwrite an existing file.

### Navigation and views

- The app has three main tabs: **Act**, **Time**, and **View**.
- Act contains Areas, Projects, and Tasks, each with its own sub-screens. Do not cram management of all three into one screen.
- Time contains the time tracker (placeholder until Plan 04).
- View contains Calendar and Stats (placeholders until their plans).
- Within Act, provide separate list/detail/edit screens for Areas, Projects, and Tasks. Tasks has Inbox, All Active, Flagged, Area/Project scoped views, Completed, and Trash. Completed and Trash are secondary destinations.
- Inbox contains unassigned root tasks; subtasks appear nested under their visible parent. Area and Project views include descendants through linked relationships.
- Search matches task titles only in this plan. Note-body search is deferred.
- Do not add a dedicated quick-add feature now. Provide ordinary create-task actions within task screens.
- Do not persist manual drag-and-drop ordering now. Lists use deterministic newest-created-first ordering, then title and ID tie-breakers. Custom ordering can be added later with an explicit sync-safe rule.

### Safe edits across sync

- Best-effort revision protection is in scope: capture a content hash when a record is loaded for editing, compare it before saving, and refuse a stale save with actions to reload or cancel. Do not attempt an automatic merge.
- A detected Syncthing conflict copy blocks writes and is shown with an actionable message.
- Use content hashes rather than only mtime/size because timestamp precision and provider metadata vary. Android SAF writes are in-place and not guaranteed atomic; report success only after the provider stream closes.

## Scope

### Included

- Area and Project list/detail/create/edit/archive/unarchive flows.
- Task list/detail/create/edit/flag/unflag/complete/reopen/won't-do/trash/restore/permanent-delete flows.
- Parent/subtask creation and navigation, multi-level nesting, child status decisions on parent completion, and safe parent trash behavior.
- Task promotion to Project for eligible root tasks.
- Inbox, All Active, Flagged, Completed, Trash, Area, and Project task views.
- Title-only task search and deterministic sorting.
- Typed Rust-owned record operations, indexed list queries, link resolution, content-hash stale-edit protection, and clear errors.
- Linux and Android SAF parity for the confirmed workflows.
- Schema and architecture documentation updates where they describe confirmed behavior.

### Deferred

- Due/start dates, tags and tag inheritance, recurrence, reminders, calendar/time-blocking logic, statistics, time tracking, Pomodoro, bulk actions, drag-and-drop ordering, note-body search, rich-text/checklist UI, attachments, imports, migrations, accounts, and backend services.
- Full conflict resolution/merge UI. This plan blocks unsafe writes and explains conflicts but does not merge them.
- Theme editor. Keep appearance tokens centralized in a small CSS variable set.

## File format decisions

Any file-format or folder-layout change must update `docs/FORMAT.md` in the same implementation commit and follow `.agents/skills/format-change/SKILL.md`.

### Candidate records

Area and Project files remain Markdown plus YAML frontmatter under `areas/<id>.md` and `projects/<id>.md`. Task files remain under `tasks/<id>.md`, `tasks/done/YYYY-MM/<id>.md`, and `tasks/trash/<id>.md`.

```yaml
---
id: "t1u2v3w4"
title: "Choose a training plan"
area: "a1b2c3d4"
project: ""
parent: ""
flag: "red"
status:
  open: "2026-12-14T09:00:00+05:30"
  done: "2026-12-14T10:00:00+05:30"
---
Task notes remain in the Markdown body.
```

- Exactly one of `area` and `project` is set on a task; a Project's Area is derived. A subtask links to `parent`; its effective Area/Project comes from the nearest ancestor unless overridden by an explicit local assignment approved by validation.
- The sample is illustrative; implementation must confirm actual serializer behavior, timestamp format, empty-reference convention, and whether nested YAML maps round-trip losslessly before locking it into `docs/FORMAT.md`.
- Preserve unknown YAML field blocks, comments, scalar spelling, nested unknown data, and Markdown body on every edit.
- The current format uses IDs for links and names for display; never derive file paths from editable names.

## Technical approach

### Domain and storage

- Audit Plan 01 storage/index APIs before adding new ones. Keep filesystem/path validation, YAML parsing, relationship validation, promotion, lifecycle moves, conflict checks, and index maintenance in Rust.
- Extend typed `AppContext` record APIs for listing/querying Areas, Projects, and Tasks. Components must not import sibling module internals or scatter raw `invoke` commands.
- Add typed list/get/create/update/archive/restore/flag/status/trash/promote operations. Compound operations (complete parent with child decisions, promote task, reparent before trash) must succeed or report failure without leaving frontend state falsely committed.
- Query indexed summaries for lists; read full Markdown only for selected detail/editor content. Refresh index after mutations, workspace resume, and explicit refresh.
- Resolve effective inherited values dynamically from IDs. Do not persist copied defaults. Archived ancestors remain linkable. Missing ancestor links are shown as broken context, not silently erased.
- Validate parent cycles, self-parenting, invalid status transitions, archived assignment targets, duplicate IDs/path collisions, and invalid promotion targets at the command boundary.
- On edit, include a source content hash. Re-read/hash before save; if different, do not overwrite and offer reload/cancel. Recheck conflict files immediately before mutation.
- Desktop file updates use temp-file replacement where supported. Android SAF updates use the selected provider directly; only report success after closing output streams.

### UI structure

- Replace the current shell's placeholder tabs with Act / Time / View as top-level navigation. Keep Diagnostics accessible during development without making it one of the three product tabs.
- Act provides distinct Areas, Projects, and Tasks sub-screens, with a breadcrumb/context path for Area → Project → Task → Subtask.
- Detail/edit navigation preserves the source list, filters, and scroll position where practical. Use dedicated sub-screens; avoid stacking modals.
- Provide clear save/cancel behavior and unsaved-change protection. Required titles/names are trimmed and validated.
- On Android, maintain touch targets, safe areas, keyboard resizing, Android back behavior, and independently navigable sub-screens. Test with the USB cable disconnected after installation where feasible.
- Keep empty/error states specific and useful. Avoid generic promotional/reassurance copy.

## Implementation sequence

### 1. Domain model and schema

- [ ] Audit current codecs, index DTOs, desktop storage, and SAF bridge; record mismatches before changing interfaces.
- [ ] Define Area/Project/Task types, status timestamp map, flags, relationship rules, inheritance resolver, and promotion eligibility.
- [ ] Confirm status timestamp serialization and empty ID representation with Rust round-trip tests, then update `docs/FORMAT.md` and `docs/SPEC.md`.
- [ ] Add Rust tests for nested YAML preservation, unknown fields/body, inheritance precedence and overrides, archived parent references, parent cycles, status transitions, and hash revisions.

### 2. Typed data operations

- [ ] Implement indexed list/filter/search queries and get-by-ID in `AppContext` and Rust.
- [ ] Implement create/edit for Areas, Projects, and Tasks with strict path validation and stable IDs.
- [ ] Implement archive/unarchive, flags, status transitions, completion moves, trash/restore, and explicit permanent deletion.
- [ ] Implement parent completion prompts with child `done` / `wont` / cancel choices.
- [ ] Implement parent trash flow requiring explicit subtree trash or child reparenting before moving the parent.
- [ ] Implement task-to-project promotion preserving stable ID and updating immediate children in one guarded operation.
- [ ] Implement content-hash stale-edit rejection and Syncthing conflict refusal on Linux and SAF.
- [ ] Update index after each successful compound operation; verify old paths and stale rows disappear.

### 3. Act navigation and Areas/Projects

- [ ] Add three top-level tabs: Act, Time, View. Keep Time and View as clean placeholder surfaces with their eventual sub-screen structure.
- [ ] Build separate Area list/detail/edit screens, including archive/unarchive and curated color/icon choices.
- [ ] Build separate Project list/detail/edit screens, including optional Area assignment and project task list.
- [ ] Add Area/Project selectors that show hierarchy and exclude archived options for new assignments.
- [ ] Add context breadcrumbs and broken-link display for archived/missing ancestors.

### 4. Tasks and subtasks

- [ ] Build distinct Inbox, All Active, Flagged, Completed, Trash, Area, and Project screens.
- [ ] Implement deterministic sorting and title-only search without loading all note bodies into list state.
- [ ] Add task details/editor for title, Markdown body, Area/Project/parent links, flags, and status actions.
- [ ] Add multi-level subtasks, parent navigation, and child creation/edit/status actions.
- [ ] Add promotion to Project on eligible root tasks, with a preview of the Project created and children moved.
- [ ] Add parent complete and parent trash decision flows; never silently leave open children attached to a completed task or orphan children on trash.
- [ ] Preserve list context when returning from detail/edit.

### 5. Accessibility and platform polish

- [ ] Verify keyboard navigation, labels, focus restoration, title validation, and confirmation dialogs on desktop.
- [ ] Verify Android safe areas, keyboard behavior, back navigation, scroll state, and touch access to every action.
- [ ] Test long/duplicate names, long notes, empty collections, archived links, nested subtasks, and malformed files.
- [ ] Keep the appearance system limited to a concise group of CSS variables; do not add a theme editor.

### 6. Verification and close

- [ ] Add/adjust tests for Rust transitions/resolvers/codecs and frontend collection filters/status prompts.
- [ ] Run `.agents/skills/verify/SKILL.md`: `pnpm check`, `pnpm test`, `pnpm build`, `cargo check`, and `cargo test`.
- [ ] Build and install Android debug APK; exercise the core flows on a real device and verify the app works after disconnecting USB.
- [ ] Test Linux desktop with a real selected workspace.
- [ ] Manually test: Area → Project → Task → Subtask and Area → Task; inheritance changes after editing ancestor values; local overrides; archive/unarchive; flags; task promotion; parent complete child choices; trash/reparent behavior; restore/permanent delete; restart; external edit hash conflict; Syncthing conflict copy.
- [ ] Verify unknown fields and Markdown bodies survive each representative edit on Linux and Android.
- [ ] Update `docs/SPEC.md`, `docs/FORMAT.md`, `docs/ARCHITECTURE.md`, `docs/DESIGN.md`, and `CHANGELOG.md` to match verified implementation; clearly label any still-unverified proposal.
- [ ] Commit reviewable slices on `feat/02-areas-projects-tasks`, push the completed branch, and merge only when the user accepts the milestone.

## Acceptance criteria

- Three top-level tabs exist: Act, Time, View; Act contains navigable Areas, Projects, and Tasks sub-screens.
- Confirmed hierarchy works, inherited properties update dynamically, and local overrides remain local.
- Area/Project archive retains descendant links; task parent lifecycle actions never silently orphan or leave open children beneath a completed parent.
- Areas, Projects, and Tasks support the included CRUD/lifecycle workflows; tasks can be flagged and eligible root tasks can be promoted to Projects.
- Status history is stored in nested YAML timestamps and current status is derived consistently.
- A stale editor cannot silently overwrite a changed file; Syncthing conflicts block writes.
- Unknown YAML and Markdown content survive edits; desktop and Android results match.
- Required automated checks pass and the core user flows are manually exercised on Linux and Android.

## Deferred milestones

- **Plan 03:** dates, tags/inheritance, repeats, reminders, and schedule semantics.
- **Plan 04:** time tracker and Pomodoro.
- **Plan 05:** Calendar and Stats behavior.
- **Plan 06:** richer conflict inspection/resolution and broader phone polish.
