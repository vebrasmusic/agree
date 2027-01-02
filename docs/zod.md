# Checking Zod schemas

Agree reads a subset of [Zod 4 Classic](https://zod.dev/api) in TypeScript and TSX files. It reads the source without loading your dependencies or running the application.

```ts
import { z } from "zod";

// agree: id=user.api
export const UserSchema = z.strictObject({
  id: z.int().positive(),
  email: z.email(),
  tags: z.array(z.string()).optional(),
});
// agree: end

// agree: id=user.ui against=user.api mode=total
interface User {
  id: number;
  email: string;
  tags?: string[];
}
// agree: end
```

Run `agree run -v` to see `grammar=zod` and `grammar=native` on the two models. Change the interface's `id` to `string` to see a type mismatch.

## Recognition

Use a top-level `const` or `export const` initialized directly with `z.object({...})`, `z.strictObject({...})`, or `z.looseObject({...})`. Mark one declaration per block. Keep any `type User = z.infer<typeof UserSchema>` outside the block.

Agree recognizes the following imports from `zod` or `zod/v4`.

- `import { z } from "zod"` or `import { z as schema } from "zod"`
- `import * as z from "zod"`
- `import z from "zod"`

Use the same binding throughout a schema. Add `grammar=zod` to the opening marker to require this reader. The hint still requires a recognized import and declaration.

## What gets compared

Agree compares declared fields, primitive types, lists, references, optionality and nullability. Validation constraints such as minimum length, email validity and unknown-key handling are outside the comparison.

- `z.string()`, common formats such as `z.uuid()`, `z.email()` and `z.iso.datetime()` map to strings.
- `z.number()`, `z.int()` and fixed-width number formats map to numbers. `z.boolean()` maps to boolean.
- Nested objects and arrays work with `z.array(schema)` or `schema.array()`.
- Optional, nullable and nullish fields work as wrappers or chained calls. Nullish sets both flags.
- A bare schema identifier such as `address: AddressSchema` uses Agree's existing model lookup. Mark the referenced schema separately. Use a field comment such as `// agree: ref=address.api` to disambiguate.

## Limits

Zod 3 and Zod Mini are unsupported. Agree does not inspect the installed package version. Shared syntax from a bare `zod` import can still match. Explicit `zod/v3` imports are excluded.

Re-exports, factories, local bindings inside functions and dynamic schemas are outside this reader. Unsupported object members or field expressions cause a diagnostic for the model, even with strict mode off. Examples include spreads, computed keys, transforms, defaults, coercion, unions and nullable array elements. Keep the contract explicit when input and output types differ.
