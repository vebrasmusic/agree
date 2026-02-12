package core

import (
	"encoding/json"
	"testing"
)

func TestParseParsedTypes(t *testing.T) {
	got := ParseParsedTypes([]string{
		"int",
		"float64",
		"dict",
		"UUID",
		"None",
		"list",
		"float64", // duplicate to ensure dedupe
	})

	want := []ParsedType{
		ParsedTypeInteger,
		ParsedTypeNumber,
		ParsedTypeObject,
		ParsedTypeUUID,
		ParsedTypeNull,
		ParsedTypeArray,
	}

	if len(got) != len(want) {
		t.Fatalf("unexpected parsed type count: got=%d want=%d", len(got), len(want))
	}

	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("unexpected parsed type at index %d: got=%v want=%v", i, got[i], want[i])
		}
	}
}

func TestParsedTypeUnmarshalJSON(t *testing.T) {
	var parsed []ParsedType
	if err := json.Unmarshal([]byte(`["int","str","None","list","dict"]`), &parsed); err != nil {
		t.Fatalf("unexpected unmarshal error: %v", err)
	}

	want := []ParsedType{
		ParsedTypeInteger,
		ParsedTypeString,
		ParsedTypeNull,
		ParsedTypeArray,
		ParsedTypeObject,
	}

	if len(parsed) != len(want) {
		t.Fatalf("unexpected parsed type count: got=%d want=%d", len(parsed), len(want))
	}

	for i := range want {
		if parsed[i] != want[i] {
			t.Fatalf("unexpected parsed type at index %d: got=%v want=%v", i, parsed[i], want[i])
		}
	}
}
