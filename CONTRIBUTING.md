# Contributing to Open Jellykit

Thank you for your interest in contributing to Open Jellykit!

## Setup

Requires Node 24 and pnpm 11.

```bash
pnpm install
pnpm e2e:install   # Chromium, WebKit and Firefox for browser tests
pnpm dev           # http://localhost:3000
```

## Adding or updating a tool

Read [docs/ADDING_A_TOOL.md](docs/ADDING_A_TOOL.md) before opening a pull request. Every tool lives in its own folder under `src/tools/<category>/<slug>/` and does not need edits to shared files.

```bash
pnpm new:tool <category> <slug> --shell <text|file|generator|calculator|inspector|visual>
pnpm test:tool <category>/<slug>
pnpm e2e:tool <category>/<slug>
```

Before opening a pull request, run:

```bash
pnpm check
```

`pnpm check` runs ESLint (zero warnings), Prettier, TypeScript strict typechecking, the licence gate (`pnpm licenses:check`), unit tests, a full static production build, and page-weight budget checks.

For tool-only branches, also verify branch boundaries:

```bash
pnpm guard:tool-branch --allow <category>
```

## Key rules

- **100% client-side:** Tools and engines must never make network requests. ESLint enforces a strict ban on `fetch`, `XMLHttpRequest`, `WebSocket`, `EventSource`, `RTCPeerConnection`, `WebTransport`, and `sendBeacon` inside `src/tools/` and `src/engines/`.
- **Permissive licensing:** All bundled dependencies must carry an approved permissive licence (see [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) and `scripts/licenses/policy.mjs`). Any dependency change must pass `pnpm licenses:check`.
- **Strings & i18n readiness:** All user-facing copy inside a tool belongs in its `strings.ts` table, and the product name lives only in `src/site.config.ts`.
- **Page-weight budgets:** Keep heavy libraries behind dynamic `import()` so initial page weight stays within `page-weight.config.json`.
- **Tests:** Include unit tests (`logic.test.ts`) covering edge cases, invalid inputs, and error messages.
## Contributing to the native edition

The Rust desktop app is under `native-rust/`; the web tool contract and contributor workflow below continue to apply to the browser application. See `BUILDING.md` for toolchain requirements and `native-rust/FEATURE_STATUS.md` for the current native scope.

When porting a route, preserve the original behavior and add comparison fixtures for edge cases. Keep UI code in `native-rust/src/app.rs` and UI-independent logic in `processing.rs` or a focused engine module. Do not add a catalog item until its operation works. Update the root feature inventory and native feature status when a route is implemented or its limitations change. Review Cargo license metadata before adding dependencies.

Run `cargo fmt`, `cargo test`, and `cargo clippy -- -D warnings` before submitting a native change. Do not claim performance gains without repeatable measurements, or Linux compatibility before building and testing it.
