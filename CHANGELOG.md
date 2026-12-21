# Changelog

## Unreleased

### Added

- real adler32 CLI (cksum/md5sum-style) (2026-12-07, `a9a7f8f`)

### Fixed

- --help prints usage to stdout and exits 0 (2026-12-15, `724a902`)
- duration_since(UNIX_EPOCH).unwrap() -> unwrap_or_default (pre-epoch clock safety) (2026-12-08, `be8cc20`)

### Changed

- Update wiki: Standardize format with AAA pattern, principles, architecture (2026-11-22, `a14fae4`)
