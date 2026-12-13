---
name: verify
description: Run before reporting any task as done. Runs typecheck, tests and build, and reports results honestly.
---

# Verify

Run the applicable checks in order and fix failures before finishing:

1. **Frontend typecheck**: `pnpm check` (`svelte-kit sync && svelte-check --tsconfig ./tsconfig.json`)
2. **Frontend tests** (if `"test"` script exists in `package.json`): `pnpm test`
3. **Frontend build**: `pnpm build` (`vite build`)
4. **Rust check & tests** (whenever `src-tauri/` was touched or Rust code exists):
   - `cargo check --manifest-path src-tauri/Cargo.toml`
   - `cargo test --manifest-path src-tauri/Cargo.toml`

Notes:
- Prefer fast checks (`pnpm check`, `pnpm build`, `cargo check`, `cargo test`) during normal iterations; only run full `pnpm tauri build` or `pnpm tauri android build` when explicitly verifying packaging/mobile builds.
- Report honestly: what ran, what passed, what failed, and what could not be run in this environment (e.g., Android build/emulator or missing `pnpm test` setup). Never claim checks passed if they were skipped or failed.
