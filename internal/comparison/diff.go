package comparison

import (
	"fmt"
	"path/filepath"
	"sort"
	"strings"

	"github.com/fatih/color"
)

// Color functions for terminal output
var (
	greenLine = color.New(color.FgGreen).SprintfFunc()
	redLine   = color.New(color.FgRed).SprintfFunc()
	boldText  = color.New(color.Bold).SprintFunc()
	cyanText  = color.New(color.FgCyan).SprintFunc()
	dimText   = color.New(color.Faint).SprintFunc()
)

// CalculateDiff prints a comparison report of schema mismatches.
// In summary mode (verbose=false), it shows a table of entities and their schema statuses.
// In verbose mode (verbose=true), it additionally shows detailed mismatch information.
// Results are printed directly to stdout using color formatting.
func CalculateDiff(results map[string][]ComparisonResult, verbose bool) error {
	if len(results) == 0 {
		fmt.Println("No comparisons to display")
		return nil
	}

	// Print summary (always shown)
	printSummary(results)

	// Print detailed mismatches if verbose flag is set
	if verbose {
		fmt.Println() // Add spacing
		printDetailedMismatches(results)
	}

	return nil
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

// printSummary prints a three-column table: Entity | Schema | Status
// Each schema gets its own row, colored red if mismatches, green if perfect
func printSummary(results map[string][]ComparisonResult) {
	fmt.Println(boldText("\n=== SUMMARY ==="))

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

	// Print header
	headerFormat := fmt.Sprintf("%%-%ds | %%-%ds | %%s\n", maxEntityWidth, maxSchemaWidth)
	fmt.Printf(headerFormat, "Entity", "Schema", "Status")
	fmt.Printf("%s-|-%s-|-%s\n",
		strings.Repeat("-", maxEntityWidth),
		strings.Repeat("-", maxSchemaWidth),
		strings.Repeat("-", 10))

	// Print each entity's schemas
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

		// Print each schema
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
					fmt.Print(redLine(entityFormatted))
				} else {
					fmt.Print(greenLine(entityFormatted))
				}
			} else {
				// Subsequent rows: blank entity column
				fmt.Printf("%-*s", maxEntityWidth, displayEntity)
			}

			// Color schema and status based on individual schema status
			schemaStatusFormatted := fmt.Sprintf("%-*s | %s", maxSchemaWidth, displaySchema, status)
			fmt.Print(" | ")
			if mismatchCount == 0 {
				fmt.Println(greenLine(schemaStatusFormatted))
			} else {
				fmt.Println(redLine(schemaStatusFormatted))
			}
		}
	}
}

// printDetailedMismatches prints detailed mismatch information with Expected vs Received format
func printDetailedMismatches(results map[string][]ComparisonResult) {
	fmt.Println(boldText("=== DETAILED MISMATCHES ===\n"))

	sortedEntities := sortedEntityKeys(results)
	for _, entityName := range sortedEntities {
		comparisonResults := results[entityName]

		// Only print entity header if there are any mismatches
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

		// Print entity and source schema location
		fmt.Printf("%s: %s\n", boldText("Entity"), entityName)
		if sourceSchemaPath != "" {
			// Try to extract schema name from the first schema in entity
			// For now, just show the source location
			fmt.Printf("  %s\n\n", dimText(fmt.Sprintf("Source schema: %s (line %d)",
				formatFilePath(sourceSchemaPath), sourceSchemaLine)))
		}

		// Print each schema's mismatches
		for _, result := range comparisonResults {
			mismatchCount := len(result.Mismatches)

			if mismatchCount == 0 {
				continue // Skip schemas with no mismatches
			}

			// Print schema header
			fmt.Printf("  %s: %s", boldText("Schema"), result.SchemaName)
			// Add location using schema's actual starting line
			fmt.Printf(" %s", dimText(fmt.Sprintf("(%s, line %d)",
				formatFilePath(result.SchemaFilePath),
				result.SchemaStartingLine)))
			fmt.Println()
			fmt.Printf("    %s\n\n", redLine("✗ %d mismatch(es) found:", mismatchCount))

			printMismatches(result.Mismatches)
			fmt.Println() // Add spacing between schemas
		}
	}
}

// printMismatches prints mismatches in Expected vs Received format
func printMismatches(mismatches []Mismatch) {
	// Sort mismatches by Reason then by attribute name
	sortedMismatches := make([]Mismatch, len(mismatches))
	copy(sortedMismatches, mismatches)

	sort.Slice(sortedMismatches, func(i, j int) bool {
		if sortedMismatches[i].Reason != sortedMismatches[j].Reason {
			return sortedMismatches[i].Reason < sortedMismatches[j].Reason
		}
		return sortedMismatches[i].Attr.Name < sortedMismatches[j].Attr.Name
	})

	// Print each mismatch
	for idx, mismatch := range sortedMismatches {
		fmt.Printf("      %s %s\n",
			redLine("%d.", idx+1),
			boldText(fmt.Sprintf("Attribute: '%s'", mismatch.Attr.Name)))

		// Show location
		fmt.Printf("         %s %s:%d\n",
			dimText("Location:"),
			formatFilePath(mismatch.ComparedSchema),
			mismatch.Attr.StartingLineNumber)

		fmt.Println() // spacing before details

		// Print mismatch details based on type
		printMismatchDetails(mismatch)

		// Add spacing between mismatches
		if idx < len(sortedMismatches)-1 {
			fmt.Println()
		}
	}
}

// printMismatchDetails prints the Expected vs Received information
func printMismatchDetails(mismatch Mismatch) {
	switch mismatch.Reason {
	case MismatchMissing:
		// Attribute is missing from compared schema
		fmt.Printf("         %s\n", redLine("Missing (required in source)"))
		fmt.Println()

		if mismatch.SourceAttr != nil && mismatch.SourceAttr.RawText != "" {
			fmt.Printf("         %s  %s\n",
				boldText("Expected:"),
				mismatch.SourceAttr.RawText)
		} else if len(mismatch.CorrectValue) > 0 {
			fmt.Printf("         %s  %s\n",
				boldText("Expected:"),
				strings.Join(mismatch.CorrectValue, ", "))
		}
		fmt.Printf("         %s  %s\n",
			boldText("Received:"),
			redLine("(not present)"))

	case MismatchExtra:
		// Attribute exists in compared schema but not in source
		fmt.Printf("         %s\n", redLine("Extra (not in source)"))
		fmt.Println()

		fmt.Printf("         %s  %s\n",
			boldText("Expected:"),
			"(not present)")
		if mismatch.Attr.RawText != "" {
			fmt.Printf("         %s  %s\n",
				boldText("Received:"),
				redLine(mismatch.Attr.RawText))
		} else {
			fmt.Printf("         %s  %s\n",
				boldText("Received:"),
				redLine(fmt.Sprintf("%s: %s", mismatch.Attr.Name, strings.Join(mismatch.Attr.Types, " | "))))
		}

	case MismatchIncorrect:
		// Attribute has wrong type
		fmt.Printf("         %s\n", redLine("Incorrect type"))
		fmt.Println()

		// Show expected from source
		if mismatch.SourceAttr != nil && mismatch.SourceAttr.RawText != "" {
			fmt.Printf("         %s  %s\n",
				boldText("Expected:"),
				mismatch.SourceAttr.RawText)
		} else if len(mismatch.CorrectValue) > 0 {
			fmt.Printf("         %s  %s: %s\n",
				boldText("Expected:"),
				mismatch.Attr.Name,
				strings.Join(mismatch.CorrectValue, " | "))
		}

		// Show received (actual incorrect value)
		if mismatch.Attr.RawText != "" {
			fmt.Printf("         %s  %s\n",
				boldText("Received:"),
				redLine(mismatch.Attr.RawText))
		} else {
			fmt.Printf("         %s  %s\n",
				boldText("Received:"),
				redLine(strings.Join(mismatch.Attr.Types, " | ")))
		}
	}
}

// formatFilePath formats file path to be more readable
func formatFilePath(path string) string {
	if path == "" {
		return "unknown"
	}
	// Just return the base name for cleaner output
	return filepath.Base(path)
}
