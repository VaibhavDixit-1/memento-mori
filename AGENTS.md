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
- **Dependencies**: Add well-maintained npm packages, Rust crates, or official Tauri plugins when useful without stopping to ask. Avoid bloated UI frameworks; shadcn-svelte is permitted as a source generator for local components, not as a runtime component library (see `docs/DESIGN.md` and UI Components).
- **Ambiguities**: Follow settled decisions in `docs/SPEC.md` and `docs/FORMAT.md`. For minor unspecified UI/implementation details, pick a sensible default, implement it, and mention it in your summary. Only stop to ask on major product forks or conflicting specs.
- **No migration/legacy code**: App is built from scratch. Exception: when rewriting user data files, always preserve unknown fields (`docs/FORMAT.md`).

## Git Workflow
- **Branching**: Keep `main` working. For a new plan, feature, or multi-file change, create a branch off `main` (e.g., `feat/01-diagnostics`, `feat/core-storage`, `fix/android-saf`). If already on the task's branch, stay on it.
- **Commits**: Commit at meaningful checkpoints (completed plan step, working feature slice, or end of milestone) with clear imperative messages (e.g., `feat(core): add file storage and parser`). Do not micro-commit every small edit.
- **Safety**: Never force-push or rewrite shared history. Ensure generated build outputs stay ignored.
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

## UI Components
- Use shadcn-svelte as the source generator for shared UI components. It is the selected component approach, not a reason to add a large runtime UI framework. Generated components live in `src/lib/components/ui/` and can be edited to match `docs/DESIGN.md`.
- Add only the components needed with `pnpm dlx shadcn-svelte@latest add <component>`. Do not paste registry snippets or add the entire component catalog. Check `components.json` and the existing UI folder first.
- Use Tailwind CSS v4 for component variants and routine layout. It is configured through `@tailwindcss/vite` and `src/routes/layout.css`. Keep the shared palette and shape tokens in CSS variables; customize generated defaults to those tokens instead of adding one-off colors or spacing.
- Import only what a screen uses: named imports for single components (for example, `Button` or `Input`), namespace imports for compound components (for example, `Dialog`), and only the Phosphor icons used. Follow the icon library in `components.json`.
- Read `.agents/skills/shadcn-svelte/SKILL.md` when adding or composing these components; use its project aliases and Svelte 5 patterns.

## Verification
- Run the `verify` skill (`.agents/skills/verify/SKILL.md`) before reporting work as done. Report honestly what passed, failed, or could not run (e.g., Android device build).

## Where to Look
- **Development & stack reference**: `docs/DEVELOPMENT.md`
- **Product spec & decisions**: `docs/SPEC.md`
- **File formats**: `docs/FORMAT.md`
- **Module & storage architecture**: `docs/ARCHITECTURE.md`
- **UI design & style**: `docs/DESIGN.md`
- **Milestones & prompts**: `docs/plans/` and `docs/prompts/`
- **Agent skills**: `.agents/skills/` (`verify`, `new-module`, `format-change`, `shadcn-svelte`)

<!-- antislop:start -->
## antislop
For UI, copy, people, mobile layout, code comments, or a pixel clone from a reference, read these installed skill files directly (use these paths even if a same-named global skill exists):
- Core filter, UI, copy, or code comments: `antislop`: `.agents/skills/antislop/SKILL.md`
- UI / visual: `antislop-ui`: `.agents/skills/antislop-ui/SKILL.md`
- Mobile / responsive: `antislop-layoutmobile`: `.agents/skills/antislop-layoutmobile/SKILL.md`
- Code comments: `antislop-code`: `.agents/skills/antislop-code/SKILL.md`
Before starting UI, web, copy, or code comment work, follow the core's "Two Usage Modes" section in strict order: explicit session instruction first, then global preference, then ask. A session instruction always wins. For a resolved mode, say `antislop active: <mode> (session override).` or `antislop active: <mode> (global preference).` once before presenting findings or making edits, using the actual mode and source. Acknowledging the user's request without naming the source does not replace this notice. For a task with no UI, copy, interface, or comment surface, do not load or apply antislop and do not ask the mode question.
Only an explicit choice of antislop during or after selects a session mode. A request to review, audit, or avoid file edits does not select a mode; read the global preference in that case. Another skill's mode does not select antislop's mode.
If the mode is unresolved, ask during/after and end the response; wait for the answer before any UI review, planning, or concept. For read-only tasks, put the active-mode notice only at the start of the final answer, never in progress messages. For editing tasks, announce before the first edit and omit it from the final answer.
To update antislop later: `npx antislop-ai --update`, or run `npx antislop-ai` and pick Overwrite them.
<!-- antislop:end -->
