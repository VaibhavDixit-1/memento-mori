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

## Android development and installation

Install Android Studio with the Android SDK, platform tools (`adb`), NDK, and a JDK. Start an emulator in Android Studio, or connect a phone with Developer options and USB debugging enabled; accept the debugging authorization prompt and confirm it appears as `device` in `adb devices -l`.

For a connected emulator, run `pnpm android:dev`. For a physical phone, keep the computer and phone on the same trusted network and pass the computer's LAN IP so the Android WebView can reach Vite:

```bash
pnpm android:dev --host 192.168.1.23
```

Allow the dev server ports 1420 and 1421 through the computer's firewall if needed. `android:dev` installs/runs the development app and connects it to the live frontend; leave that command running while testing.

To build and install a debug APK without the live dev server:

```bash
pnpm android:build:debug
pnpm android:install:debug
pnpm android:launch
```

`android:run` runs the production frontend on a connected device. The release APK from a normal release build is unsigned and is not the right artifact for `adb install`; use the debug APK commands above for local device testing.

## Documentation
- [docs/DESIGN.md](docs/DESIGN.md) — Product scope and settled decisions
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Core, modules, storage, index cache
- [docs/FORMAT.md](docs/FORMAT.md) — Synced plain-file formats
- [docs/STYLE.md](docs/STYLE.md) — UI look & feel
- [docs/plans/](docs/plans/README.md) — Milestone plans
