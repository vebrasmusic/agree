# Changelog

## Unreleased

### Added
- TypeScript/Zod parser container at `parsers/typescript` using `ts-morph`.
- Centralized parser orchestration in Go via `ExtractWithParsers`.
- Multi-language config keys:
  - `languages`
  - `python_glob`
  - `typescript_glob`
- New CLI flags:
  - `--languages`
  - `--python-glob`
  - `--typescript-glob`
- Parser output contract document: `parsers/CONTRACT.md`.
- Test coverage for:
  - TypeScript parser contract
  - mixed-language extraction orchestration
  - config defaults/init output
  - TS and mixed-language e2e output contracts

### Changed
- Python extraction now uses the shared parser-runner path (black-box parser architecture).
- `agree init` now writes multi-language defaults.
- `exclude-dirs` help text updated to reflect active behavior.

### Notes
- V1 TS scope includes tagged `interface`, object-literal `type`, and `z.object(...)` declarations with `.nullable()`, `.nullish()`, `.optional()`, `.array()` wrappers.
