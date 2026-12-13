# Memento Mori

Local-first TickTick + Toggl style app (areas -> projects -> tasks and time tracker). Plain files in one synced folder are the source of truth; no backend or accounts.

## Stack
- **Frontend**: SvelteKit (SPA mode), Svelte 5, TypeScript, Vite
- **Native / Core**: Tauri 2, Rust (edition 2024), Linux + Android
- **Package Manager**: pnpm

## Development
```bash
pnpm install
pnpm dev          # Frontend dev server
pnpm tauri dev    # Desktop app in dev mode
pnpm check        # Typecheck Svelte + TypeScript
pnpm build        # Build frontend static bundle
```

See [docs/TECH.md](docs/TECH.md) for full Rust/Android commands and [AGENTS.md](AGENTS.md) for repo conventions.

## Documentation
- [docs/DESIGN.md](docs/DESIGN.md) — Product scope and settled decisions
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Core, modules, storage, index cache
- [docs/FORMAT.md](docs/FORMAT.md) — Synced plain-file formats
- [docs/STYLE.md](docs/STYLE.md) — UI look & feel
- [docs/plans/](docs/plans/README.md) — Milestone plans
