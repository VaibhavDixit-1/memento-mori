# Spec

Product scope and settled decisions. Feature details remain intentionally lightweight until each module is built.

## Product
TickTick + Toggl style personal app: areas/projects, tasks, and a 24/7 time tracker in v1; calendar view later.
Data is plain files in one folder synced between phone and laptop with Syncthing. No backend, no accounts.
Phone: track time, quick-add tasks. Laptop: organize, time block.

## Hierarchy
Area > Project > Task > Subtask.
- Subtasks are real tasks with a `parent`.
- A task can have no project or area (Inbox).
- Tags are inherited down the chain (area > project > parent task > task > time entry). Each level can add its own.

## Tasks
- Storage: one Markdown file per task (`tasks/<id>.md`, completed archived under `tasks/done/YYYY-MM/<id>.md`, trashed under `tasks/trash/<id>.md`).
- Core concept: title, note, status, start/due dates, tags, parent, project/area, time blocks, repeat rule, reminder. Exact field details will be refined when building the tasks module.
- Checklists are `- [ ]` lines in the note.
- Repeats: full rules (`due`, `completion`, or `catchup`), with completions logged in the task.
- Delete moves to trash (`status: "deleted"`). Emptying trash is manual.

## Time tracker
- One timer at a time. Starting a new one stops the old.
- Never idle: stopping falls back to an empty "Other" entry (24/7 tracking; sleep is an area).
- An entry links to at most one of: task, project, area, or nothing.
- Entries store only the direct link; project, area, and inherited tags are resolved dynamically.
- Entries are editable; gaps/overlaps prompt the user (fill, allow, or keep).
- Pomodoro defaults live on area/project and are editable from the running timer.

## Areas and projects
Each is a file (`areas/<id>.md`, `projects/<id>.md`) with name, color, icon (Phosphor), notes, status (`active`/`archived`), default tags, pomodoro (and `due` / `area` on projects).

## Phone navigation
Bottom tabs (`Tasks`, `Time`, `Projects`, later `Calendar`) and a quick-add button. Running-timer bar shows on the Time tab.

## Keyboard and command access
- The app should be keyboard-centric on desktop, with letter-based and sequential shortcuts preferred where they fit over modifier-heavy combinations.
- Provide a command palette and a dedicated search bar, each available through a keyboard shortcut. Exact shortcut sequences and command scope remain to be designed with the relevant modules.
- Keyboard access complements the phone's touch-first navigation; core actions must remain usable without a physical keyboard.

## Not doing
- Imports from other apps, compatibility or migration code.
- Backend or accounts.
- Light theme (v1).
- Calendar, subtask drag and drop, and Android persistent running-timer notification until after v1.

## Related
`yt.py` is a separate future script writing video tasks into the same synced folder once formats are finalized.

## Settled / Open
- **Settled**: One Markdown file per task (`docs/FORMAT.md`). Unknown fields must always round-trip untouched so schemas can evolve cleanly.
- **Verify in Plan 01**: Android SAF folder access & persistence, notifications, and virtualized 5k-row scroll performance on Tauri 2.
- **Later**: Calendar UI (likely a thin wrapper around a calendar library or custom grid).
