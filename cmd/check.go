/*
Copyright © 2026 NAME HERE <EMAIL ADDRESS>
*/
package cmd

import (
	"fmt"

	"github.com/spf13/cobra"
	"github.com/vebrasmusic/agree/internal/extraction"
)

// checkCmd represents the check command
var checkCmd = &cobra.Command{
	Use:   "check",
	Short: "",
	Long:  ``,
	Run: func(cmd *cobra.Command, args []string) {
		fmt.Println("check called")
		extraction.ExtractPythonEntities("../parsers/python/agree/examples")
	},
}

func init() {
	rootCmd.AddCommand(checkCmd)
}
