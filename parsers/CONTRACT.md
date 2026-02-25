# Parser Output Contract

Every language parser is a black box. The Go CLI only assumes that parser stdout is valid JSON matching this shape:

```json
{
  "multi_maps": [
    {
      "<entity>": [
        {
          "name": "<schema name>",
          "starting_line_number": 1,
          "agree_type": 0,
          "attributes": [
            {
              "name": "<attribute name>",
              "starting_line_number": 2,
              "types": ["string", "null"],
              "raw_text": "field: str | None"
            }
          ],
          "file_path": "relative/path/to/file"
        }
      ]
    }
  ]
}
```

## Required fields
- `multi_maps`: array of maps keyed by entity name.
- Schema object fields:
`name`, `starting_line_number`, `agree_type`, `attributes`, `file_path`.
- Attribute object fields:
`name`, `starting_line_number`, `types`, `raw_text`.

## `agree_type` enum
- `0` = source
- `1` = some
- `2` = all

## Type tokens
Parsers should emit normalized string tokens that Go can map to internal parsed types, including:
`any`, `unknown`, `null`, `boolean`, `integer`, `number`, `string`, `bytes`, `date`, `time`, `datetime`, `uuid`, `enum`, `object`, `array`, `tuple`, `set`.

## Notes
- `file_path` must be relative to the parser root path argument.
- Unknown or unsupported syntax should degrade gracefully (emit `unknown` types when needed), not crash extraction.
