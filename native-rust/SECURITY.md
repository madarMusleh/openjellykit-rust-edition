# Security Policy

The native edition processes the selected data locally. It does not make network requests or send telemetry. File opening is read-only; result saving always targets a separate path chosen by the user. Text-file input is limited to 4 MiB. SHA-256 reads files in fixed-size chunks.

Please report security issues privately to the repository maintainers before public disclosure. Include the affected version and clear reproduction steps. Do not include real secrets or private files in a report.

Known limits: the application has not received an external security audit. The full browser tool set has not been migrated. See [feature status](FEATURE_STATUS.md) for current scope.
