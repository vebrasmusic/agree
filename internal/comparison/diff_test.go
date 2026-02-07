package comparison

import (
	"bytes"
	"io"
	"os"
	"strings"
	"testing"

	"github.com/vebrasmusic/agree/internal/core"
)

// Helper function to capture stdout
func captureOutput(f func()) string {
	old := os.Stdout
	r, w, _ := os.Pipe()
	os.Stdout = w

	f()

	w.Close()
	os.Stdout = old

	var buf bytes.Buffer
	io.Copy(&buf, r)
	return buf.String()
}

func TestCalculateDiff_EmptyResults(t *testing.T) {
	results := make(map[string][]ComparisonResult)

	output := captureOutput(func() {
		err := CalculateDiff(results, false)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	if !strings.Contains(output, "No comparisons to display") {
		t.Errorf("Expected 'No comparisons to display', got: %s", output)
	}
}

func TestCalculateDiff_NoMismatches(t *testing.T) {
	results := map[string][]ComparisonResult{
		"user": {
			{
				SchemaName: "UserPartial",
				Mismatches: []Mismatch{},
			},
			{
				SchemaName: "UserComplete",
				Mismatches: []Mismatch{},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, false)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// Check that summary is printed
	if !strings.Contains(output, "SUMMARY") {
		t.Error("Expected SUMMARY header")
	}

	// Check that entity name appears
	if !strings.Contains(output, "user") {
		t.Error("Expected 'user' entity name")
	}

	// Check that schema names appear
	if !strings.Contains(output, "UserPartial") {
		t.Error("Expected 'UserPartial' schema name")
	}
	if !strings.Contains(output, "UserComplete") {
		t.Error("Expected 'UserComplete' schema name")
	}

	// Check that checkmarks appear (indicating no mismatches)
	if !strings.Contains(output, "✓") {
		t.Error("Expected checkmark for schemas with no mismatches")
	}

	// Should not contain detailed mismatches in non-verbose mode
	if strings.Contains(output, "DETAILED MISMATCHES") {
		t.Error("Should not contain detailed mismatches in non-verbose mode")
	}
}

func TestCalculateDiff_WithMismatches(t *testing.T) {
	results := map[string][]ComparisonResult{
		"product": {
			{
				SchemaName: "ProductComplete",
				Mismatches: []Mismatch{},
			},
			{
				SchemaName: "ProductBadSome",
				Mismatches: []Mismatch{
					{
						Attr: core.Attribute{
							Name:               "price",
							StartingLineNumber: 54,
							Types:              []string{"int"},
						},
						Reason:       MismatchIncorrect,
						CorrectValue: []string{"float"},
					},
				},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, false)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// Check summary appears
	if !strings.Contains(output, "SUMMARY") {
		t.Error("Expected SUMMARY header")
	}

	// Check that red cross appears for schema with mismatches
	if !strings.Contains(output, "✗") {
		t.Error("Expected red cross for schema with mismatches")
	}

	// Check that mismatch count appears
	if !strings.Contains(output, "1") {
		t.Error("Expected mismatch count")
	}
}

func TestCalculateDiff_VerboseMode(t *testing.T) {
	results := map[string][]ComparisonResult{
		"user": {
			{
				SchemaName:         "UserBadSome",
				SchemaStartingLine: 46,
				SchemaFilePath:     "users.py",
				Mismatches: []Mismatch{
					{
						Attr: core.Attribute{
							Name:               "phone",
							StartingLineNumber: 50,
							Types:              []string{"str"},
						},
						Reason:         MismatchExtra,
						CorrectValue:   nil,
						ComparedSchema: "users.py",
					},
				},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, true)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// Check that both summary and detailed sections appear
	if !strings.Contains(output, "SUMMARY") {
		t.Error("Expected SUMMARY header")
	}
	if !strings.Contains(output, "DETAILED MISMATCHES") {
		t.Error("Expected DETAILED MISMATCHES header in verbose mode")
	}

	// Check that entity and schema labels appear
	if !strings.Contains(output, "Entity:") {
		t.Error("Expected Entity label in verbose mode")
	}
	if !strings.Contains(output, "Schema:") {
		t.Error("Expected Schema label in verbose mode")
	}

	// Check that attribute details appear
	if !strings.Contains(output, "Attribute:") {
		t.Error("Expected Attribute label in verbose mode")
	}
	if !strings.Contains(output, "phone") {
		t.Error("Expected attribute name 'phone' in verbose mode")
	}

	// Check that "Extra" reason appears (new format doesn't have "Reason:" label)
	if !strings.Contains(output, "Extra") {
		t.Error("Expected 'Extra' mismatch type in verbose mode")
	}

	// Check that line number appears in Location line
	if !strings.Contains(output, ":50") {
		t.Error("Expected line number 50 in location in verbose mode")
	}
}

func TestCalculateDiff_AllMismatchTypes(t *testing.T) {
	results := map[string][]ComparisonResult{
		"order": {
			{
				SchemaName:         "OrderTest",
				SchemaStartingLine: 5,
				SchemaFilePath:     "orders.py",
				Mismatches: []Mismatch{
					{
						Attr: core.Attribute{
							Name:               "missing_field",
							StartingLineNumber: 10,
							Types:              []string{"str"},
						},
						Reason:         MismatchMissing,
						CorrectValue:   []string{"str"},
						ComparedSchema: "orders.py",
					},
					{
						Attr: core.Attribute{
							Name:               "extra_field",
							StartingLineNumber: 20,
							Types:              []string{"int"},
						},
						Reason:         MismatchExtra,
						CorrectValue:   nil,
						ComparedSchema: "orders.py",
					},
					{
						Attr: core.Attribute{
							Name:               "wrong_type_field",
							StartingLineNumber: 30,
							Types:              []string{"str"},
						},
						Reason:         MismatchIncorrect,
						CorrectValue:   []string{"int"},
						ComparedSchema: "orders.py",
					},
				},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, true)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// Check that all three mismatch types appear
	if !strings.Contains(output, "Missing") {
		t.Error("Expected 'Missing' mismatch type")
	}
	if !strings.Contains(output, "Extra") {
		t.Error("Expected 'Extra' mismatch type")
	}
	if !strings.Contains(output, "Incorrect") {
		t.Error("Expected 'Incorrect' mismatch type")
	}

	// Check that all attribute names appear
	if !strings.Contains(output, "missing_field") {
		t.Error("Expected 'missing_field' attribute")
	}
	if !strings.Contains(output, "extra_field") {
		t.Error("Expected 'extra_field' attribute")
	}
	if !strings.Contains(output, "wrong_type_field") {
		t.Error("Expected 'wrong_type_field' attribute")
	}

	// Check that mismatch count is correct (3 mismatches)
	if !strings.Contains(output, "3 mismatch") {
		t.Error("Expected mismatch count of 3")
	}
}

func TestCalculateDiff_MultipleEntities(t *testing.T) {
	results := map[string][]ComparisonResult{
		"zebra": {
			{
				SchemaName: "ZebraComplete",
				Mismatches: []Mismatch{},
			},
		},
		"apple": {
			{
				SchemaName: "AppleComplete",
				Mismatches: []Mismatch{},
			},
		},
		"banana": {
			{
				SchemaName: "BananaComplete",
				Mismatches: []Mismatch{},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, false)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// Find positions of entity names in output
	applePos := strings.Index(output, "apple")
	bananaPos := strings.Index(output, "banana")
	zebraPos := strings.Index(output, "zebra")

	// Verify all entities appear
	if applePos == -1 {
		t.Error("Expected 'apple' entity")
	}
	if bananaPos == -1 {
		t.Error("Expected 'banana' entity")
	}
	if zebraPos == -1 {
		t.Error("Expected 'zebra' entity")
	}

	// Verify alphabetical ordering
	if !(applePos < bananaPos && bananaPos < zebraPos) {
		t.Error("Expected entities to be sorted alphabetically (apple, banana, zebra)")
	}
}

func TestCalculateDiff_MultipleTypesInCorrectValue(t *testing.T) {
	results := map[string][]ComparisonResult{
		"mixed": {
			{
				SchemaName:         "MixedTypes",
				SchemaStartingLine: 5,
				SchemaFilePath:     "test.py",
				Mismatches: []Mismatch{
					{
						Attr: core.Attribute{
							Name:               "flexible_field",
							StartingLineNumber: 15,
							Types:              []string{"str"},
							RawText:            "flexible_field: str",
						},
						Reason:       MismatchIncorrect,
						CorrectValue: []string{"str", "int", "float"},
						SourceAttr: &core.Attribute{
							Name:               "flexible_field",
							StartingLineNumber: 10,
							Types:              []string{"str", "int", "float"},
							RawText:            "flexible_field: str | int | float",
						},
						SourceSchema:   "test.py",
						ComparedSchema: "test.py",
					},
				},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, true)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// Check that multiple types appear in Expected line
	if !strings.Contains(output, "Expected:") {
		t.Error("Expected 'Expected:' label in verbose mode")
	}

	// Should contain all three types (from raw text: "flexible_field: str | int | float")
	if !strings.Contains(output, "str") || !strings.Contains(output, "int") || !strings.Contains(output, "float") {
		t.Error("Expected all three types (str, int, float) to appear")
	}

	// Should show the raw text from source
	if !strings.Contains(output, "flexible_field: str | int | float") {
		t.Error("Expected source raw text to appear in output")
	}
}

func TestCalculateDiff_LongEntityName(t *testing.T) {
	longName := strings.Repeat("a", 60) // 60 characters, exceeds max width of 50

	results := map[string][]ComparisonResult{
		longName: {
			{
				SchemaName: "TestSchema",
				Mismatches: []Mismatch{},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, false)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// Should contain ellipsis for truncated name
	if !strings.Contains(output, "...") {
		t.Error("Expected long entity name to be truncated with ellipsis")
	}
}

func TestSortedEntityKeys(t *testing.T) {
	results := map[string][]ComparisonResult{
		"zebra":  {{SchemaName: "Test1"}},
		"apple":  {{SchemaName: "Test2"}},
		"banana": {{SchemaName: "Test3"}},
	}

	sorted := sortedEntityKeys(results)

	expected := []string{"apple", "banana", "zebra"}
	if len(sorted) != len(expected) {
		t.Errorf("Expected %d keys, got %d", len(expected), len(sorted))
	}

	for i, key := range sorted {
		if key != expected[i] {
			t.Errorf("Expected key at position %d to be %s, got %s", i, expected[i], key)
		}
	}
}


func TestCalculateDiff_VerboseWithNoMismatches(t *testing.T) {
	results := map[string][]ComparisonResult{
		"perfect": {
			{
				SchemaName: "PerfectSchema",
				Mismatches: []Mismatch{},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, true)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// In verbose mode, schemas with no mismatches are now skipped in detailed section
	// Only the summary should show them with checkmarks
	if !strings.Contains(output, "✓") {
		t.Error("Expected checkmark for perfect schema in summary")
	}
}

func TestCalculateDiff_MismatchSorting(t *testing.T) {
	results := map[string][]ComparisonResult{
		"sorting_test": {
			{
				SchemaName: "TestSchema",
				Mismatches: []Mismatch{
					// Add mismatches in non-sorted order
					{
						Attr: core.Attribute{
							Name:               "zebra_field",
							StartingLineNumber: 30,
							Types:              []string{"str"},
						},
						Reason:       MismatchIncorrect,
						CorrectValue: []string{"int"},
					},
					{
						Attr: core.Attribute{
							Name:               "extra_field",
							StartingLineNumber: 20,
							Types:              []string{"str"},
						},
						Reason:       MismatchExtra,
						CorrectValue: nil,
					},
					{
						Attr: core.Attribute{
							Name:               "apple_field",
							StartingLineNumber: 10,
							Types:              []string{"str"},
						},
						Reason:       MismatchMissing,
						CorrectValue: []string{"str"},
					},
				},
			},
		},
	}

	output := captureOutput(func() {
		err := CalculateDiff(results, true)
		if err != nil {
			t.Errorf("Expected no error, got: %v", err)
		}
	})

	// Find positions of attribute names
	applePos := strings.Index(output, "apple_field")
	extraPos := strings.Index(output, "extra_field")
	zebraPos := strings.Index(output, "zebra_field")

	// Mismatches should be sorted by Reason (Missing=0, Extra=1, Incorrect=2)
	// Then by attribute name within same reason
	// So order should be: apple_field (Missing), extra_field (Extra), zebra_field (Incorrect)
	if !(applePos < extraPos && extraPos < zebraPos) {
		t.Error("Expected mismatches to be sorted by reason then by attribute name")
	}
}
