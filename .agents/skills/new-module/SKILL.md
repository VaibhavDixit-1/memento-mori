---
name: new-module
description: Use when adding a feature module (tasks, time, calendar, etc.) to the app shell.
---

# New module

1. Read the module contract in `docs/ARCHITECTURE.md`.
2. Create `src/modules/<name>/index.ts` exporting the module object, and keep its Svelte components/logic in `src/modules/<name>/`.
3. Do not edit the core router/registry to register it — modules are auto-loaded via `import.meta.glob`.
4. Read other modules' data only through `ctx` lookups by ID (no direct imports across `src/modules/*`).
5. If the module introduces or changes any user data file format, update `docs/FORMAT.md` as well (see `format-change` skill).
6. Add unit tests for parsing or core module logic where appropriate.
7. Run the `verify` skill.
