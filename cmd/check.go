/*
Copyright © 2026 NAME HERE <EMAIL ADDRESS>
*/
package cmd

import (
	"encoding/json"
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

		prettyJSON, _ := json.MarshalIndent(comparisons, "", "  ")
		fmt.Println(string(prettyJSON))
	},
}

func init() {
	rootCmd.AddCommand(checkCmd)
}
