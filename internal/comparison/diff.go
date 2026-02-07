package comparison

import (
	"fmt"
	"sort"
	"strings"

	"github.com/fatih/color"
)

// Color functions for terminal output
var (
	greenCheck = color.New(color.FgGreen).SprintFunc()
	redCross   = color.New(color.FgRed).SprintFunc()
	yellowWarn = color.New(color.FgYellow).SprintFunc()
	boldText   = color.New(color.Bold).SprintFunc()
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

// formatSchemaStatus formats a schema name with its status (green checkmark or red cross with count)
func formatSchemaStatus(schemaName string, mismatchCount int) string {
	if mismatchCount == 0 {
		return fmt.Sprintf("%s %s", schemaName, greenCheck("✓"))
	}
	return fmt.Sprintf("%s %s", schemaName, redCross(fmt.Sprintf("✗ %d", mismatchCount)))
}

// printSummary prints a two-column table showing entities and their schema statuses
func printSummary(results map[string][]ComparisonResult) {
	// Calculate max entity name width for alignment
	maxEntityWidth := len("Entity Name")
	sortedEntities := sortedEntityKeys(results)
	for _, entityName := range sortedEntities {
		if len(entityName) > maxEntityWidth {
			maxEntityWidth = len(entityName)
		}
	}

	// Limit max width to 50 characters
	if maxEntityWidth > 50 {
		maxEntityWidth = 50
	}

	// Print header
	fmt.Println(boldText("\n=== SUMMARY ==="))
	fmt.Printf("%-*s | %s\n", maxEntityWidth, "Entity Name", "Schemas Compared")
	fmt.Printf("%s-|-%s\n", strings.Repeat("-", maxEntityWidth), strings.Repeat("-", 50))

	// Print each entity with its schema statuses
	for _, entityName := range sortedEntities {
		comparisonResults := results[entityName]
		schemaStatuses := make([]string, 0, len(comparisonResults))

		for _, result := range comparisonResults {
			mismatchCount := len(result.Mismatches)
			schemaStatuses = append(schemaStatuses, formatSchemaStatus(result.SchemaName, mismatchCount))
		}

		// Truncate entity name if too long
		displayEntityName := entityName
		if len(entityName) > maxEntityWidth {
			displayEntityName = entityName[:maxEntityWidth-3] + "..."
		}

		fmt.Printf("%-*s | %s\n", maxEntityWidth, displayEntityName, strings.Join(schemaStatuses, " "))
	}
}

// printDetailedMismatches prints detailed information about each mismatch
func printDetailedMismatches(results map[string][]ComparisonResult) {
	fmt.Println(boldText("=== DETAILED MISMATCHES ===\n"))

	sortedEntities := sortedEntityKeys(results)
	for _, entityName := range sortedEntities {
		comparisonResults := results[entityName]
		fmt.Printf("%s: %s\n", boldText("Entity"), entityName)

		for _, result := range comparisonResults {
			mismatchCount := len(result.Mismatches)

			// Print schema name with status
			fmt.Printf("  %s: %s\n", boldText("Schema"), result.SchemaName)

			if mismatchCount == 0 {
				fmt.Printf("    %s\n\n", greenCheck("✓ No mismatches"))
			} else {
				fmt.Printf("    %s\n", redCross(fmt.Sprintf("✗ Mismatches found (%d):", mismatchCount)))
				printMismatches(result.Mismatches)
				fmt.Println() // Add spacing between schemas
			}
		}
	}
}

// printMismatches prints a sorted list of mismatches with detailed information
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
		fmt.Printf("      %d. %s: %s\n", idx+1, boldText("Attribute"), mismatch.Attr.Name)

		// Color-code the reason based on type
		reasonText := ""
		switch mismatch.Reason {
		case MismatchMissing:
			reasonText = redCross(fmt.Sprintf("%s (required in source)", mismatch.Reason.String()))
		case MismatchExtra:
			reasonText = yellowWarn(fmt.Sprintf("%s (not in source)", mismatch.Reason.String()))
		case MismatchIncorrect:
			reasonText = redCross(fmt.Sprintf("%s type", mismatch.Reason.String()))
		default:
			reasonText = mismatch.Reason.String()
		}

		fmt.Printf("         %s: %s\n", boldText("Reason"), reasonText)

		// Print expected/correct values (skip for Extra mismatches)
		if mismatch.Reason != MismatchExtra && len(mismatch.CorrectValue) > 0 {
			expectedValue := strings.Join(mismatch.CorrectValue, ", ")
			fmt.Printf("         %s: %s\n", boldText("Expected"), expectedValue)
		}

		// Print line number if available
		if mismatch.Attr.StartingLineNumber > 0 {
			fmt.Printf("         %s: %d\n", boldText("Line"), mismatch.Attr.StartingLineNumber)
		}

		// Add spacing between mismatches
		if idx < len(sortedMismatches)-1 {
			fmt.Println()
		}
	}
}
