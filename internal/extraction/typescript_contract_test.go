package extraction

import (
	"encoding/json"
	"testing"

	"github.com/vebrasmusic/agree/internal/core"
	"github.com/vebrasmusic/agree/internal/testutil"
)

func TestExtractTypeScriptEntities_ParserContract(t *testing.T) {
	testutil.RequireDocker(t)
	root := testutil.MaterializeTypeScriptRepo(t)

	dto, err := ExtractTypeScriptEntities(root, "**/*.{ts,tsx}", nil)
	if err != nil {
		t.Fatalf("extract typescript entities: %v", err)
	}

	got := flattenTypesByEntitySchemaAttr(dto)
	if len(got) != 2 {
		t.Fatalf("unexpected entity count in parser contract: got=%d want=2", len(got))
	}
	if len(got["profile"]) != 2 {
		t.Fatalf("unexpected profile schema count in parser contract: got=%d want=2", len(got["profile"]))
	}
	if len(got["payload"]) != 2 {
		t.Fatalf("unexpected payload schema count in parser contract: got=%d want=2", len(got["payload"]))
	}

	expectTypes(t, got, "profile", "ProfileSource", "email",
		[]core.ParsedType{core.ParsedTypeString, core.ParsedTypeNull})
	expectTypes(t, got, "profile", "ProfileSource", "tags",
		[]core.ParsedType{core.ParsedTypeArray, core.ParsedTypeString})
	expectTypes(t, got, "profile", "ProfileSource", "status",
		[]core.ParsedType{core.ParsedTypeEnum, core.ParsedTypeString})
	expectTypes(t, got, "profile", "ProfileSource", "createdAt",
		[]core.ParsedType{core.ParsedTypeDate})

	expectTypes(t, got, "payload", "PayloadSource", "note",
		[]core.ParsedType{core.ParsedTypeString, core.ParsedTypeNull})
	expectTypes(t, got, "payload", "PayloadSource", "aliases",
		[]core.ParsedType{core.ParsedTypeArray, core.ParsedTypeString, core.ParsedTypeNull})
	expectTypes(t, got, "payload", "PayloadSource", "enabled",
		[]core.ParsedType{core.ParsedTypeBoolean})
}

func TestParserOutputContract_RoundTripPythonAndTypeScript(t *testing.T) {
	testutil.RequireDocker(t)

	tests := []struct {
		name    string
		root    func(t testing.TB) string
		extract func(root, glob string, excludeDirs []string) (*core.Dto, error)
		glob    string
	}{
		{
			name:    "python",
			root:    testutil.MaterializePydanticRepo,
			extract: ExtractPythonEntities,
			glob:    "**/*.py",
		},
		{
			name:    "typescript",
			root:    testutil.MaterializeTypeScriptRepo,
			extract: ExtractTypeScriptEntities,
			glob:    "**/*.{ts,tsx}",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			root := tt.root(t)
			dto, err := tt.extract(root, tt.glob, nil)
			if err != nil {
				t.Fatalf("extract entities: %v", err)
			}

			blob, err := json.Marshal(dto)
			if err != nil {
				t.Fatalf("marshal dto: %v", err)
			}

			var roundTripped core.Dto
			if err := json.Unmarshal(blob, &roundTripped); err != nil {
				t.Fatalf("unmarshal dto: %v", err)
			}

			if len(roundTripped.MultiMaps) == 0 {
				t.Fatalf("expected parser to emit at least one multimap")
			}

			for _, multiMap := range roundTripped.MultiMaps {
				for entity, schemas := range multiMap {
					if entity == "" {
						t.Fatalf("entity key must not be empty")
					}
					for _, schema := range schemas {
						if schema.Name == "" {
							t.Fatalf("schema name must not be empty")
						}
						if schema.StartingLineNumber <= 0 {
							t.Fatalf("schema line must be positive for %s", schema.Name)
						}
						if schema.FilePath == "" {
							t.Fatalf("schema file_path must not be empty for %s", schema.Name)
						}
						for _, attr := range schema.Attributes {
							if attr.Name == "" {
								t.Fatalf("attr name must not be empty")
							}
							if attr.StartingLineNumber <= 0 {
								t.Fatalf("attr line must be positive for %s.%s", schema.Name, attr.Name)
							}
						}
					}
				}
			}
		})
	}
}
