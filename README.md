# agree

Keep the seams of an app in sync by checking for contract drift.

The same model often gets written down more than once, such as an API schema and the interface the frontend uses for it. Change one and nothing tells you about the other. With agree, you mark both in comments and say how they should relate, and `agree run` fails when they stop matching.

> [!NOTE]
> agree is a work in progress. It reads TypeScript interfaces, object type aliases and Zod 4 schemas today. Blocks in other languages are found, but their models can't be compared yet.

## Example

Mark the schema in `api/user.ts`:

```ts
import { z } from "zod";

// agree: id=user.api
export const UserSchema = z.object({
  id: z.int(),
  email: z.email(),
  created_at: z.iso.datetime(),
});
// agree: end
```

Then mark the interface in `web/user.ts` and check it against the schema:

```ts
// agree: id=user.ui against=user.api mode=total
export interface User {
  id: string;
  email: string;
  createdAt: string;
}
// agree: end
```

`agree run` reports the `id` that drifted and exits with an error, so it can fail a CI job:

```text
web/user.ts:3: user.ui: id: string here, but number in user.api (api/user.ts:5)
Error: found 1 problem(s)
```

`created_at` and `createdAt` count as the same field, since names are compared after normalizing their case.

## Getting started

You need a Rust toolchain to build agree from source:

```sh
git clone https://github.com/vebrasmusic/agree.git
cd agree
cargo install --path .
```

Then, from the root of the project you want to check:

```sh
agree init   # create agree.toml
agree run    # check every block
agree graph  # show which blocks are checked against which
```

Add `-v` to `run` to see each model as agree read it, or to `graph` to see which models use each other.

## How it works

1. **Find blocks.** agree scans the project's text files for `agree:` comments. Each block wraps one model and has a unique `id`.
2. **Read models.** It parses the source, without running it, and turns each model into the same language-neutral shape: fields, their types, and whether they're optional or nullable.
3. **Resolve types.** A field whose type is another model, such as `address: Address`, is linked to the block that declares it.
4. **Compare pairs.** Each block with an `against` is compared with the block it names, and every difference is reported with its file and line.

### Modes

`mode` says which fields each side must have. Fields on both sides must always match.

| Mode | Meaning |
| --- | --- |
| `total` | Both blocks have the same fields. |
| `subset` | Every field here exists in the other block, which can have more. |
| `superset` | Every field in the other block exists here, and this one can have more. |
| `partial` | Either block can have fields the other doesn't. |

### Exceptions

- `ignore=password,address.zip` on the opening marker skips those fields.
- `// agree: skip=flags` on a field's line skips comparing whether it's optional or nullable.
- `// agree: ref=address.ui` on a field's line picks the block its type refers to, when several models share a name.

## Configuration

`agree init` writes an `agree.toml` with a comment on each setting. It covers the directories to skip, whether warnings fail the run (they do by default), and whether field names must be spelled exactly the same.

When agree finds a type it doesn't know, it adds it to `[overrides]` for you to fill in:

```toml
[overrides]
Decimal = "number"
```

## More

- [Checking Zod schemas](docs/zod.md) covers which Zod syntax is supported.
- Run `make` to list the build, test and lint commands for working on agree itself.
