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

See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) for full Rust/Android commands and [AGENTS.md](AGENTS.md) for repo conventions.

## Install on CachyOS

From the project checkout, run:

```bash
./scripts/install-cachyos.sh
```

The script installs Tauri's Arch Linux build dependencies with `pacman --needed`, installs the locked frontend dependencies, builds the native package with Tauri's generated `PKGBUILD` and `makepkg`, then installs or updates it with `pacman -U`. Run it again after pulling newer source to update the installed app. Close Memento Mori before updating. Remove it with `sudo pacman -Rns memento-mori-bin`.

This builds the current checkout locally; it does not fetch source or update your Git branch. The package uses CachyOS's system WebKitGTK runtime instead of bundling it into an AppImage.

## Install and test on Android

Install Android Studio with the Android SDK, platform tools (`adb`), NDK, and a JDK. Start an emulator in Android Studio, or connect a phone with Developer options and USB debugging enabled; accept the debugging authorization prompt and confirm it appears as `device` in `adb devices -l`.

For a connected emulator, run `pnpm android:dev`. For a physical phone, keep the computer and phone on the same trusted network and pass the computer's LAN IP so the Android WebView can reach Vite:

```bash
pnpm android:dev --host 192.168.1.23
```

Allow the dev server ports 1420 and 1421 through the computer's firewall if needed. `android:dev` installs/runs the development app and connects it to the live frontend; leave that command running while testing.

For a standalone debug install/update (it runs after disconnecting USB):

```bash
pnpm android:build:debug
pnpm android:install:debug
pnpm android:launch
```

These three existing package commands are enough for local Android install/update and testing; no separate Android installer script is needed. `android:run` runs the production frontend on a connected device. The release APK from a normal release build is unsigned and is not the right artifact for `adb install`; use the debug APK commands above for local device testing.

## Documentation
- [docs/SPEC.md](docs/SPEC.md) — Product specification and settled decisions
- [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md) — Commands, stack conventions, and Android setup
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — Core, modules, storage, index cache
- [docs/FORMAT.md](docs/FORMAT.md) — Synced plain-file formats
- [docs/DESIGN.md](docs/DESIGN.md) — UI design & visual direction
- [docs/plans/](docs/plans/README.md) — Milestone plans
- [docs/prompts/](docs/prompts/02-areas-projects-tasks.md) — Milestone implementation prompts
