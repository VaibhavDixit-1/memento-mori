# Plan 01: Core foundation, permissions & diagnostics

Goal: Build all shared, inevitable infrastructure for Memento Mori on **Linux and Android** (permissions, platform-agnostic folder storage, lossless Markdown/YAML + JSONL codecs, local index cache, file watcher, module loader, dark responsive shell, notifications, virtualized list, and a Diagnostics screen to verify everything). **No full product feature UI yet** — keep entity schemas flexible with unknown-field preservation so later milestones can iterate freely.

## Steps
- [x] **Clean template & set up test tooling**:
  - Remove Tauri template demo code (`greet` command in `src-tauri/src/lib.rs`, demo markup/styles in `src/routes/+page.svelte`).
  - Add `vitest` (and `"test": "vitest run"` in `package.json`) for TypeScript unit tests.
- [x] **Dark responsive app shell & style tokens**:
  - Add CSS variables matching `docs/DESIGN.md` (pure black background, charcoal surfaces, subtle border/text tokens, `8px/12px/16px` radius scale, safe-area inset padding for mobile).
  - Install `@phosphor-icons/svelte` (or equivalent tree-shakeable Phosphor icon package).
  - Build minimal navigation shell (mobile bottom bar + desktop sidebar/nav) driven by auto-loaded modules, plus clean placeholder slots for future modules (`Tasks`, `Time`, `Projects`, `Calendar`).
- [x] **Platform storage & permissions (Linux + Android SAF)**:
  - Persist selected root folder path/URI and a per-install random `device_id` in app-private storage.
  - Ensure standard folder layout (`areas/`, `projects/`, `tasks/`, `tasks/done/`, `tasks/trash/`, `time/`) can be initialized on demand.
  - Desktop: folder picker + atomic `std::fs` operations (`list_tree`, `read_text`, `write_text_atomic`, `append_line`, `move_file`, `delete_file`) + file watcher emitting change events.
  - Android: SAF directory picker (`ACTION_OPEN_DOCUMENT_TREE`) with persisted URI permissions across restarts (`takePersistableUriPermission`) + Android bridge implementing the same file operations over `ContentResolver`/`DocumentFile`, plus Android manifest/capability permissions and app-resume refresh.
- [x] **Lossless file codecs (Rust + unit tests)**:
  - Markdown + YAML frontmatter parser/serializer preserving **all unknown fields** verbatim and quoting YAML strings/dates consistently (`docs/FORMAT.md`).
  - JSONL line parser/serializer/editor for `time/YYYY-MM.<device>.jsonl` preserving unknown keys.
  - Short random ID generator + Syncthing conflict file detection (`*.sync-conflict-*`).
  - Unit tests covering round-trips, unknown-field preservation, malformed input handling, and conflict filename detection.
- [x] **Local index cache (Rust, app-private storage)**:
  - Persistent rebuildable index (e.g. SQLite via `rusqlite` bundled) tracking relative path, mtime/size, record kind (`area`, `project`, `task`, `done_task`, `trashed_task`, `time`), minimal indexed fields (`id`, `title`/`name`, `status`, raw/JSON extra metadata), and detected conflict files.
  - Incremental sync (re-parse only changed files, remove deleted ones) + full `rebuild_index` command.
- [x] **Module loader, typed `ctx`, notifications & virtualized list**:
  - Typed Tauri IPC wrappers in `src/lib/core/` (no raw `invoke` in UI components).
  - `import.meta.glob` auto-loader for `src/modules/*/index.ts` and `AppContext` (`storage`, `records`, `events`, `notifications`).
  - Wire `tauri-plugin-notification` (Cargo + npm + `lib.rs` + `capabilities/default.json` + Android permissions) with a clean `requestPermission` / `schedule` / `cancel` helper.
  - Reusable virtualized list component capable of smooth scrolling for 5,000+ items on desktop and Android WebView.
- [x] **Diagnostics module (`src/modules/diagnostics/`)**:
  - Folder check: pick folder, persist across restarts, run read/write/atomic-rewrite/list/delete round-trip, create/list sample folder layout, inspect index counts & detected Syncthing conflicts, trigger index rebuild.
  - Notification check: request permission, schedule a test notification (e.g. 5s or 1m ahead), show status/errors.
  - Virtualized list check: render and scroll 5,000 items smoothly with FPS/render info.
- [x] **Verify & wrap up**:
  - Update `CHANGELOG.md` under `[Unreleased]`.
  - Run `verify` (`pnpm check`, `pnpm test`, `pnpm build`, `cargo check`, `cargo test`) and check Android build (`pnpm tauri android build` if Android SDK/NDK is configured, or report exact toolchain status).
  - Commit cleanly on a feature branch (e.g. `feat/01-core-foundation`).

## Done when
- App runs on Linux and shows the dark shell + Diagnostics module with working folder persistence/IO, index cache, notifications, and 5k-item virtualized list.
- All Rust & TypeScript unit tests, `pnpm check`, and `pnpm build` pass.
- Android build succeeds (or exact missing Android SDK/NDK setup is reported cleanly without blocking the rest).

## Out of scope
Full Tasks, Projects, Areas, Time Tracker, Calendar business logic or detailed UX forms.
