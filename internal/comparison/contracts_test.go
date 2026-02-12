package comparison

import (
	"testing"

	"github.com/fatih/color"
	"github.com/vebrasmusic/agree/internal/core"
)

func TestPipelineContracts_ConsolidateCompareDiff(t *testing.T) {
	prevNoColor := color.NoColor
	color.NoColor = true
	t.Cleanup(func() {
		color.NoColor = prevNoColor
	})

	dto := &core.Dto{
		MultiMaps: []core.MultiMap{
			{
				"account": {
					{
						Name:               "AccountSource",
						StartingLineNumber: 10,
						AgreeType:          core.AgreeTypeSource,
						FilePath:           "source.py",
						Attributes: []core.Attribute{
							{
								Name:               "id",
								StartingLineNumber: 11,
								Types:              core.ParseParsedTypes([]string{"int"}),
								RawText:            "id: int",
							},
							{
								Name:               "email",
								StartingLineNumber: 12,
								Types:              core.ParseParsedTypes([]string{"str", "None"}),
								RawText:            "email: str | None",
							},
							{
								Name:               "tags",
								StartingLineNumber: 13,
								Types:              core.ParseParsedTypes([]string{"list", "str"}),
								RawText:            "tags: list[str]",
							},
						},
					},
					{
						Name:               "AccountSome",
						StartingLineNumber: 20,
						AgreeType:          core.AgreeTypeSome,
						FilePath:           "some.py",
						Attributes: []core.Attribute{
							{
								Name:               "id",
								StartingLineNumber: 21,
								Types:              core.ParseParsedTypes([]string{"int"}),
								RawText:            "id: int",
							},
							{
								Name:               "email",
								StartingLineNumber: 22,
								Types:              core.ParseParsedTypes([]string{"float"}),
								RawText:            "email: float",
							},
							{
								Name:               "extra_note",
								StartingLineNumber: 23,
								Types:              core.ParseParsedTypes([]string{"str"}),
								RawText:            "extra_note: str",
							},
						},
					},
					{
						Name:               "AccountAll",
						StartingLineNumber: 30,
						AgreeType:          core.AgreeTypeAll,
						FilePath:           "all.py",
						Attributes: []core.Attribute{
							{
								Name:               "id",
								StartingLineNumber: 31,
								Types:              core.ParseParsedTypes([]string{"int"}),
								RawText:            "id: int",
							},
						},
					},
				},
			},
		},
	}

	entities, err := ConsolidateMaps(dto)
	if err != nil {
		t.Fatalf("consolidate maps: %v", err)
	}
	if len(entities) != 1 {
		t.Fatalf("unexpected entity count: got=%d want=1", len(entities))
	}
	if entities[0].Source == nil {
		t.Fatalf("expected source schema for entity %s", entities[0].Name)
	}
	if len(entities[0].Other) != 2 {
		t.Fatalf("unexpected other schema count: got=%d want=2", len(entities[0].Other))
	}
	if entities[0].Other[0].Name != "AccountSome" || entities[0].Other[1].Name != "AccountAll" {
		t.Fatalf("unexpected other schema order: got=[%s, %s]", entities[0].Other[0].Name, entities[0].Other[1].Name)
	}

	results, err := CompareEntities(entities)
	if err != nil {
		t.Fatalf("compare entities: %v", err)
	}

	schemaToReasons := mismatchContract(results["account"])
	expectMismatchContract(t, schemaToReasons, "AccountSome", []string{
		"extra:extra_note",
		"incorrect:email",
	})
	expectMismatchContract(t, schemaToReasons, "AccountAll", []string{
		"missing:email",
		"missing:tags",
	})

	diffOutput, err := CalculateDiff(results, false)
	if err != nil {
		t.Fatalf("calculate diff: %v", err)
	}

	got := diffOutput.StatusMessage + diffOutput.Summary
	expected := "\nMismatches found in schemas.\n\n" +
		"=== SUMMARY ===\n" +
		"Entity  | Schema      | Status\n" +
		"--------|-------------|-----------\n" +
		"account | AccountSome | ✗ 2\n" +
		"        | AccountAll  | ✗ 2\n"

	if got != expected {
		t.Fatalf("unexpected diff output:\n--- got ---\n%s\n--- expected ---\n%s", got, expected)
	}
}

func mismatchContract(results []ComparisonResult) map[string][]string {
	out := make(map[string][]string)
	for _, result := range results {
		contracts := make([]string, 0, len(result.Mismatches))
		for _, mismatch := range result.Mismatches {
			contracts = append(contracts, mismatch.Reason.String()+":"+mismatch.Attr.Name)
		}
		out[result.SchemaName] = contracts
	}
	return out
}

func expectMismatchContract(
	t *testing.T,
	contract map[string][]string,
	schema string,
	expected []string,
) {
	t.Helper()

	got, ok := contract[schema]
	if !ok {
		t.Fatalf("missing schema in comparison contract: %s", schema)
	}
	if len(got) != len(expected) {
		t.Fatalf("unexpected mismatch count for %s: got=%v expected=%v", schema, got, expected)
	}
	for idx := range expected {
		if got[idx] != expected[idx] {
			t.Fatalf("unexpected mismatch entry %d for %s: got=%v expected=%v", idx, schema, got[idx], expected[idx])
		}
	}
}
