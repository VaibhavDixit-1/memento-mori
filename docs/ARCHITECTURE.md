# Architecture

Small Rust + TypeScript core plus auto-loaded feature modules.

## Layer split (Rust vs TypeScript)
- **Rust (`src-tauri/src/`)**: owns heavy/platform work — desktop & Android SAF folder access, file reads/writes/moves/appends, Syncthing conflict detection, lossless YAML frontmatter & JSONL parsing/serialization, rebuildable local index cache in app-private storage, file watching, and Tauri plugin registration. Desktop writes use temp-file replacement; Android SAF writes go through the selected document provider and overwrite the document in place because SAF providers do not offer a portable atomic-replace operation.
- **TypeScript Core (`src/lib/core/`)**: typed wrappers over Tauri IPC commands, active workspace state, event bus (bridging file-change events from Rust), record lookups by kind/ID, `import.meta.glob` module loader, and the responsive app shell + shared UI primitives (virtualized list, notifications helper).
- **Feature Modules (`src/modules/<name>/`)**: `tasks`, `time`, `projects`, `calendar` (later), `diagnostics` (dev/health). Each exports a module definition from `src/modules/<name>/index.ts`, is auto-loaded without editing core, and reads other modules' records only through `ctx` lookups by ID (never direct cross-module imports).

## Module contract (sketch)
```ts
export interface AppModule {
  id: string;
  title: string;
  icon?: string;
  order?: number;
  component: Component; // Svelte 5 component
  onLoad?(ctx: AppContext): void | Promise<void>;
  onFilesChanged?(paths: string[]): void;
}
```
`ctx` exposes:
- `storage`: folder selection/status, conflict list, low-level relative file helpers
- `records`: indexed record queries & lookups by kind and ID (areas, projects, tasks, time entries)
- `events`: subscribe/emit app events (e.g. `files-changed`, `index-rebuilt`, `folder-changed`)
- `notifications`: permission check & local notification scheduling

## Storage & Android SAF
- All paths passed between TS and Rust are **relative to the synced data folder root** (e.g. `tasks/k3x9a2.md`).
- **Desktop (Linux)**: standard filesystem access + file watcher (`notify`), with atomic writes (write temp file + rename).
- **Android**: user picks a folder via Android SAF (`ACTION_OPEN_DOCUMENT_TREE`) with persisted URI permissions (`takePersistableUriPermission`) stored in app-private config. File operations go through an Android SAF bridge (`DocumentFile` / `ContentResolver`) behind the same Rust storage trait so the rest of Rust and TS remain platform-agnostic. On Android, re-scan on app resume/foreground in addition to any active triggers.

## Index cache
- Stored in app-private storage (never inside the synced folder), e.g. SQLite or binary/JSON snapshot.
- Tracks relative path, modified timestamp/size, parsed frontmatter/record metadata, and Syncthing conflict paths (`*.sync-conflict-*`).
- Incremental refresh at startup and on file change: re-parse only modified files, drop missing ones. Can be wiped and rebuilt from the synced folder at any time.

## Sync and conflicts
Syncthing creates `*.sync-conflict-*` copies when two devices edit the same file concurrently. The storage/index layer detects and indexes them separately without crashing, ready for a future conflict-resolution UI. Time files are per device (`time/YYYY-MM.<device>.jsonl`) to minimize conflicts.
