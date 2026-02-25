package extraction

import (
	"testing"

	"github.com/vebrasmusic/agree/internal/core"
	"github.com/vebrasmusic/agree/internal/testutil"
)

func TestExtractWithParsers_MixedLanguageRepoContract(t *testing.T) {
	testutil.RequireDocker(t)
	root := testutil.MaterializeMixedLanguageRepo(t)

	req := ParseRequest{
		RootPath:    root,
		ExcludeDirs: nil,
		Globs: map[Language]string{
			LanguagePython:     "**/*.py",
			LanguageTypeScript: "**/*.{ts,tsx}",
		},
	}

	dto, err := ExtractWithParsers(req, []Language{LanguagePython, LanguageTypeScript})
	if err != nil {
		t.Fatalf("extract with parsers: %v", err)
	}

	got := flattenTypesByEntitySchemaAttr(dto)
	if len(got["event"]) != 2 {
		t.Fatalf("expected two event schemas (source + all), got %d", len(got["event"]))
	}

	expectTypes(t, got, "event", "EventSource", "id",
		[]core.ParsedType{core.ParsedTypeString})
	expectTypes(t, got, "event", "EventReplica", "id",
		[]core.ParsedType{core.ParsedTypeString})
	expectTypes(t, got, "event", "EventReplica", "tags",
		[]core.ParsedType{core.ParsedTypeArray, core.ParsedTypeString})
}

func TestExtractWithParsers_UnknownLanguage(t *testing.T) {
	req := ParseRequest{
		RootPath: ".",
		Globs:    map[Language]string{},
	}

	_, err := ExtractWithParsers(req, []Language{"ruby"})
	if err == nil {
		t.Fatalf("expected unknown language error")
	}
}
