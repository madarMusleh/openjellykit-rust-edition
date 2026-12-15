# Dependency Audit

## Existing web application dependencies

The current root dependency graph is JavaScript/TypeScript for a static Next.js browser app. Package versions below are the declarations in `package.json`; transitive versions are governed by `pnpm-lock.yaml`.

### Runtime

| Package | Version |
|---|---|
| `@codemirror/autocomplete` | `^6.20.4` |
| `@codemirror/commands` | `^6.11.2` |
| `@codemirror/lang-css` | `^6.3.1` |
| `@codemirror/lang-html` | `^6.4.12` |
| `@codemirror/lang-javascript` | `^6.2.5` |
| `@codemirror/lang-json` | `^6.0.2` |
| `@codemirror/lang-markdown` | `^6.5.3` |
| `@codemirror/lang-sql` | `^6.10.0` |
| `@codemirror/lang-xml` | `^6.1.0` |
| `@codemirror/lang-yaml` | `^6.1.3` |
| `@codemirror/language` | `^6.13.1` |
| `@codemirror/lint` | `^6.9.8` |
| `@codemirror/search` | `^6.7.3` |
| `@codemirror/state` | `^6.7.6` |
| `@codemirror/view` | `^6.44.2` |
| `@kenjiuno/msgreader` | `^1.29.0` |
| `@neslinesli93/qpdf-wasm` | `0.3.1` |
| `@noble/ciphers` | `^2.4.0` |
| `@noble/hashes` | `^2.4.0` |
| `@pdf-lib/fontkit` | `^1.1.1` |
| `@sentry/browser` | `11.23.0` |
| `@tesseract.js-data/eng` | `^1.0.0` |
| `@tmcw/togeojson` | `^7.1.4` |
| `@vercel/analytics` | `2.0.1` |
| `@zip.js/zip.js` | `^2.25.1` |
| `@zxcvbn-ts/core` | `^4.3.0` |
| `@zxcvbn-ts/language-common` | `^4.2.0` |
| `@zxcvbn-ts/language-en` | `^4.1.2` |
| `asn1js` | `^4.1.0` |
| `bcryptjs` | `^3.0.3` |
| `bowser` | `^2.15.1` |
| `browser-id3-writer` | `^6.4.0` |
| `codemirror` | `^6.0.2` |
| `comlink` | `^4.4.2` |
| `cron-parser` | `^5.10.7` |
| `cronstrue` | `^3.54.0` |
| `csso` | `^5.0.5` |
| `culori` | `^4.0.2` |
| `d3-cloud` | `^2.0.1` |
| `date-fns` | `^4.4.0` |
| `decimal.js` | `^10.6.0` |
| `diff` | `^9.0.0` |
| `docx` | `^9.16.2` |
| `docx-preview` | `^0.4.1` |
| `dompurify` | `^3.5.1` |
| `exifr` | `^7.1.3` |
| `fast-png` | `^8.0.0` |
| `fast-xml-parser` | `^5.12.1` |
| `fflate` | `^0.8.3` |
| `figlet` | `^1.13.0` |
| `geist` | `^1.9.2` |
| `gifenc` | `^1.0.3` |
| `graphql` | `^17.1.0` |
| `hash-wasm` | `^4.13.0` |
| `highlight.js` | `^11.12.0` |
| `htmlhint` | `^1.9.2` |
| `hyparquet` | `^1.34.1` |
| `jose` | `^6.2.19` |
| `js-yaml` | `^5.5.0` |
| `jsbarcode` | `^3.12.3` |
| `json5` | `^2.2.3` |
| `jsonpath-plus` | `^11.3.0` |
| `jsqr` | `^1.4.0` |
| `libheif-js` | `1.23.5` |
| `lucide-react` | `^1.87.0` |
| `mammoth` | `^1.13.0` |
| `marked` | `^18.4.0` |
| `mathjs` | `^15.3.0` |
| `mp4-muxer` | `^5.2.2` |
| `mp4box` | `^2.6.0` |
| `music-metadata` | `^13.0.5` |
| `next` | `16.5.0` |
| `otpauth` | `^9.6.0` |
| `papaparse` | `^5.7.1` |
| `pdf-lib` | `^1.17.1` |
| `pdfjs-dist` | `^6.5.438` |
| `piexifjs` | `^1.0.6` |
| `pkijs` | `^4.0.1` |
| `postal-mime` | `^4.2.1` |
| `prettier` | `^3.10.2` |
| `punycode` | `^2.3.1` |
| `qrcode` | `^1.5.4` |
| `react` | `19.3.1` |
| `react-dom` | `19.3.1` |
| `regexp-tree` | `^0.1.27` |
| `simple-statistics` | `^8.0.0` |
| `smol-toml` | `^1.9.1` |
| `sql-formatter` | `^15.10.0` |
| `sucrase` | `^3.35.1` |
| `svgo` | `^4.1.0` |
| `terser` | `^5.51.4` |
| `tesseract.js` | `^7.0.0` |
| `tesseract.js-core` | `^7.0.0` |
| `turndown` | `^7.2.5` |
| `unicode-character-name` | `^1.0.0` |
| `unicode-character-properties` | `^1.0.1` |
| `unicode-emoji-json` | `^0.9.0` |
| `utif` | `^3.1.0` |
| `uuid` | `^14.0.3` |
| `wasm-media-encoders` | `0.7.0` |
| `webm-muxer` | `^5.1.4` |
| `xlsx` | `file:vendor/xlsx-0.20.3.tgz` |

### Build, testing, and maintenance

| Package | Version |
|---|---|
| `@axe-core/playwright` | `^4.14.1` |
| `@playwright/test` | `^1.65.2` |
| `@tailwindcss/postcss` | `^4.3.5` |
| `@types/csso` | `^5.0.5` |
| `@types/culori` | `^4.0.1` |
| `@types/node` | `^24.19.4` |
| `@types/papaparse` | `^5.5.2` |
| `@types/piexifjs` | `^1.0.0` |
| `@types/punycode` | `^2.1.4` |
| `@types/qrcode` | `^1.5.6` |
| `@types/react` | `^19.3.3` |
| `@types/react-dom` | `^19.3.0` |
| `@types/turndown` | `^5.0.6` |
| `@types/utif` | `^3.0.6` |
| `eslint` | `^9.39.5` |
| `eslint-config-next` | `16.5.0` |
| `eslint-config-prettier` | `^10.1.9` |
| `jsdom` | `^31.0.1` |
| `postcss` | `^8.5.34` |
| `prettier-plugin-tailwindcss` | `^0.8.1` |
| `tailwindcss` | `^4.3.5` |
| `typescript` | `6.0.3` |
| `vite` | `8.4.1` |
| `vitest` | `^5.1.2` |

## Findings

- The current dependency graph is browser/site only; there are no Rust crates or native desktop runtime dependencies in the web application.
- Heavy processing packages are loaded on demand through code splitting, workers, or self-hosted WebAssembly. Examples include PDF.js/qpdf, Tesseract, libheif, LAME, zip.js, pdf-lib, image codecs, and media demux/mux helpers.
- Many packages serve shared site or browser UI needs and will not carry over (Next/React, CodeMirror, DOM utilities, icon/style packages).
- The committed `vendor/xlsx-0.20.3.tgz` avoids a mutable external tarball source; its integrity is checked against the lockfile.
- The original license gate and third-party engine records remain authoritative for the existing browser application. See `scripts/licenses/` and `third-party/`.

## Native Rust dependencies

The new native app uses `eframe 0.33.3`/egui for the GUI, `rfd 0.15.4` for file dialogs, `serde_json 1.0.157` for JSON, `base64 0.22.1` for Base64, `sha2 0.10.9` for checksums, and `unicode-segmentation 1.14.0` for grapheme-aware text reversal. Exact resolved versions and every transitive license are listed in `native-rust/Cargo.lock` and `native-rust/THIRD_PARTY_LICENSES.md`. The Rust dependency graph is separate from the web application.
