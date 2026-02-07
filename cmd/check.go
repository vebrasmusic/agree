/*
Copyright © 2026 NAME HERE <EMAIL ADDRESS>
*/
package cmd

import (
	"fmt"
	"time"

	"github.com/spf13/cobra"
	"github.com/vebrasmusic/agree/internal/comparison"
	"github.com/vebrasmusic/agree/internal/extraction"
)

// checkCmd represents the check command
var checkCmd = &cobra.Command{
	Use:   "check",
	Short: "",
	Long:  ``,
	Run: func(cmd *cobra.Command, args []string) {
		start := time.Now()
		defer func() {
			fmt.Printf("\nCommand completed in %v\n", time.Since(start))
		}()

		dto, err := extraction.ExtractPythonEntities("../parsers/python/agree/examples")
		if err != nil {
			panic(err)
		}

		entities, err := comparison.ConsolidateMaps(dto)
		if err != nil {
			panic(err)
		}

		comparisons, err := comparison.CompareEntities(entities)
		if err != nil {
			panic(err)
		}

		// Get verbose flag and generate diff output
		verboseFlag, _ := cmd.Flags().GetBool("verbose")
		diffOutput, err := comparison.CalculateDiff(comparisons, verboseFlag)
		if err != nil {
			panic(err)
		}

		// Print the diff output
		fmt.Print(diffOutput.StatusMessage)
		fmt.Print(diffOutput.Summary)
		if diffOutput.Details != "" {
			fmt.Print(diffOutput.Details)
		}
	},
}

func init() {
	rootCmd.AddCommand(checkCmd)
	checkCmd.Flags().BoolP("verbose", "v", false, "Show detailed mismatch information")
}
