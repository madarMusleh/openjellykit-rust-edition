# Security Policy

## Architecture

Open Jellykit is a static web application whose tools run entirely in the browser. Files and text entered into tools stay on the visitor's device, enforced by a strict Content Security Policy (`connect-src 'self' blob: data:`) and build-time lint checks forbidding network APIs in tool and engine code.

## Reporting a vulnerability

If you discover a security issue—such as an XSS vector, CSP bypass, unintended outbound network request, or vulnerability in a bundled engine—please report it privately rather than opening a public issue:

- **GitHub Security Advisories:** Use the **Report a vulnerability** button in this repository's **Security** tab.
- **Email:** `hello@openjellykit.com`

Please include steps to reproduce, the affected route or component, and any relevant browser/version details. We will acknowledge reports promptly and coordinate a fix before public disclosure.
## Native edition

The Rust desktop edition processes files locally and has no telemetry or upload path in its current feature set. Report native issues privately to the maintainers with the affected version and reproduction steps. Do not send sensitive source files, keys, or real personal data in a report. The native app has not received an independent security audit; current features and limits are listed in `native-rust/FEATURE_STATUS.md`.
