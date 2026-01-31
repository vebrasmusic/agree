/*
Copyright © 2026 NAME HERE <EMAIL ADDRESS>
*/
package cmd

import (
	"fmt"
	"time"

	"github.com/spf13/cobra"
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

		extraction.ExtractPythonEntities("../parsers/python/agree/examples")
	},
}

func init() {
	rootCmd.AddCommand(checkCmd)
}
