# OpenJellyKit Native

The native desktop edition keeps all processing on the user's device. It is a Rust/egui application, not a web page inside a desktop wrapper. The original static web app remains in the repository root.

## Current features

- Searchable tool list with category navigation.
- Dark and light appearance settings saved locally.
- Native Windows file open/save dialogs and file drag-and-drop.
- Reverse Text with character/word and per-line/whole-text options; JSON formatting, Base64 text encoding/decoding, basic text statistics, and SHA-256 for text or a local file.
- Background file reads and streaming SHA-256 file processing.
- No telemetry, uploads, accounts, or network calls in this initial native set.

Reverse Text matches its original behavior. Four other tools have partial implementations that do not yet match every option of their browser versions. See [feature status](FEATURE_STATUS.md). Full parity with the original 845 routes remains future work.

## Run the portable build

Open `dist/OpenJellyKit.exe`. On recent Windows versions, no application installer is required. The application does not modify or delete the selected input files.

For installation and removal steps, see [INSTALL.md](INSTALL.md).

## Build

See the repository [BUILDING.md](../BUILDING.md) for Rust and Windows linker requirements. In this folder, `cargo run` starts a debug build; `cargo test` runs the processing tests.

## Project layout

- `src/catalog.rs` lists the native tools and original route references.
- `src/processing.rs` contains UI-independent processing functions and tests.
- `src/app.rs` implements the desktop shell and local file interaction.
- `scripts/build-windows.ps1` builds and packages the Windows executable.

## Privacy and licensing

All implemented operations run locally. The native dependency tree and license declarations are recorded in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md). The project is MIT licensed; each dependency keeps its own license.
