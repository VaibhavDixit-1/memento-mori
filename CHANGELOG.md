# Changelog

All notable changes to Memento Mori are documented here.
Add entries under `[Unreleased]` at the end of a milestone or significant feature.

## [Unreleased]

### Added
- Initial Tauri 2 + SvelteKit (Svelte 5) + Rust + Android project scaffold.
- Repository documentation and project workflow guidance.
- Added the dark responsive shell, auto-loaded diagnostics and future module placeholders, typed storage and notification helpers, SAF folder access on Android, Linux file operations, Markdown/JSONL codecs, a rebuildable index cache, and a virtualized 5,000-row diagnostics list.
- Added the Act / Time / View navigation and Area and Project create, edit, archive, and unarchive screens. Rust owns their record writes, revision checks, and indexed list summaries on Linux and Android SAF.
- Added indexed task collections, task create/edit/flag/status and lifecycle operations, nested task presentation, child decision controls, restoration, permanent deletion from Trash, and promotion of eligible root tasks to Projects.
- Added the CachyOS/Arch pacman build and install script with local installation instructions.
- Finalized Plan 02 format and product documentation for Area, Project, Task, flags, status history, hierarchy, and lifecycle behavior.

### Fixed
- Replaced fragile native Area/Project color and icon selects with explicit accessible choice controls and aligned common app actions with the icon-only UI direction.
- Added colored task flags (red, yellow, green, blue) with read compatibility for existing boolean flags and no eager file migration.
- Made Android SAF writes work across document providers, corrected Android text reads, and documented debug APK installation and device testing.
- Removed obsolete UI-mode guidance and bundled skill copies. Clarified Git guidance to keep existing work in the current checkout and avoid unrequested parallel branches or worktrees.
