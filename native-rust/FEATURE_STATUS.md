# Native Feature Status

**Snapshot: 2026-12-15.** There are 845 original tool routes: 644 full tool implementations and 201 preset routes. The native edition has one route with full original behavior and four partial implementations. The other 840 routes remain unported. Track the source routes in the repository root [feature inventory](../FEATURE_INVENTORY.md).

| Native tool | Original route | Implemented now | Original behavior still to port |
|---|---|---|---|
| Reverse Text | `text/reverse-text` | Full behavior: reverse grapheme clusters or word order, per line or across the whole text, preserving whitespace and CR/LF line breaks. | None known. Unicode segmentation and whitespace behavior are covered by regression tests. |
| JSON Formatter | `code/json-formatter` | Validates JSON and formats with two-space indentation. Arbitrary-precision JSON support preserves large and decimal numbers. | Sort keys, four-space/tab/minified modes, the source scanner's duplicate-key/inexact-number diagnostics, editor options and original output messaging. |
| Base64 Encoder / Decoder | `code/base64` | Standard Base64 encode/decode for UTF-8 text with invalid-input handling. | URL-safe mode, binary-to-hex output, byte order mark notices and original format selection details. |
| Text Quick Stats | `text/text-analyzer` | Counts Unicode scalar values, non-whitespace characters, words, lines and UTF-8 bytes. | Full grapheme counts, paragraphs, sentences, readability scores, reading/speaking times, per-line/per-paragraph tables and configurable analysis options. |
| SHA-256 Checksum | `security/hash-generator` | SHA-256 for pasted UTF-8 text or any selected local file, streamed in 64 KiB chunks. | MD5, SHA-1, SHA-384, SHA-512 and SHA3-256; digest encodings, multi-hash cache, pasted digest matching and richer progress/reporting. |

Other current app behavior: search filters the five native tools; category buttons filter the catalog; settings save the light/dark preference locally; About identifies this as an early native edition. Dragging a file onto the window reads UTF-8 text up to 4 MiB. Selected files are never overwritten. Results can be copied or saved as a separate file.

## Known limitations

- Other tool options are not saved across launches; the light/dark preference is.
- Text files over 4 MiB are refused. File hashing supports large files but has no progress indicator yet.
- Processing uses local CPU only; no hardware-acceleration or performance benchmark has been completed.
- The project has no installer. Distribution is a portable executable.
- Windows was built and the native window launched. Linux has not been built or tested.
- Original UI/edge behavior is not fully replicated. See each row above before relying on parity.
