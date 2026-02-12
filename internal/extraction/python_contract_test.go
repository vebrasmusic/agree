package extraction

import (
	"testing"

	"github.com/vebrasmusic/agree/internal/core"
	"github.com/vebrasmusic/agree/internal/testutil"
)

func TestExtractPythonEntities_ParserContract(t *testing.T) {
	testutil.RequireDocker(t)
	root := testutil.MaterializePydanticRepo(t)

	dto, err := ExtractPythonEntities(root, "**/*.py", nil)
	if err != nil {
		t.Fatalf("extract python entities: %v", err)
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

	// Enforced parser contract for commonly used nested Pydantic type shapes.
	expectTypes(t, got, "profile", "ProfileSource", "email",
		[]core.ParsedType{core.ParsedTypeString, core.ParsedTypeNull})
	expectTypes(t, got, "profile", "ProfileSource", "tags",
		[]core.ParsedType{core.ParsedTypeArray, core.ParsedTypeString})
	expectTypes(t, got, "profile", "ProfileSource", "preferences",
		[]core.ParsedType{core.ParsedTypeObject, core.ParsedTypeString, core.ParsedTypeAny})
	expectTypes(t, got, "profile", "ProfileSource", "metadata",
		[]core.ParsedType{
			core.ParsedTypeObject,
			core.ParsedTypeString,
			core.ParsedTypeArray,
			core.ParsedTypeInteger,
			core.ParsedTypeNull,
		})
	expectTypes(t, got, "profile", "ProfileSource", "scores",
		[]core.ParsedType{core.ParsedTypeTuple, core.ParsedTypeInteger, core.ParsedTypeNumber})
	expectTypes(t, got, "profile", "ProfileSource", "permissions",
		[]core.ParsedType{core.ParsedTypeSet, core.ParsedTypeString})
	expectTypes(t, got, "profile", "ProfileSource", "contact_id",
		[]core.ParsedType{core.ParsedTypeUUID, core.ParsedTypeNull})
	expectTypes(t, got, "profile", "ProfileSource", "status",
		[]core.ParsedType{core.ParsedTypeEnum, core.ParsedTypeString})

	expectTypes(t, got, "payload", "PayloadSource", "payload",
		[]core.ParsedType{
			core.ParsedTypeObject,
			core.ParsedTypeString,
			core.ParsedTypeArray,
			core.ParsedTypeInteger,
			core.ParsedTypeNull,
		})
	expectTypes(t, got, "payload", "PayloadSource", "attributes",
		[]core.ParsedType{
			core.ParsedTypeArray,
			core.ParsedTypeObject,
			core.ParsedTypeString,
			core.ParsedTypeInteger,
		})
	expectTypes(t, got, "payload", "PayloadSource", "tuple_data",
		[]core.ParsedType{
			core.ParsedTypeTuple,
			core.ParsedTypeObject,
			core.ParsedTypeString,
			core.ParsedTypeInteger,
			core.ParsedTypeNumber,
			core.ParsedTypeNull,
		})
	expectTypes(t, got, "payload", "PayloadSource", "indexed",
		[]core.ParsedType{
			core.ParsedTypeObject,
			core.ParsedTypeString,
			core.ParsedTypeArray,
			core.ParsedTypeInteger,
			core.ParsedTypeNull,
		})

	// Hard contract: parser output should not normalize any known test field to unknown.
	for entity, schemas := range got {
		for schemaName, attrs := range schemas {
			for attrName, types := range attrs {
				for _, parsedType := range types {
					if parsedType == core.ParsedTypeUnknown {
						t.Fatalf("unexpected unknown type for %s.%s.%s", entity, schemaName, attrName)
					}
				}
			}
		}
	}
}

func flattenTypesByEntitySchemaAttr(dto *core.Dto) map[string]map[string]map[string][]core.ParsedType {
	out := make(map[string]map[string]map[string][]core.ParsedType)
	for _, multiMap := range dto.MultiMaps {
		for entityKey, schemas := range multiMap {
			entity := string(entityKey)
			if _, ok := out[entity]; !ok {
				out[entity] = make(map[string]map[string][]core.ParsedType)
			}

			for _, schema := range schemas {
				attrs := make(map[string][]core.ParsedType)
				for _, attr := range schema.Attributes {
					attrs[attr.Name] = attr.Types
				}
				out[entity][schema.Name] = attrs
			}
		}
	}
	return out
}

func expectTypes(
	t *testing.T,
	contract map[string]map[string]map[string][]core.ParsedType,
	entity string,
	schema string,
	attr string,
	expected []core.ParsedType,
) {
	t.Helper()

	schemas, ok := contract[entity]
	if !ok {
		t.Fatalf("missing entity in parser output contract: %s", entity)
	}
	attrs, ok := schemas[schema]
	if !ok {
		t.Fatalf("missing schema in parser output contract: %s.%s", entity, schema)
	}
	got, ok := attrs[attr]
	if !ok {
		t.Fatalf("missing attr in parser output contract: %s.%s.%s", entity, schema, attr)
	}

	if len(got) != len(expected) {
		t.Fatalf(
			"unexpected type count for %s.%s.%s: got=%v expected=%v",
			entity,
			schema,
			attr,
			core.ParsedTypesToStrings(got),
			core.ParsedTypesToStrings(expected),
		)
	}
	for i := range expected {
		if got[i] != expected[i] {
			t.Fatalf(
				"unexpected type at index %d for %s.%s.%s: got=%v expected=%v (all got=%v)",
				i,
				entity,
				schema,
				attr,
				got[i],
				expected[i],
				core.ParsedTypesToStrings(got),
			)
		}
	}
}
