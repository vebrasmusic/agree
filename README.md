# agree

## The idea
- I was working on our repo for my job and we had tons of drifting schemas across FE (Next.js ie Typescript) / BE (Python). In retrospect, we should've started out generating types from OpenAPI specs to have them match.
- Overhauls like codegen etc are not always possible. In that case, we still have all these disparate types that need to be kept in sync. If I change an int > string in the BE, I better hope it gets changed in random pages on FE.
- agree lets you tag types with a comment string like `// [agree:{entity}:{agree_type}]`. So if you have a type `Event{}` and some child type `EventUpdate{}`, you can tag them both with `[agree:event:source]` or `[agree:event:some]` respectively. The `some` tag tells the CLI that not all attributes will be present, but any that are present from `source` should be in sync. Or you can use `strict` so all types must match.
- The CLI is aimed at CI/CD workflows — it checks all tagged schemas and fails the workflow if types are out of sync. Doesn't transform code at all, so it's very lightweight. More of a flagging system in case people don't realize types have drifted.
- Designed to work with piping, so output can be piped into a GH action or AI agent CLI to automatically fix detected drift.

## Current state

A working example using the pydantic schemas in `parsers/python/example/`. Try it with:

```bash
go run . check -v
```

**Requirements:**
- Go installed
- Docker CLI installed with Docker daemon running (used to run the Python parser)

**Limitations / known gaps:**
- Only works with Pydantic schemas for now
- Missing some type parsing (dicts, `Any`, etc.)
- Paths are currently hardcoded to the example — will make it a proper CLI that can point at any directory soon

## Architecture

Go CLI (cobra) orchestrates language-specific parsers → each parser gathers tagged schemas and their fields into a universal data structure → Go CLI does final matching and diff'ing. This means any language can be supported by just writing a parser for it.

Currently uses Docker to run the Python parser, which works fine but adds a little startup time.

## Next steps

- Make the CLI accept arbitrary file paths rather than the hardcoded example
- Add parsers for SQLAlchemy models, Zod schemas, TypeScript types, etc.
- Possibly move all parsing to the Go side using tree-sitter to eliminate the Docker dependency — or leave it as-is since Docker works fine and keeps the parsers isolated
