/*
Copyright © 2026 NAME HERE <EMAIL ADDRESS>
*/
package cmd

import (
	"os"

	"github.com/spf13/cobra"
	"github.com/spf13/viper"
)

// rootCmd represents the base command when called without any subcommands
var rootCmd = &cobra.Command{
	Use:   "agree",
	Short: "",
	Long:  ``,
}

// Execute adds all child commands to the root command and sets flags appropriately.
// This is called by main.main(). It only needs to happen once to the rootCmd.
func Execute() {
	err := rootCmd.Execute()
	if err != nil {
		os.Exit(1)
	}
}

func init() {
	cobra.OnInitialize(initConfig)

	rootCmd.PersistentFlags().String("root", ".", "Root directory for repo under test")
	rootCmd.PersistentFlags().String("glob", "**/*.py", "Glob pattern for files to check")
	rootCmd.PersistentFlags().StringSlice("exclude-dirs", nil, "Directories to exclude (no-op for now)")
	rootCmd.PersistentFlags().Bool("always-verbose", false, "Default to verbose output unless overridden by -v")

	_ = viper.BindPFlag("root", rootCmd.PersistentFlags().Lookup("root"))
	_ = viper.BindPFlag("glob", rootCmd.PersistentFlags().Lookup("glob"))
	_ = viper.BindPFlag("exclude_dirs", rootCmd.PersistentFlags().Lookup("exclude-dirs"))
	_ = viper.BindPFlag("always_verbose", rootCmd.PersistentFlags().Lookup("always-verbose"))
}
