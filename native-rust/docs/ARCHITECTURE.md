# Native Architecture

This initial edition is a small Rust desktop app, built with `eframe`/`egui`; it contains no browser engine, JavaScript runtime, webview, backend, or telemetry.

`catalog.rs` is static metadata. `processing.rs` owns pure transformation functions and unit tests. `app.rs` owns view state, the searchable directory, file selection, progress feedback, clipboard/save actions, and settings. Long file reads/hashes run in worker threads and report results back to the UI through a channel. The four tools are listed explicitly so the app cannot advertise unimplemented catalog routes as working.

The current scope is deliberately small. Future work should split the application into workspace crates when multiple engines have stable interfaces. Keep heavy engines lazy; use streaming for large files and cancellation/progress for long operations. Add Tokio only for a real asynchronous service, and Rayon only where benchmarks show useful parallel CPU work.

egui offers one cross-platform custom-styled UI with a compact Rust-only stack. It does not aim to reproduce each operating system's native widget appearance. Windows file dialogs are provided by `rfd`. The crate configuration has Windows and Linux renderer features, but only Windows has been built so far.
