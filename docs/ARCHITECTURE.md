# Architecture

Memento Mori is a local-first Tauri app. Markdown and JSONL files in the selected synced folder are authoritative; the application cache is rebuildable.

## Layer split

- **Performance goal**: Keep the interface responsive by doing filesystem, parsing, indexing, and other expensive or platform-bound work in Rust. Keep web technologies focused on rendering and interaction, with lightweight typed glue across IPC; choose the boundary based on measured cost rather than moving code to Rust solely for language uniformity.
- **Rust (`src-tauri/src/`)** owns relative-path validation, desktop and SAF record access, Markdown/YAML parsing and serialization, revision hashes, relationship/lifecycle validation, atomic desktop writes, and the SQLite index.
- **Android SAF plugin (`src-tauri/plugins/saf/`)** owns only provider operations: selecting the tree, listing entries, reading and writing documents, moving and deleting files. Rust performs record parsing and index work after those provider calls.
- **TypeScript core (`src/lib/core/`)** contains typed IPC helpers, app context, module loading, event subscriptions, and notification helpers. UI code does not issue raw Tauri commands.
- **Feature modules (`src/modules/<name>/`)** provide Act (Areas, Projects, Tasks), Time, View, and Diagnostics screens. Modules access shared data through typed core APIs and look records up by ID.

## Record operations

`core::records` exposes list, get, create, update, archive, task flag/status, trash/restore/delete, and promotion operations. Updates carry a SHA-256 revision of the source file; Rust rereads the file before saving and rejects stale revisions. Creation and updates validate names, task relationships, parent cycles, and assignment targets. Paths are fixed by record kind and stable ID, never by user-entered names. Compound task moves preflight destinations and attempt rollback if a provider operation fails.

`core::index` maintains a rebuildable SQLite cache in app-private storage. It tracks workspace paths, content hashes, modification metadata, IDs, titles, current statuses, and frontmatter summaries. Linux filesystem notifications refresh it; Android refreshes through Rust over SAF on explicit refresh and app foreground. Lists read indexed summaries, while detail screens fetch full Markdown documents. SAF Kotlin performs provider operations only and does not parse or index record files.

Task list queries use the SQLite index and resolve Area/Project context dynamically through each task's parent links. Status history is read from its timestamp map; tasks use distinct active, completed, and Trash locations. Android index/list work runs in Rust over SAF provider results, rather than parsing records in Kotlin.

## Platform storage

- **Linux** reads the selected workspace through `std::fs`. Writes use temp-file replacement where supported.
- **Android** stores the persisted SAF tree URI in app-private preferences. Rust requests provider file operations through the plugin; provider writes are in-place, and success is returned only after output streams close.
- Every workspace path is relative and rejects absolute paths and parent traversal. Conflict copies are detected before mutation.

## Sync and malformed data

The index can be rebuilt from the synced folder at any time. External edits are refreshed on Linux by the watcher and on Android when the app returns to the foreground. Edit revisions use content hashes rather than mtime and size. Malformed records are not converted into empty records for saving; they stay read-only until corrected.
