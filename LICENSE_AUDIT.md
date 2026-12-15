# License Audit

## Project and inherited notices

The root `LICENSE` declares MIT. Preserve its copyright holder and notice for the Rust application and clearly identify this native edition as a derived work. The original third-party policy is unusually comprehensive: `third-party/engines.json`, `third-party/bundled.json`, `third-party/texts/`, `vendor-manifest.json`, and `scripts/licenses/` document bundled and self-hosted browser engines and gate redistribution.

## Native port policy

The current browser package list does not transfer automatically to Rust. Audit every selected Cargo crate and every native binary/codec/model separately. Record exact version, source, license expression, transitive license report, shipped files, and any required attribution/source offer. Generate an SPDX or CycloneDX SBOM for releases and keep license texts/notices in the installer.

## High-attention inherited components

- `libheif-js` bundles libheif/libde265 under LGPL-3.0; the browser project serves it as a separate unmodified runtime file. A native static/dynamic link is a different distribution form and requires a fresh LGPL compliance review.
- `wasm-media-encoders` contains LAME under LGPL-2.0-or-later and is separately loaded in the browser version. Native FFmpeg/LAME builds can contain LGPL/GPL codecs; configuration and linkage determine distribution obligations.
- qpdf and OCR/PDF WASM builds contain third-party components with independent notices. Do not reuse their binaries blindly in a native installer.
- PDF.js includes Liberation Sans under GPL-2.0 with font exception in the web distribution; native font choices need a separate review.
- The full runtime package and engine records are enumerated in `DEPENDENCY_AUDIT.md` and `third-party/`.

## GUI and native dependency licensing

egui/eframe is distributed under MIT/Apache-2.0 terms (confirm the exact resolved crate versions before release). Slint is not the default selection because the current free open-source license is GPLv3; its separate royalty-free license requires reviewing the terms and required disclosure. Sources: [Slint licensing FAQ](https://slint.dev/faqs), [Slint repository license](https://github.com/slint-ui/slint/blob/master/LICENSE.md).

The native `Cargo.lock` currently resolves 357 packages. `native-rust/THIRD_PARTY_LICENSES.md` records Cargo's declared license for each resolved package. All currently resolved package records expose a Cargo license field. The report is a starting inventory, not a legal review; resolve entries with non-SPDX/custom terms before distribution.

## Release gate

Before shipping each executable/installer: produce a resolved dependency/license report, review non-SPDX/custom terms, include notices and source links, check codecs and optional assets, and verify the installer contains no unrecorded payloads. Do not add a dependency solely to make a feature appear migrated.
