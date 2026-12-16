# Development Guide

Standard technical details, commands, and stack gotchas for Memento Mori (`Tauri 2 + SvelteKit + Svelte 5 + TypeScript + Rust + Android`).

## Commands

### Frontend & Checks
- `pnpm dev` — Start Vite dev server on `http://127.0.0.1:1420`
- `pnpm check` — Run `svelte-kit sync && svelte-check --tsconfig ./tsconfig.json`
- `pnpm build` — Build static SPA into `build/` (`@sveltejs/adapter-static`)
- `pnpm test` — *(Add `vitest` + `"test": "vitest run"` in `package.json` when adding TS unit tests)*

### Tauri & Rust
- `pnpm tauri dev` — Run desktop app in dev mode (starts `pnpm dev` automatically)
- `pnpm tauri build` — Build desktop app bundle
- `pnpm android:dev` — Install/run the live development app on a running emulator or connected device
- `pnpm android:dev --host <LAN-IP>` — Use when a physical device needs to reach the computer's Vite dev server over Wi-Fi
- `pnpm android:build:debug` — Build an installable arm64 debug APK
- `pnpm android:install:debug` — Install that APK with `adb` on the selected device
- `pnpm android:launch` — Launch the installed app
- `pnpm android:run` — Run the production frontend on a connected device
- `pnpm tauri android build` — Build release APK/AAB artifacts (the APK is unsigned unless signing is configured)
- `cargo check --manifest-path src-tauri/Cargo.toml` — Typecheck Rust backend
- `cargo test --manifest-path src-tauri/Cargo.toml` — Run Rust unit tests
- `cargo clippy --manifest-path src-tauri/Cargo.toml` — Lint Rust code

## Local Test Workspace
The repository-local `test-vault/` directory is ignored by Git and can be used to inspect files created by the app during manual development. On desktop, open Diagnostics, choose `test-vault/` as the workspace, then initialize the layout or create records. The app remembers the selected workspace in its app configuration; choose the test vault again if the app is currently pointed at another folder. Do not put personal synced data in this disposable test workspace.

## Repository Layout
- `src/routes/` — SvelteKit routes (`+layout.ts` sets `export const ssr = false;`)
- `src/lib/` — Shared frontend utilities, typed Tauri IPC wrappers, core shell helpers (`$lib` alias)
- `src/modules/<name>/` — Feature modules auto-loaded via `import.meta.glob`
- `src-tauri/src/` — Rust core (`lib.rs` is the shared desktop + mobile entry point; `main.rs` just calls `memento_mori_lib::run()`)
- `src-tauri/capabilities/` — Tauri 2 ACL permissions (`default.json`)
- `src-tauri/gen/android/` — Generated Android Gradle/Kotlin project (tracked source + gitignored `.gradle/` and `build/`)

## SvelteKit + Svelte 5 Rules
- **SPA Mode**: `@sveltejs/adapter-static` outputs a client-only bundle (`fallback: "index.html"`). Do not use SSR hooks, `+page.server.ts`, `+server.ts`, or Node-only APIs in `src/`.
- **Runes**: Use `$state`, `$state.raw` (for large lists/caches where deep reactivity isn't needed), `$derived`, `$effect`, `$props`, `$bindable`.
- **Events & Slots**: Use `onclick={...}` (not `on:click`) and `{@render children()}` snippets (not `<slot />`).
- **Reactivity hygiene**: Compute derived values with `$derived` / `$derived.by`. Never use `$effect` to sync state that can be derived.

## Tauri 2 + Rust Patterns
- **Plugin Checklist**: Tauri 2 enforces strict capability ACLs. Adding any plugin (e.g. `dialog`, `fs`, `notification`) requires:
  1. Rust dependency in `src-tauri/Cargo.toml` + JS package in `package.json`
  2. `.plugin(tauri_plugin_<name>::init())` in `src-tauri/src/lib.rs`
  3. Permission entries in `src-tauri/capabilities/default.json`
- **IPC Design**:
  - Define serializable structs/enums with `#[derive(Serialize, Deserialize)]` (`#[serde(rename_all = "camelCase")]` when convenient for TS).
  - Return `Result<T, String>` or a serializable custom error type from `#[tauri::command]` functions.
  - Keep raw `invoke("...", ...)` calls inside `src/lib/` typed wrappers, not inside `.svelte` components.
- **Non-blocking IO**: Keep filesystem scanning, parsing, and watching off the UI thread (use async Tauri commands or `tauri::async_runtime::spawn_blocking`).
- **Rust Edition 2024**: `src-tauri/Cargo.toml` uses `edition = "2024"`. Organize Rust code into modules (`src-tauri/src/<module>.rs`) instead of growing `lib.rs` indefinitely.

## Android & Mobile Notes
- **Device setup**: Install Android Studio, Android SDK platform tools, NDK, and a JDK. Start an emulator or enable USB debugging on a phone, authorize the computer, and verify `adb devices -l` shows the device as `device` (not `unauthorized` or `offline`).
- **Dev server host**: `vite.config.js` reads `TAURI_DEV_HOST` for mobile device HMR; do not break that config. A physical phone needs a reachable host address, typically `pnpm android:dev --host <computer-LAN-IP>`, and firewall access to ports 1420 and 1421.
- **Debug installation**: Use the installable debug APK from `pnpm android:build:debug`; install it with `pnpm android:install:debug`. A release APK built without signing configuration is unsigned and cannot be installed with `adb install`.
- **Scoped Storage / SAF**: On Android, user-picked folders return content URIs (`content://...`) via SAF, not direct POSIX paths. Standard `std::fs` does not work on SAF URIs directly without an Android plugin or Kotlin bridge handling `DocumentFile` / `ContentResolver` + persisted URI permissions.
- **Mobile WebView UX**: Account for safe-area insets (`env(safe-area-inset-top)`, `env(safe-area-inset-bottom)`), virtual keyboard resizing, and >=44px touch targets.
