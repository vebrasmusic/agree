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

type dtoExtractor func(req extraction.ParseRequest, langs []extraction.Language) (*core.Dto, error)

func buildCheckOutput(
	rootPath string,
	languages []string,
	pythonGlob string,
	typeScriptGlob string,
	excludeDirs []string,
	verbose bool,
	extract dtoExtractor,
) (string, error) {
	parsedLangs, err := parseLanguages(languages)
	if err != nil {
		return "", err
	}

	req := extraction.ParseRequest{
		RootPath:    rootPath,
		ExcludeDirs: excludeDirs,
		Globs: map[extraction.Language]string{
			extraction.LanguagePython:     pythonGlob,
			extraction.LanguageTypeScript: typeScriptGlob,
		},
	}

	dto, err := extract(req, parsedLangs)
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

func parseLanguages(raw []string) ([]extraction.Language, error) {
	if len(raw) == 0 {
		return []extraction.Language{extraction.LanguagePython}, nil
	}

	langs := make([]extraction.Language, 0, len(raw))
	seen := map[extraction.Language]struct{}{}
	for _, item := range raw {
		candidate := extraction.Language(strings.ToLower(strings.TrimSpace(item)))
		if candidate == "" {
			continue
		}
		switch candidate {
		case extraction.LanguagePython, extraction.LanguageTypeScript:
			if _, ok := seen[candidate]; ok {
				continue
			}
			seen[candidate] = struct{}{}
			langs = append(langs, candidate)
		default:
			return nil, fmt.Errorf("unsupported language %q", item)
		}
	}
	if len(langs) == 0 {
		return []extraction.Language{extraction.LanguagePython}, nil
	}

	return langs, nil
}

// checkCmd represents the check command
var checkCmd = &cobra.Command{
	Use:   "check",
	Short: "",
	Long:  ``,
	RunE: func(cmd *cobra.Command, args []string) error {
		pythonGlob := viper.GetString("python_glob")
		typeScriptGlob := viper.GetString("typescript_glob")
		excludeDirs := viper.GetStringSlice("exclude_dirs")
		alwaysVerbose := viper.GetBool("always_verbose")
		languages := viper.GetStringSlice("languages")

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
			languages,
			pythonGlob,
			typeScriptGlob,
			excludeDirs,
			alwaysVerbose,
			extraction.ExtractWithParsers,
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
