# agree

`agree` detects schema drift across tagged source-of-truth schemas and their replicas.

It is designed for CI usage: parse tagged schemas from one or more languages into a shared DTO, then run a single Go comparison pipeline for missing/extra/incorrect field types.

## Current support
- Python (Pydantic classes)
- TypeScript
- Zod (`z.object(...)` declarations)

## Requirements
- Go
- Docker CLI with daemon running (parsers run in containers)

## Quickstart
```bash
# create default config in repo root
agree init

# run checks
agree check

# verbose mismatch details
agree check -v
```

## Config (`agree.toml`)
```toml
languages = ["python"]
python_glob = "**/*.py"
typescript_glob = "**/*.{ts,tsx}"
exclude_dirs = ["node_modules", "dist", "build", ".git", ".venv", "venv", "__pycache__"]
always_verbose = false
```

You can also override via flags:
- `--languages` (`python`, `typescript`)
- `--python-glob`
- `--typescript-glob`
- `--exclude-dirs`
- `--always-verbose`
- `--root`

## Tag format
Both Python and TypeScript use this tag shape:

`[agree:{entity}:{agree_type}]`

`agree_type` values:
- `source`
- `some`
- `all`

## Syntax rules by language
### Python
- Tagged Pydantic class declarations.
- Comment style:
`# [agree:entity:source]`

### TypeScript / Zod (V1)
Supported declaration targets:
- `interface X { ... }`
- `type X = { ... }` (object-literal aliases only)
- `const X = z.object({...})`

Supported TS comment forms (directly above declaration):
- `// [agree:entity:type]`
- `/* [agree:entity:type] */`

Supported Zod wrappers in V1:
- `.nullable()`
- `.nullish()`
- `.optional()`
- `.array()`

## Architecture
- Go CLI orchestrates parser containers.
- Parsers are language-specific black boxes that emit the same JSON DTO contract.
- Go does consolidation, comparison, and diff output.

Parser contract details: [parsers/CONTRACT.md](parsers/CONTRACT.md)

## Known V1 limitations
- SQLAlchemy not implemented yet.
- TS advanced constructs are intentionally out of scope in V1 (mapped/utility-heavy/intersection-heavy typing beyond baseline handling).
- Zod composition methods like `.extend()`, `.pick()`, `.omit()`, `.merge()`, `.partial()` are not part of V1 extraction.
