# Project Audit

## Scope and provenance

Audited the supplied local project at `C:\Users\Musleh\Documents\OpenJellyKit`; the source tree remains intact. This folder is a source snapshot without `.git`, so no local history or clean/dirty baseline is available. A full sibling backup was created at `C:\Users\Musleh\Documents\OpenJellyKit-backup-20261215` before any project files were written. The public upstream README and repository were also consulted.

## Project shape

The audited root/browser edition is a static Next.js 16 + React 19 + TypeScript 6 site. It exports static pages; tool code runs in the browser, on device. It uses a service worker to retain visited pages and self-hosted processing assets. Network tools are explicitly tagged as exceptions. That original application had no Rust code or Windows installer. An early native edition now lives separately in `native-rust/`; its current tools and limits are documented there.

| Category | Routes | Full source | Presets |
|---|---:|---:|---:|
| pdf | 91 | 71 | 20 |
| image | 118 | 65 | 53 |
| media | 80 | 66 | 14 |
| code | 83 | 69 | 14 |
| data | 64 | 56 | 8 |
| text | 75 | 46 | 29 |
| design | 57 | 54 | 3 |
| calc | 89 | 73 | 16 |
| security | 43 | 35 | 8 |
| business | 64 | 51 | 13 |
| social | 48 | 28 | 20 |
| files | 33 | 30 | 3 |
| **Total** | **845** | **644** | **201** |

The full source route set requires `meta.ts`, `logic.ts`, `logic.test.ts`, and `Tool.tsx` by the generator contract. Preset folders have metadata only and reuse a host. The inventory has one row per route and records declared input/output tokens and available UI/unit/E2E files. Presence of a test file does not prove every edge case or cross-platform behavior.

## Features and processing

Categories cover PDF, image, audio/video, developer/code, data/spreadsheets, text/writing, design/color, calculators, security/privacy, business/finance, social/marketing, and files/archives. Implementations are distributed across each tool folder, shared engines under `src/engines/`, shared utilities under `src/lib/`, worker wrappers, and self-hosted engines under `src/lib/vendor/`.

Processing families observed: PDF read/write/render/compress and page operations; raster/vector image conversion and editing; audio/video metadata, browser decode/encode and WASM codecs; structured data parsing and conversion; text transforms and document extraction; cryptographic digests, password utilities and token encodings; archive creation/inspection; calculations and generated graphics. Detailed route-level scope and input/output metadata are in [FEATURE_INVENTORY.md](FEATURE_INVENTORY.md).

## UI and page structure

Next.js App Router pages provide home, category/tool directory, individual tool routes, settings/privacy and licensing/about information. Shared UI includes navigation/search, multiple interaction shells, form controls, file dropzone/selection, progress and result bars, PDF page staging, accessibility-aware motion, themes, notifications and settings. Every route is web UI today; native widgets, native file dialogs, operating-system drag/drop, installer and native theme integration are absent.

## Persistence, offline, and network

The app uses browser local storage and an app document store for selected preferences and explicitly persistent tool content; tool metadata marks persistence and network capabilities. A service worker caches visited pages/assets. CSP, lint rules and privacy tests restrict network APIs in processing code. Optional production analytics/error reporting can be enabled by deployment configuration; defaults are off outside configured production. No automatic file uploads are part of ordinary local tools. Full details are documented in README, architecture and dependency docs.

## Tests and documentation

The source includes unit tests beside shared modules and tool logic, tool-specific browser tests and broad Playwright E2E suites (offline, routing, search, file handoff, accessibility and licenses). File discovery found **911** test files under `src/` and **18** E2E spec files; they were not executed during the read-only audit. Existing documentation includes README, architecture, shell/tool contracts, dependency policy, contribution and security guidance, plus generated third-party license/source records.

## External services and platform assumptions

No server is required to use the static export. Build and optional deployment workflows may contact package registries, hosting/analytics/error-reporting endpoints, and user-entered URLs in explicitly network-enabled tools. Browser APIs include DOM/canvas, Web Workers, Web Crypto, IndexedDB/localStorage, WebCodecs/media APIs, service workers, file picker/download and WASM. These must be replaced or adapted for desktop.

## Migration verification caveats

Metadata and source file presence indicate implementation scope but not fidelity. Media codecs and complex office/PDF/OCR behavior depend on mature browser libraries and WASM engines. Every route needs implementation-level comparison and tests before being called migrated. Some browser-only features, interactive visualizations, editor experiences, and explicit network tools require further product decisions or platform-specific replacements.

## GUI choice

Use **egui/eframe** for the first native UI. It is pure Rust, native on Windows/Linux and permissively licensed (MIT/Apache-2.0), avoiding a browser runtime and avoiding license friction. Slint is declarative and polished, but its current open-source option is GPLv3, which would conflict with preserving this project's MIT terms unless the project deliberately changed licensing; its royalty-free option has separate terms. Iced is also cross-platform and permissive, with a strong typed architecture, but egui/eframe is the lowest-friction path for a compact, single-window tool directory and progressive native feature delivery. The desktop visual system will be custom styled; native OS controls remain a framework limitation.

## Upstream cross-check

The upstream README describes 800+ local browser tools, a static export, an offline service worker, privacy restrictions, and a separately served license-conscious set of WebAssembly engines. This agrees with the local source structure. See the [OpenJellyKit repository](https://github.com/OpenJellyKit/openjellykit).


