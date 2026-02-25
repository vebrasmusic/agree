# Agree V1 Checklist

Last updated: 2026-02-24 (TS/Zod parser implementation update)

## Where You Left Off
- Last merged commit on `main`: `5dd3a06` (2026-02-12), "add broader pydantic type parsing".
- Working tree status: in progress.
- Current test status: `go test ./...` passes.
- `agree` currently has `check` and `init` commands with multi-language config/flags (`languages`, `python_glob`, `typescript_glob`, `exclude_dirs`, `always_verbose`).

## Done So Far
- [x] Parse tagged Pydantic schemas in Python files.
- [x] Normalize many common Python type forms into shared parsed types.
- [x] Compare source vs `some`/`all` schemas and report missing/extra/incorrect attrs.
- [x] Human-readable summary output and optional verbose mismatch details.
- [x] Config bootstrap via `agree init` (`agree.toml`).
- [x] Contract/e2e tests for parser and diff output.
- [x] TypeScript/Zod parser (Docker + `ts-morph`) with shared DTO output contract.
- [x] Centralized Go parser runner (`ExtractWithParsers`) for black-box parser orchestration.

## V1 Scope (Proposed)
- In scope: reliable Python/Pydantic + TypeScript/Zod schema drift detection for CI.
- Out of scope for V1: SQLAlchemy, tree-sitter rewrite.

## Must-Have Before V1
- [ ] Make drift fail CI: return non-zero exit code when mismatches are found.
- [ ] Add exit-code tests (clean repo vs mismatch vs runtime error).
- [x] Update README to reflect current behavior (not hardcoded paths anymore; current flags/features).
- [x] Fix CLI help text mismatch for `exclude-dirs`.
- [ ] Improve Docker failure UX (clear prerequisites and actionable error text).
- [ ] Add a CI quickstart section (example GitHub Action command).
- [ ] Define and document install/release flow (`go install` + first tagged release).

## Nice-To-Have For V1 (If Time)
- [ ] Add a `--no-color` option for CI logs.
- [ ] Add docs/examples for verbose mode output interpretation.
- [ ] Validate/guard malformed `agree.toml` values with friendly errors.

## Post-V1 Backlog
- [ ] SQLAlchemy parser support.
- [x] TypeScript/Zod parser support.
- [ ] Optional non-Docker parser execution path.
- [ ] Investigate tree-sitter-based parsing on Go side.
