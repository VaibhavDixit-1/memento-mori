# Memento Mori

Local-first TickTick + Toggl style app: areas -> projects -> tasks and time tracker (calendar later).
Plain files in one synced folder are the source of truth. No backend.

## Stack
- **Frontend**: SvelteKit (`@sveltejs/adapter-static`, SPA mode with `ssr = false`), Svelte 5 (runes only), TypeScript (`strict: true`, `checkJs: true`), Vite 8
- **Backend / Native**: Rust (edition 2024), Tauri 2 (`src-tauri/src/lib.rs` entry point, Linux desktop + Android)
- **Package manager**: `pnpm`
- **Theme**: Dark only for v1

## Working Style (Vibecoding)
- **Move fast, build cleanly.** Make substantial, cohesive progress rather than tiny overly cautious steps. Refactor nearby code freely when it improves clarity or removes duplication.
- **Keep project guidance current.** Treat `AGENTS.md`, everything under `.agents/` and `docs/`, and `CHANGELOG.md` as working project files. Update them when implementation or decisions change, and revise or remove immature AI-generated guidance when it no longer fits. Do not preserve wording just because it is already documented.
- **Keep product copy personal and useful.** Avoid generic marketing or reassurance copy such as “Your files stay yours”; this is a personal app and its interface should focus on useful actions and information.
- **Keep appearance theming simple.** Centralize the main visual choices in a small set of CSS variables so a future in-app theme editor can be built without exposing a large collection of individual controls. This is a future direction, not a current feature requirement.
- **Dependencies**: Add well-maintained npm packages, Rust crates, or official Tauri plugins when useful without stopping to ask. Avoid bloated UI frameworks (see `docs/DESIGN.md`).
- **Ambiguities**: Follow settled decisions in `docs/SPEC.md` and `docs/FORMAT.md`. For minor unspecified UI/implementation details, pick a sensible default, implement it, and mention it in your summary. Only stop to ask on major product forks or conflicting specs.
- **No migration/legacy code**: App is built from scratch. Exception: when rewriting user data files, always preserve unknown fields (`docs/FORMAT.md`).

## Git Workflow
- **Branching**: Keep `main` working. For a new plan, feature, or multi-file change, create a branch off `main` (e.g., `feat/01-diagnostics`, `feat/core-storage`, `fix/android-saf`). If already on the task's branch, stay on it.
- **Commits**: Commit at meaningful checkpoints (completed plan step, working feature slice, or end of milestone) with clear imperative messages (e.g., `feat(core): add file storage and parser`). Do not micro-commit every small edit.
- **Safety**: Never force-push or rewrite shared history. Ensure generated build outputs stay ignored.
- **Autonomous Git workflow**: Apply this workflow without waiting for a separate request at every checkpoint. Create a focused branch from `main` before a new plan, feature, or multi-file change; commit completed, reviewable slices with clear messages; and push completed branches or merged `main` changes when they are ready to share. Keep `main` working and do not push unfinished work. If a new generated artifact is not covered, update `.gitignore` when it is introduced. Never force-push, rewrite history, or stage unrelated user changes; preserve and report pre-existing edits.
- **Changelog**: Add user-facing / milestone entries under `## [Unreleased]` in `CHANGELOG.md` at the end of a milestone or significant feature.

## Stack & Code Health Rules
- **SvelteKit SPA**: Never use SSR or server-only SvelteKit files (`+page.server.ts`, `+server.ts`, `$env/static/private`).
- **Svelte 5 only**: Use runes (`$state`, `$derived`, `$effect`, `$props`, `$bindable`) and snippets (`{@render ...}`). Never use Svelte 4 syntax (`export let`, `$:`, `createEventDispatcher`, `on:click`, `<slot />`). Use `$derived` instead of `$effect` for computed state.
- **TypeScript**: Keep types strict. Wrap Tauri `invoke` calls in typed helper functions rather than scattering raw command strings across components.
- **Tauri 2 plugins & capabilities**: Adding any Tauri plugin requires all 3 steps:
  1. Add Rust crate (`src-tauri/Cargo.toml`) and JS package (`package.json`).
  2. Register `.plugin(...)` in `src-tauri/src/lib.rs`.
  3. Grant its permissions in `src-tauri/capabilities/default.json`.
- **Rust & IPC**: Keep heavy filesystem, parsing, indexing, and watching work in Rust (async commands or `spawn_blocking`, never block the main thread). Split Rust code into clean modules under `src-tauri/src/` and add `#[cfg(test)]` unit tests for core logic.
- **Android**: User-picked synced folders use Android SAF (`content://`) rather than raw desktop paths. Keep mobile layouts touch-friendly with safe-area insets.
- **Modules**: Features live under `src/modules/<name>/`, auto-loaded by the core. Modules read other modules' data through `ctx` lookups by ID, not direct cross-module imports.
- **Formats**: Any change to user file formats/layouts must update `docs/FORMAT.md` in the same commit (see `format-change` skill).

## Verification
- Run the `verify` skill (`.agents/skills/verify/SKILL.md`) before reporting work as done. Report honestly what passed, failed, or could not run (e.g., Android device build).

## Where to Look
- **Development & stack reference**: `docs/DEVELOPMENT.md`
- **Product spec & decisions**: `docs/SPEC.md`
- **File formats**: `docs/FORMAT.md`
- **Module & storage architecture**: `docs/ARCHITECTURE.md`
- **UI design & style**: `docs/DESIGN.md`
- **Milestones & prompts**: `docs/plans/` and `docs/prompts/`
- **Agent skills**: `.agents/skills/` (`verify`, `new-module`, `format-change`)
