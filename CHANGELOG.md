# Changelog

All notable changes to Memento Mori are documented here.
Add entries under `[Unreleased]` at the end of a milestone or significant feature.

## [Unreleased]

### Added
- Initial Tauri 2 + SvelteKit (Svelte 5) + Rust + Android project scaffold.
- Repository documentation, `AGENTS.md`, and `.agents/skills/` workflow setup.
- Added the dark responsive shell, auto-loaded diagnostics and future module placeholders, typed storage and notification helpers, SAF folder access on Android, Linux file operations, Markdown/JSONL codecs, a rebuildable index cache, and a virtualized 5,000-row diagnostics list.
- Added a CachyOS/Arch native pacman build and install/update script, plus Linux and Android installation instructions.

### Fixed
- Made Android SAF writes work across document providers, corrected Android text reads, and documented debug APK installation and device testing.
