# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [0.3.0] - 2026-05-18

### Changed
- Updated crate `categories` in `Cargo.toml` to comply with standard categories required by crates.io (`date-and-time`, `internationalization`, `parsing`, `wasm`).
- Bumped version to `0.3.0`.

### Added
- Core implementation of the timezone-aware date parsing crate `rosetta-date`.
- Phase 2 parsing requirements support (diverse datetime formats, RFC3339, Unix Timestamps, absolute/relative dates).
- Natural Language Processing (NLP) capabilities for relative time parsing (e.g., "3 hours ago", "next month").
- Comprehensive multi-language definitions with standalone feature flags `lang-en`, `lang-zh`, `lang-es`, `lang-fr`, `lang-de`, `lang-it`, `lang-ja`, `lang-ru`, `lang-tr`, `lang-th`, `lang-pt`, `lang-ko` and the bundled `all-languages` feature.
- WebAssembly (`wasm`) interoperability.
- Ability to toggle underlying backend mechanisms (`time-backend`, `chrono-backend`).
- Serde integration for configuration/serialization (`serde`).
- Standard testing mechanisms for timezones, NLP context, and leap years (`tests/edge_cases.rs`, `tests/multilang.rs` etc).
- Criterion benchmarking system (`benches/parser_benchmarks.rs`) for runtime metrics tracking.
- Practical integration examples (`examples/i18n_formatting.rs`).

### Optimized
- Eliminated dynamic heap memory allocations during parsing loops (`.to_lowercase()` removal in `nlp.rs`), bringing parsing overhead down to `~22µs` drastically improving NLP matching efficiency when the `all-languages` flag is enabled.

### Fixed
- Accurate directional detection (preventing false-positive matching across multi-lingual boundaries, i.e., "ago" in Portuguese vs English).
