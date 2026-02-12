package comparison

import (
	"fmt"
	"path/filepath"
	"sort"
	"strings"

	"github.com/fatih/color"
	"github.com/vebrasmusic/agree/internal/core"
)

// DiffOutput contains formatted diff output ready for printing
type DiffOutput struct {
	StatusMessage string // "Mismatches found in schemas." or "All schemas agree."
	Summary       string // The summary table
	Details       string // Detailed mismatches (empty if not verbose or no mismatches)
	HasMismatches bool   // Whether any mismatches were found
}

// Color functions for terminal output
var (
	greenLine = color.New(color.FgGreen).SprintfFunc()
	redLine   = color.New(color.FgRed).SprintfFunc()
	boldText  = color.New(color.Bold).SprintFunc()
	cyanText  = color.New(color.FgCyan).SprintFunc()
	dimText   = color.New(color.Faint).SprintFunc()
)

// CalculateDiff generates a formatted diff report.
// Returns a DiffOutput struct containing status message, summary, and optional details.
func CalculateDiff(results map[string][]ComparisonResult, verbose bool) (DiffOutput, error) {
	if len(results) == 0 {
		return DiffOutput{
			StatusMessage: "No comparisons to display\n",
			Summary:       "",
			Details:       "",
			HasMismatches: false,
		}, nil
	}

	// Check if there are ANY mismatches across all entities
	hasAnyMismatches := false
	for _, comparisonResults := range results {
		for _, result := range comparisonResults {
			if len(result.Mismatches) > 0 {
				hasAnyMismatches = true
				break
			}
		}
		if hasAnyMismatches {
			break
		}
	}

	// Generate status message
	var statusMessage string
	if hasAnyMismatches {
		statusMessage = redLine("\nMismatches found in schemas.\n\n")
	} else {
		statusMessage = greenLine("\nAll schemas agree.\n\n")
	}

	// Generate summary
	summary := formatSummary(results)

	// Generate detailed mismatches ONLY if verbose flag is set AND there are mismatches
	var details string
	if verbose && hasAnyMismatches {
		details = "\n" + formatDetailedMismatches(results)
	}

	return DiffOutput{
		StatusMessage: statusMessage,
		Summary:       summary,
		Details:       details,
		HasMismatches: hasAnyMismatches,
	}, nil
}

// sortedEntityKeys extracts and sorts entity names alphabetically
func sortedEntityKeys(results map[string][]ComparisonResult) []string {
	keys := make([]string, 0, len(results))
	for key := range results {
		keys = append(keys, key)
	}
	sort.Strings(keys)
	return keys
}

// formatSummary generates a three-column table: Entity | Schema | Status
// Each schema gets its own row, colored red if mismatches, green if perfect
func formatSummary(results map[string][]ComparisonResult) string {
	var output strings.Builder

	output.WriteString(boldText("=== SUMMARY ==="))
	output.WriteString("\n")

	// Calculate column widths
	maxEntityWidth := len("Entity")
	maxSchemaWidth := len("Schema")
	sortedEntities := sortedEntityKeys(results)

	for _, entityName := range sortedEntities {
		if len(entityName) > maxEntityWidth {
			maxEntityWidth = len(entityName)
		}
		for _, result := range results[entityName] {
			if len(result.SchemaName) > maxSchemaWidth {
				maxSchemaWidth = len(result.SchemaName)
			}
		}
	}

	// Limit widths
	if maxEntityWidth > 30 {
		maxEntityWidth = 30
	}
	if maxSchemaWidth > 40 {
		maxSchemaWidth = 40
	}

	// Write header
	headerFormat := fmt.Sprintf("%%-%ds | %%-%ds | %%s\n", maxEntityWidth, maxSchemaWidth)
	output.WriteString(fmt.Sprintf(headerFormat, "Entity", "Schema", "Status"))
	output.WriteString(fmt.Sprintf("%s-|-%s-|-%s\n",
		strings.Repeat("-", maxEntityWidth),
		strings.Repeat("-", maxSchemaWidth),
		strings.Repeat("-", 10)))

	// Write each entity's schemas
	for _, entityName := range sortedEntities {
		comparisonResults := results[entityName]

		// Check if ANY schema in this entity has mismatches
		entityHasMismatches := false
		for _, result := range comparisonResults {
			if len(result.Mismatches) > 0 {
				entityHasMismatches = true
				break
			}
		}

		// Write each schema
		for idx, result := range comparisonResults {
			mismatchCount := len(result.Mismatches)

			// Display entity name only on first row, then blank
			var displayEntity string
			if idx == 0 {
				displayEntity = entityName
				if len(entityName) > maxEntityWidth {
					displayEntity = entityName[:maxEntityWidth-3] + "..."
				}
			} else {
				displayEntity = "" // Blank for subsequent rows
			}

			displaySchema := result.SchemaName
			if len(result.SchemaName) > maxSchemaWidth {
				displaySchema = result.SchemaName[:maxSchemaWidth-3] + "..."
			}

			// Format status
			var status string
			if mismatchCount == 0 {
				status = "✓"
			} else {
				status = fmt.Sprintf("✗ %d", mismatchCount)
			}

			// Color the entity name based on overall entity status
			// Color the schema/status based on individual schema status
			if idx == 0 {
				// First row: color entity name based on overall entity status
				entityFormatted := fmt.Sprintf("%-*s", maxEntityWidth, displayEntity)
				if entityHasMismatches {
					output.WriteString(redLine(entityFormatted))
				} else {
					output.WriteString(greenLine(entityFormatted))
				}
			} else {
				// Subsequent rows: blank entity column
				output.WriteString(fmt.Sprintf("%-*s", maxEntityWidth, displayEntity))
			}

			// Color schema and status based on individual schema status
			schemaStatusFormatted := fmt.Sprintf("%-*s | %s", maxSchemaWidth, displaySchema, status)
			output.WriteString(" | ")
			if mismatchCount == 0 {
				output.WriteString(greenLine(schemaStatusFormatted))
			} else {
				output.WriteString(redLine(schemaStatusFormatted))
			}
			output.WriteString("\n")
		}
	}

	return output.String()
}

// formatDetailedMismatches generates detailed mismatch information with Expected vs Received format
func formatDetailedMismatches(results map[string][]ComparisonResult) string {
	var output strings.Builder

	output.WriteString(boldText("=== DETAILED MISMATCHES ===\n\n"))

	sortedEntities := sortedEntityKeys(results)
	for _, entityName := range sortedEntities {
		comparisonResults := results[entityName]

		// Only write entity header if there are any mismatches
		hasAnyMismatches := false
		var sourceSchemaPath string
		var sourceSchemaLine int

		for _, result := range comparisonResults {
			if len(result.Mismatches) > 0 {
				hasAnyMismatches = true
				// Get source schema info from first mismatch
				if sourceSchemaPath == "" && len(result.Mismatches) > 0 {
					sourceSchemaPath = result.Mismatches[0].SourceSchema
					if result.Mismatches[0].SourceAttr != nil {
						sourceSchemaLine = result.Mismatches[0].SourceAttr.StartingLineNumber
					}
				}
				break
			}
		}

		if !hasAnyMismatches {
			continue
		}

		// Write entity and source schema location
		output.WriteString(fmt.Sprintf("%s: %s\n", boldText("Entity"), entityName))
		if sourceSchemaPath != "" {
			output.WriteString(fmt.Sprintf("  %s\n\n", dimText(fmt.Sprintf("Source schema: %s (line %d)",
				formatFilePath(sourceSchemaPath), sourceSchemaLine))))
		}

		// Write each schema's mismatches
		for _, result := range comparisonResults {
			mismatchCount := len(result.Mismatches)

			if mismatchCount == 0 {
				continue // Skip schemas with no mismatches
			}

			// Write schema header
			output.WriteString(fmt.Sprintf("  %s: %s", boldText("Schema"), result.SchemaName))
			// Add location using schema's actual starting line
			output.WriteString(fmt.Sprintf(" %s", dimText(fmt.Sprintf("(%s, line %d)",
				formatFilePath(result.SchemaFilePath),
				result.SchemaStartingLine))))
			output.WriteString("\n")
			output.WriteString(fmt.Sprintf("    %s\n\n", redLine(fmt.Sprintf("✗ %d mismatch(es) found:", mismatchCount))))

			output.WriteString(formatMismatches(result.Mismatches))
			output.WriteString("\n") // Add spacing between schemas
		}
	}

	return output.String()
}

// formatMismatches generates formatted mismatches in Expected vs Received format
func formatMismatches(mismatches []Mismatch) string {
	var output strings.Builder

	// Sort mismatches by Reason then by attribute name
	sortedMismatches := make([]Mismatch, len(mismatches))
	copy(sortedMismatches, mismatches)

	sort.Slice(sortedMismatches, func(i, j int) bool {
		if sortedMismatches[i].Reason != sortedMismatches[j].Reason {
			return sortedMismatches[i].Reason < sortedMismatches[j].Reason
		}
		return sortedMismatches[i].Attr.Name < sortedMismatches[j].Attr.Name
	})

	// Write each mismatch
	for idx, mismatch := range sortedMismatches {
		output.WriteString(fmt.Sprintf("      %s %s\n",
			redLine("%d.", idx+1),
			boldText(fmt.Sprintf("Attribute: '%s'", mismatch.Attr.Name))))

		// Show location
		output.WriteString(fmt.Sprintf("         %s %s:%d\n",
			dimText("Location:"),
			formatFilePath(mismatch.ComparedSchema),
			mismatch.Attr.StartingLineNumber))

		output.WriteString("\n") // spacing before details

		// Write mismatch details based on type
		output.WriteString(formatMismatchDetails(mismatch))

		// Add spacing between mismatches
		if idx < len(sortedMismatches)-1 {
			output.WriteString("\n")
		}
	}

	return output.String()
}

// formatMismatchDetails generates the Expected vs Received information for a single mismatch
func formatMismatchDetails(mismatch Mismatch) string {
	var output strings.Builder

	switch mismatch.Reason {
	case MismatchMissing:
		// Attribute is missing from compared schema
		output.WriteString(fmt.Sprintf("         %s\n", redLine("Missing (required in source)")))
		output.WriteString("\n")

		if mismatch.SourceAttr != nil && mismatch.SourceAttr.RawText != "" {
			output.WriteString(fmt.Sprintf("         %s  %s\n",
				boldText("Expected:"),
				mismatch.SourceAttr.RawText))
		} else if len(mismatch.CorrectValue) > 0 {
			output.WriteString(fmt.Sprintf("         %s  %s\n",
				boldText("Expected:"),
				joinParsedTypes(mismatch.CorrectValue, ", ")))
		}
		output.WriteString(fmt.Sprintf("         %s  %s\n",
			boldText("Received:"),
			redLine("(not present)")))

	case MismatchExtra:
		// Attribute exists in compared schema but not in source
		output.WriteString(fmt.Sprintf("         %s\n", redLine("Extra (not in source)")))
		output.WriteString("\n")

		output.WriteString(fmt.Sprintf("         %s  %s\n",
			boldText("Expected:"),
			"(not present)"))
		if mismatch.Attr.RawText != "" {
			output.WriteString(fmt.Sprintf("         %s  %s\n",
				boldText("Received:"),
				redLine(mismatch.Attr.RawText)))
		} else {
			output.WriteString(fmt.Sprintf("         %s  %s\n",
				boldText("Received:"),
				redLine(fmt.Sprintf("%s: %s", mismatch.Attr.Name, joinParsedTypes(mismatch.Attr.Types, " | ")))))
		}

	case MismatchIncorrect:
		// Attribute has wrong type
		output.WriteString(fmt.Sprintf("         %s\n", redLine("Incorrect type")))
		output.WriteString("\n")

		// Show expected from source
		if mismatch.SourceAttr != nil && mismatch.SourceAttr.RawText != "" {
			output.WriteString(fmt.Sprintf("         %s  %s\n",
				boldText("Expected:"),
				mismatch.SourceAttr.RawText))
		} else if len(mismatch.CorrectValue) > 0 {
			output.WriteString(fmt.Sprintf("         %s  %s: %s\n",
				boldText("Expected:"),
				mismatch.Attr.Name,
				joinParsedTypes(mismatch.CorrectValue, " | ")))
		}

		// Show received (actual incorrect value)
		if mismatch.Attr.RawText != "" {
			output.WriteString(fmt.Sprintf("         %s  %s\n",
				boldText("Received:"),
				redLine(mismatch.Attr.RawText)))
		} else {
			output.WriteString(fmt.Sprintf("         %s  %s\n",
				boldText("Received:"),
				redLine(joinParsedTypes(mismatch.Attr.Types, " | "))))
		}
	}

	return output.String()
}

func joinParsedTypes(types []core.ParsedType, sep string) string {
	return strings.Join(core.ParsedTypesToStrings(types), sep)
}

// formatFilePath formats file path to be more readable
func formatFilePath(path string) string {
	if path == "" {
		return "unknown"
	}
	// Just return the base name for cleaner output
	return filepath.Base(path)
}
