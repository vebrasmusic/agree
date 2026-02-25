/*
Copyright © 2026 NAME HERE <EMAIL ADDRESS>
*/
package cmd

import (
	"fmt"
	"os"

	"github.com/spf13/cobra"
	"github.com/spf13/viper"
)

// rootCmd represents the base command when called without any subcommands
var rootCmd = &cobra.Command{
	Use:   "agree",
	Short: "",
	Long:  ``,
	PersistentPreRunE: func(cmd *cobra.Command, args []string) error {
		if cmd.Name() == "init" {
			return nil
		}
		if configFileErr != nil {
			return configFileErr
		}
		if configFileUsed != "" {
			return nil
		}

		flagNames := []string{
			"root",
			"languages",
			"python-glob",
			"typescript-glob",
			"exclude-dirs",
			"always-verbose",
		}
		for _, name := range flagNames {
			if cmd.Flags().Changed(name) {
				return nil
			}
		}

		return fmt.Errorf("no agree.toml found and no config flags provided; run `agree init` or pass flags")
	},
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
	rootCmd.PersistentFlags().StringSlice("languages", []string{"python"}, "Languages to parse (python, typescript)")
	rootCmd.PersistentFlags().String("python-glob", "**/*.py", "Glob pattern for Python files")
	rootCmd.PersistentFlags().String("typescript-glob", "**/*.{ts,tsx}", "Glob pattern for TypeScript files")
	rootCmd.PersistentFlags().StringSlice("exclude-dirs", nil, "Directories to exclude")
	rootCmd.PersistentFlags().Bool("always-verbose", false, "Default to verbose output unless overridden by -v")

	_ = viper.BindPFlag("root", rootCmd.PersistentFlags().Lookup("root"))
	_ = viper.BindPFlag("languages", rootCmd.PersistentFlags().Lookup("languages"))
	_ = viper.BindPFlag("python_glob", rootCmd.PersistentFlags().Lookup("python-glob"))
	_ = viper.BindPFlag("typescript_glob", rootCmd.PersistentFlags().Lookup("typescript-glob"))
	_ = viper.BindPFlag("exclude_dirs", rootCmd.PersistentFlags().Lookup("exclude-dirs"))
	_ = viper.BindPFlag("always_verbose", rootCmd.PersistentFlags().Lookup("always-verbose"))
}
