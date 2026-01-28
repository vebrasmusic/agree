# agree

## The idea
- I was working on our repo for my job and we had tons of drifting schemas across FE (Next.js ie Typescript) / BE (Python). In retrospect, we should've started out generating types from OpenAPI specs to have them match.
- Overhauls like codegen etc are not always possible. In that case, we still have all these disparate types that need to be kept in sync. If I change an int > string in the BE, I better hope it gets changed in random pages on FE.
- agree will let you tag types with a comment string like // [agree:{entity}:{agree_type}] , so if I have a type Event{} and some child type EventUpdate{} kinda thing, I can tag them both with [agree:event:source] or [agree:event:some], respectively. the 'some' tag lets the cli know that not all attributes will be present, but any that are present from 'source' should be in sync. or you can have them be 'strict', so all types should match.
- the cli is aimed at CI/CD workflows, so it'll just check all tagged stuff (with some config of what files to check) and fail the workflow if types are out of sync. Doesn't transform code at all, so it'll be very lightweight. More of a flagging system in case people don't realize types have drifted.

## Overhaul (1/25/26)
- I'm picking this back up, all work is now being done in ft/go-time branch.
- decided to scrap original python-only build. instead will have a Go CLI (using cobra) that orchestrates to TS / Python CST parsers > gather all tagged schemas and their attributes into a universal data structure > send to Go CLI for final matching and diff'ing. In the future then could add any arbitrary amount of parsers for other languages etc. 

1. create a Python cli that can check if there is drift between Pydantic schemas that mirror each other
2. add support for checking between sqlalchemy models and schemas
