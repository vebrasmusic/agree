/*
Copyright © 2026 NAME HERE <EMAIL ADDRESS>
*/
package cmd

import (
	"fmt"
	"os"
	"strings"

	"github.com/spf13/cobra"
	"github.com/spf13/viper"
	"github.com/vebrasmusic/agree/internal/comparison"
	"github.com/vebrasmusic/agree/internal/core"
	"github.com/vebrasmusic/agree/internal/extraction"
)

type entityExtractor func(rootPath, globPattern string, excludeDirs []string) (*core.Dto, error)

func buildCheckOutput(
	rootPath string,
	globPattern string,
	excludeDirs []string,
	verbose bool,
	extract entityExtractor,
) (string, error) {
	dto, err := extract(rootPath, globPattern, excludeDirs)
	if err != nil {
		return "", err
	}

	entities, err := comparison.ConsolidateMaps(dto)
	if err != nil {
		return "", err
	}

	comparisons, err := comparison.CompareEntities(entities)
	if err != nil {
		return "", err
	}

	diffOutput, err := comparison.CalculateDiff(comparisons, verbose)
	if err != nil {
		return "", err
	}

	var output strings.Builder
	output.WriteString(diffOutput.StatusMessage)
	output.WriteString(diffOutput.Summary)
	if diffOutput.Details != "" {
		output.WriteString(diffOutput.Details)
	}

	return output.String(), nil
}

// checkCmd represents the check command
var checkCmd = &cobra.Command{
	Use:   "check",
	Short: "",
	Long:  ``,
	RunE: func(cmd *cobra.Command, args []string) error {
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
				return err
			}
		}

		output, err := buildCheckOutput(
			rootPath,
			globPattern,
			excludeDirs,
			alwaysVerbose,
			extraction.ExtractPythonEntities,
		)
		if err != nil {
			return err
		}

		fmt.Print(output)
		return nil
	},
}

func init() {
	rootCmd.AddCommand(checkCmd)
	checkCmd.Flags().BoolP("verbose", "v", false, "Show detailed mismatch information")
}
