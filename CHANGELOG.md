# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- Initial implementation of East Asian Width library
- Core API with `east_asian_width()` and `east_asian_width_type()` functions
- Support for all Unicode East Asian Width categories (Narrow, Wide, Ambiguous, etc.)
- Configurable handling of ambiguous characters
- Error handling with `try_east_asian_width()` and `try_east_asian_width_type()`
- Pre-generated lookup tables for O(1) performance
- Comprehensive test suite covering all character categories
- Build script for generating lookup tables from Unicode data
- Zero runtime dependencies for core functionality

### Features

- `DisplayWidth` enum with `Narrow` and `Wide` variants
- `EastAsianWidthInput` trait for flexible parameter types
- Support for both `u32` code points and `(u32, bool)` tuples
- Validation of Unicode code points with proper error reporting
- Conversion methods (`as_u8()`, `as_usize()`) for width values

### Documentation

- Comprehensive API documentation with examples
- README with usage examples and performance notes
- Makefile with development workflow commands

## [0.1.0] - 2025-XX-XX

### Added

- Initial release of east-asian-width library
- Core functionality for determining Unicode character display widths
- Support for East Asian typography and terminal applications
- Fast lookup tables generated from official Unicode data
- Comprehensive test coverage
- MIT/Apache-2.0 dual licensing

[Unreleased]: https://github.com/sabry-awad97/east-asian-width/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/sabry-awad97/east-asian-width/releases/tag/v0.1.0
