# Migration Plan

## Architecture

Keep `native-rust/` alongside the untouched web source. The initial native app is one Cargo package with distinct `catalog`, `processing`, and `app` modules. Split mature engines into workspace crates when they have multiple real consumers; do not create empty crates solely to match a proposed tree. The future module boundaries are:

- `core`: shared typed errors, job progress/cancellation, file descriptors, tool metadata, capability declarations.
- `engines`: focused modules for text, data, file/archive, image, PDF, audio/video and security.
- `application`: orchestration, settings, recent operations, lazy engine dispatch.
- `ui`: egui/eframe desktop app, themes, search, tool forms, native dialogs, progress/results.

Use bounded worker execution for blocking transforms; keep the UI loop responsive. Add Tokio only for a concrete async integration requirement. Use Rayon for proven CPU-parallel tasks. Store settings as versioned TOML/JSON; no database until history/metadata needs it. Avoid retaining file contents in settings. The first release stores only the light/dark theme preference locally.

## Migration order and acceptance

1. Foundation: backup, workspace, MIT attribution and dependency/license record. Establish Windows dev/release build, app shell, light/dark theme, categorized searchable directory, About/settings, file dialogs and accessible feedback.
2. Low-dependency tools: text transforms, encoding/decoding, JSON/YAML/CSV, calculators, hashes. Port reusable pure logic first and add regression fixtures derived from original behavior.
3. Files and images: safe filename/batch handling, archive operations, raster convert/resize/compress. Add streaming, limits, cancellation, progress and malformed/oversize inputs.
4. PDF and documents: choose between Rust crates and bundled native PDFium/qpdf after format/fidelity/license review. OCR is a separately lazy-loaded engine/model.
5. Audio/video: prefer a system FFmpeg dependency or carefully packaged build; document patent and LGPL/GPL configuration risk. Port small metadata/trim tasks before expensive transcodes.
6. Remaining interactive and business/social tools: map individually, including persistent content, generated graphics, editors and tools that intentionally access a user-entered network destination.
7. Quality and release: run unit/integration, security, license, Windows release build, user-level install/uninstall, then benchmark startup and representative small/large-file workloads.

A tool is accepted only when the native implementation produces behavior comparable with its original logic, handles invalid/large input, has regression tests, and is exposed in the native UI without a placeholder. Preserve unsupported original routes in the inventory and state why they are pending.

## Risk handling

- Preserve all original web sources; native code lives in a sibling subdirectory.
- Treat all file formats/edge behavior as unverified until golden tests compare outputs.
- Maintain MIT attribution while auditing each dependency, codec, font, engine, and model separately.
- No telemetry or network calls in the native default path. Make any explicitly network-based tool opt-in and label its destination.
- Keep codecs/OCR/PDF engines lazy and provide a useful error when an optional engine is unavailable.
- Do not claim performance improvement without reproducible Windows benchmarks.

## First release scope

Deliver a stable native base and coherent set of migrated local text/data/security/file tools, then expand by category with test-backed milestones. The original catalog has 845 routes, so complete parity is a multi-milestone port; report exact implemented and pending counts at each release.
