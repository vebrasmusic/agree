/*
Copyright © 2026 NAME HERE <EMAIL ADDRESS>
*/
package cmd

import (
	"fmt"
	"os"
	"time"

	"github.com/spf13/cobra"
	"github.com/spf13/viper"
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

		globPattern := viper.GetString("glob")
		excludeDirs := viper.GetStringSlice("exclude_dirs")
		alwaysVerbose := viper.GetBool("always_verbose")

		verboseFlag, _ := cmd.Flags().GetBool("verbose")
		if cmd.Flags().Changed("verbose") {
			alwaysVerbose = verboseFlag
		}

		rootPath := viper.GetString("root")
		if rootPath == "" {
			var err error
			rootPath, err = os.Getwd()
			if err != nil {
				panic(err)
			}
		}

		dto, err := extraction.ExtractPythonEntities(rootPath, globPattern, excludeDirs)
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

		diffOutput, err := comparison.CalculateDiff(comparisons, alwaysVerbose)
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
