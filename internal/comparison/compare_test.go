package comparison

import (
	"testing"

	"github.com/google/go-cmp/cmp"
	"github.com/vebrasmusic/agree/internal/core"
)

func TestCompareEntities(t *testing.T) {
	// func CompareEntities(entities []core.Entity) (map[string][]ComparisonResult, error) {
	// need entities and expected result
	//
	tests := []struct {
		name          string
		entities      []core.Entity
		expectedError bool
		expected      map[string][]ComparisonResult
	}{
		{
			name: "perfect matches - all schemas match source correctly",
			entities: []core.Entity{
				{
					Name: "user",
					Source: &core.Schema{
						Name:               "User",
						StartingLineNumber: 10,
						AgreeType:          core.AgreeTypeSource,
						FilePath:           "models/user.go",
						Attributes: []core.Attribute{
							{Name: "user_id", StartingLineNumber: 11, Types: core.ParseParsedTypes([]string{"int"})},
							{Name: "username", StartingLineNumber: 12, Types: core.ParseParsedTypes([]string{"string"})},
							{Name: "email", StartingLineNumber: 13, Types: core.ParseParsedTypes([]string{"string"})},
							{Name: "is_active", StartingLineNumber: 14, Types: core.ParseParsedTypes([]string{"bool"})},
							{Name: "created_at", StartingLineNumber: 15, Types: core.ParseParsedTypes([]string{"time.Time"})},
						},
					},
					Other: []core.Schema{
						{
							Name:               "UserPartial",
							StartingLineNumber: 20,
							AgreeType:          core.AgreeTypeSome,
							FilePath:           "models/user.go",
							Attributes: []core.Attribute{
								{Name: "user_id", StartingLineNumber: 21, Types: core.ParseParsedTypes([]string{"int"})},
								{Name: "username", StartingLineNumber: 22, Types: core.ParseParsedTypes([]string{"string"})},
							},
						},
						{
							Name:               "UserComplete",
							StartingLineNumber: 30,
							AgreeType:          core.AgreeTypeAll,
							FilePath:           "models/user.go",
							Attributes: []core.Attribute{
								{Name: "user_id", StartingLineNumber: 31, Types: core.ParseParsedTypes([]string{"int"})},
								{Name: "username", StartingLineNumber: 32, Types: core.ParseParsedTypes([]string{"string"})},
								{Name: "email", StartingLineNumber: 33, Types: core.ParseParsedTypes([]string{"string"})},
								{Name: "is_active", StartingLineNumber: 34, Types: core.ParseParsedTypes([]string{"bool"})},
								{Name: "created_at", StartingLineNumber: 35, Types: core.ParseParsedTypes([]string{"time.Time"})},
							},
						},
						{
							Name:               "UserUpdate",
							StartingLineNumber: 40,
							AgreeType:          core.AgreeTypeSome,
							FilePath:           "models/user.go",
							Attributes: []core.Attribute{
								{Name: "email", StartingLineNumber: 41, Types: core.ParseParsedTypes([]string{"string"})},
								{Name: "is_active", StartingLineNumber: 42, Types: core.ParseParsedTypes([]string{"bool"})},
							},
						},
					},
				},
			},
			expectedError: false,
			expected: map[string][]ComparisonResult{
				"user": {
					{SchemaName: "UserPartial", SchemaStartingLine: 20, SchemaFilePath: "models/user.go", Mismatches: []Mismatch{}},
					{SchemaName: "UserComplete", SchemaStartingLine: 30, SchemaFilePath: "models/user.go", Mismatches: []Mismatch{}},
					{SchemaName: "UserUpdate", SchemaStartingLine: 40, SchemaFilePath: "models/user.go", Mismatches: []Mismatch{}},
				},
			},
		},
		{
			name: "mixed mismatches - one of each type (missing, extra, incorrect)",
			entities: []core.Entity{
				{
					Name: "product",
					Source: &core.Schema{
						Name:               "Product",
						StartingLineNumber: 10,
						AgreeType:          core.AgreeTypeSource,
						FilePath:           "models/product.go",
						Attributes: []core.Attribute{
							{Name: "product_id", StartingLineNumber: 11, Types: core.ParseParsedTypes([]string{"int"})},
							{Name: "name", StartingLineNumber: 12, Types: core.ParseParsedTypes([]string{"string"})},
							{Name: "price", StartingLineNumber: 13, Types: core.ParseParsedTypes([]string{"float64"})},
							{Name: "category", StartingLineNumber: 14, Types: core.ParseParsedTypes([]string{"string"})},
							{Name: "in_stock", StartingLineNumber: 15, Types: core.ParseParsedTypes([]string{"bool"})},
						},
					},
					Other: []core.Schema{
						{
							Name:               "ProductWithExtra",
							StartingLineNumber: 20,
							AgreeType:          core.AgreeTypeSome,
							FilePath:           "models/product.go",
							Attributes: []core.Attribute{
								{Name: "product_id", StartingLineNumber: 21, Types: core.ParseParsedTypes([]string{"int"})},
								{Name: "name", StartingLineNumber: 22, Types: core.ParseParsedTypes([]string{"string"})},
								{Name: "warehouse_id", StartingLineNumber: 23, Types: core.ParseParsedTypes([]string{"int"})}, // EXTRA - not in source
							},
						},
						{
							Name:               "ProductMissingField",
							StartingLineNumber: 30,
							AgreeType:          core.AgreeTypeAll,
							FilePath:           "models/product.go",
							Attributes: []core.Attribute{
								{Name: "product_id", StartingLineNumber: 31, Types: core.ParseParsedTypes([]string{"int"})},
								{Name: "name", StartingLineNumber: 32, Types: core.ParseParsedTypes([]string{"string"})},
								{Name: "price", StartingLineNumber: 33, Types: core.ParseParsedTypes([]string{"float64"})},
								{Name: "category", StartingLineNumber: 34, Types: core.ParseParsedTypes([]string{"string"})},
								// MISSING: in_stock field - required for "all" type
							},
						},
						{
							Name:               "ProductWrongType",
							StartingLineNumber: 40,
							AgreeType:          core.AgreeTypeSome,
							FilePath:           "models/product.go",
							Attributes: []core.Attribute{
								{Name: "product_id", StartingLineNumber: 41, Types: core.ParseParsedTypes([]string{"int"})},
								{Name: "price", StartingLineNumber: 42, Types: core.ParseParsedTypes([]string{"int"})}, // INCORRECT - should be float64
							},
						},
					},
				},
			},
			expectedError: false,
			expected: map[string][]ComparisonResult{
				"product": {
					{
						SchemaName:         "ProductWithExtra",
						SchemaStartingLine: 20,
						SchemaFilePath:     "models/product.go",
						Mismatches: []Mismatch{
							{
								Reason: MismatchExtra,
								Attr: core.Attribute{
									Name:               "warehouse_id",
									StartingLineNumber: 23,
									Types:              core.ParseParsedTypes([]string{"int"}),
								},
								SourceSchema:   "models/product.go",
								ComparedSchema: "models/product.go",
							},
						},
					},
					{
						SchemaName:         "ProductMissingField",
						SchemaStartingLine: 30,
						SchemaFilePath:     "models/product.go",
						Mismatches: []Mismatch{
							{
								Reason:       MismatchMissing,
								Attr:         core.Attribute{Name: "in_stock", StartingLineNumber: 15, Types: core.ParseParsedTypes([]string{"bool"})},
								CorrectValue: core.ParseParsedTypes([]string{"bool"}),
								SourceAttr: &core.Attribute{
									Name:               "in_stock",
									StartingLineNumber: 15,
									Types:              core.ParseParsedTypes([]string{"bool"}),
								},
								SourceSchema:   "models/product.go",
								ComparedSchema: "models/product.go",
							},
						},
					},
					{
						SchemaName:         "ProductWrongType",
						SchemaStartingLine: 40,
						SchemaFilePath:     "models/product.go",
						Mismatches: []Mismatch{
							{
								Reason: MismatchIncorrect,
								Attr: core.Attribute{
									Name:               "price",
									StartingLineNumber: 42,
									Types:              core.ParseParsedTypes([]string{"int"}),
								},
								CorrectValue: core.ParseParsedTypes([]string{"float64"}),
								SourceAttr: &core.Attribute{
									Name:               "price",
									StartingLineNumber: 13,
									Types:              core.ParseParsedTypes([]string{"float64"}),
								},
								SourceSchema:   "models/product.go",
								ComparedSchema: "models/product.go",
							},
						},
					},
				},
			},
		},
		{
			name: "error state - entity missing source schema",
			entities: []core.Entity{
				{
					Name:   "order",
					Source: nil, // NO SOURCE - should trigger validation error
					Other: []core.Schema{
						{
							Name:               "OrderSummary",
							StartingLineNumber: 20,
							AgreeType:          core.AgreeTypeSome,
							FilePath:           "models/order.go",
							Attributes: []core.Attribute{
								{Name: "order_id", StartingLineNumber: 21, Types: core.ParseParsedTypes([]string{"int"})},
								{Name: "total", StartingLineNumber: 22, Types: core.ParseParsedTypes([]string{"float64"})},
							},
						},
					},
				},
			},
			expectedError: true,
			expected:      nil,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			result, err := CompareEntities(tt.entities)

			// Check error expectation
			if tt.expectedError && err == nil {
				t.Errorf("expected error but got none")
			}
			if !tt.expectedError && err != nil {
				t.Errorf("unexpected error: %v", err)
			}

			// Check result if no error expected
			if !tt.expectedError {
				if diff := cmp.Diff(tt.expected, result); diff != "" {
					t.Errorf("CompareEntities() mismatch (-want +got):\n%s", diff)
				}
			}
		})
	}
}
