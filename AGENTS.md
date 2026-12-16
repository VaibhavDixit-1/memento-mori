# Memento Mori

Local-first TickTick + Toggl style app: areas -> projects -> tasks and time tracker (calendar later).
Plain files in one synced folder are the source of truth. No backend.

## Stack
- **Frontend**: SvelteKit (`@sveltejs/adapter-static`, SPA mode with `ssr = false`), Svelte 5 (runes only), TypeScript (`strict: true`, `checkJs: true`), Vite 8
- **UI components**: Bits UI primitives with local shadcn-svelte generated components; Tailwind CSS v4
- **Backend / Native**: Rust (edition 2024), Tauri 2 (`src-tauri/src/lib.rs` entry point, Linux desktop + Android)
- **Package manager**: `pnpm` (use `pnpm-lock.yaml`; do not introduce npm/yarn lockfiles)
- **Theme**: Dark only for v1

## Repository Map
- `src/routes/` — SvelteKit SPA shell and global styles
- `src/lib/` — shared frontend core, typed Tauri wrappers, utilities, and UI components
- `src/modules/<name>/` — app feature modules, auto-loaded by the shell
- `src-tauri/src/` — Rust commands, storage, indexing, and record logic
- `src-tauri/plugins/` — project-owned native plugins, including Android SAF support
- `src-tauri/capabilities/` — Tauri permissions
- `src-tauri/gen/android/` — generated Android project plus tracked Android integration source
- `static/` — files copied directly into the frontend build
- `docs/` — product spec, architecture, formats, design, and development notes
- `docs/plans/` — milestone plans and decisions
- `.agents/skills/` — project-specific agent workflows
- `test-vault/` — ignored local workspace for exercising app file writes; select it through Diagnostics

Before exploring, use this map and the linked docs. Do not spend time scanning generated or dependency directories (`node_modules/`, `build/`, `dist/`, `.svelte-kit/`, Rust `target/`, or Android Gradle build output) unless the task is specifically about them. Preserve source assets such as `static/` and `src-tauri/icons/`.

## Command Output
- Use `pnpm` commands, not npm. For dependency installation, use `pnpm install --silent` when normal diagnostics are not needed.
- When invoking Vite directly for a build, pass `--logLevel error`; preserve the command's exit status.
- Keep output concise when inspecting files and build logs. If a quiet command fails or hides useful context, rerun only the relevant command with normal diagnostics.

## Working Style (Vibecoding)
- **Move fast, build cleanly.** Make substantial, cohesive progress rather than tiny overly cautious steps. Refactor nearby code freely when it improves clarity or removes duplication.
- **Keep project guidance current.** Treat `AGENTS.md`, everything under `.agents/` and `docs/`, and `CHANGELOG.md` as working project files. Update them when implementation or decisions change, and revise or remove immature AI-generated guidance when it no longer fits. Do not preserve wording just because it is already documented.
- **Keep product copy personal and useful.** Avoid generic marketing or reassurance copy such as “Your files stay yours”; this is a personal app and its interface should focus on useful actions and information.
- **Keep appearance theming simple.** Centralize the main visual choices in a small set of CSS variables so a future in-app theme editor can be built without exposing a large collection of individual controls. This is a future direction, not a current feature requirement.
- **Dependencies**: Add well-maintained npm packages, Rust crates, or official Tauri plugins when useful without stopping to ask. Avoid bloated UI frameworks; shadcn-svelte is permitted as a source generator for local components, not as a runtime component library (see `docs/DESIGN.md` and UI Components).
- **Ambiguities**: Follow settled decisions in `docs/SPEC.md` and `docs/FORMAT.md`. For minor unspecified UI/implementation details, pick a sensible default, implement it, and mention it in your summary. Only stop to ask on major product forks or conflicting specs.
- **No migration/legacy code**: App is built from scratch. Exception: when rewriting user data files, always preserve unknown fields (`docs/FORMAT.md`).

## Git Workflow
- **Keep work in the current checkout**: Git branches are references, not separate folders. Switching branches changes the files visible in this working directory. Do not create worktrees, clones, or parallel feature branches unless the user asks.
- **Branch only when requested or clearly needed**: Continue on the current task branch when one exists. Do not create a fresh branch for each follow-up or adjacent slice. If the user explicitly requests a branch from `main`, inspect status and branch history first, create exactly that branch, and preserve existing work.
- **Integrate related local work**: Before creating a branch from `main`, inspect local branches and their commits for relevant existing work; do not assume `main` contains it. Bring related committed work into the requested task branch before continuing, and verify its files are present in the active checkout. Do not leave required work only on a sibling branch or retrieve it by switching the shared checkout.
- **Before switching branches**: Inspect `git status` and the current branch. Never discard, stash, reset, or overwrite user changes to make a switch succeed. Explain if a requested switch would change the visible project files, and keep all existing work reachable.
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
- Do not call a screen "shadcn-style" because it imports one Button. Build screens from shared shadcn-svelte components and semantic tokens; raw buttons, custom one-off control styles, Unicode action symbols, and letter-as-icon substitutes are not acceptable for normal app UI.
- Use the configured Phosphor icon components for all visual icons. Common actions are icon-only with a clear `aria-label` and a shadcn Tooltip; navigation keeps concise text labels for orientation.
- Use actual icon components in curated icon pickers and show the chosen icon in Area/Project rows. Never derive an icon from a string's first letter.
- Before adding visual UI, inspect the affected screen at desktop and phone sizes in a browser. Compare against `docs/DESIGN.md`, fix overflow and inconsistent control sizing, and do not report a visual fix based only on typecheck/build.
- Favor reusable composition over dense inline markup and per-screen CSS. Let generated local UI components carry interaction, focus, hover, disabled, and dark-theme styling; screen styles should express layout only.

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
