# Building OpenJellyKit Native

The native application lives in `native-rust/`. The existing static web app still builds using the Node/pnpm instructions in the root README.

## Windows prerequisites

1. Install stable Rust using [the official Rust installer](https://rust-lang.org/install/).
2. For the standard MSVC target, install the Visual Studio Build Tools **Desktop development with C++** workload, including a Windows SDK. Rustup's MSVC compiler needs Microsoft's linker and C++ runtime.
3. From a PowerShell window in the repository root, run:

```powershell
cargo fmt --manifest-path native-rust\Cargo.toml -- --check
cargo test --manifest-path native-rust\Cargo.toml
cargo clippy --manifest-path native-rust\Cargo.toml -- -D warnings
.\native-rust\scripts\build-windows.ps1 -Configuration release
```

The script writes a portable executable and ZIP archive into `native-rust\dist\`. It does not install the app or modify selected files. An installer is not currently provided.

### GNU/MinGW alternative

The GNU Rust target requires a compatible x86_64 MinGW-w64 toolchain. Add its `bin` directory to `PATH`, then set:

```powershell
$env:OPENJELLYKIT_MINGW_BIN = 'C:\path\to\mingw64\bin'
rustup toolchain install stable-x86_64-pc-windows-gnu --profile minimal
rustup +stable-x86_64-pc-windows-gnu component add rustfmt clippy
cargo +stable-x86_64-pc-windows-gnu test --manifest-path native-rust\Cargo.toml --target x86_64-pc-windows-gnu
cargo +stable-x86_64-pc-windows-gnu clippy --manifest-path native-rust\Cargo.toml --target x86_64-pc-windows-gnu -- -D warnings
.\native-rust\scripts\build-windows.ps1 -Configuration release
```

On systems that do not make a GNU Rust toolchain the default, keep `cargo +stable-x86_64-pc-windows-gnu` when invoking formatting and tests. The portable app uses Windows system libraries; verify the packaged executable on each Windows version you support.

## Linux

The UI framework and file-dialog dependency have Linux support, but the native edition has not been built or tested on Linux yet. Linux packaging, desktop integration, file dialogs, and release instructions remain future work.

## Development shortcuts

```powershell
cargo run --manifest-path native-rust\Cargo.toml
cargo test --manifest-path native-rust\Cargo.toml
```
