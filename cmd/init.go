package cmd

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"

	"github.com/spf13/cobra"
	"github.com/spf13/viper"
)

var initCmd = &cobra.Command{
	Use:   "init",
	Short: "Create an agree.toml with default settings",
	RunE: func(cmd *cobra.Command, args []string) error {
		rootPath := strings.TrimSpace(viper.GetString("root"))
		if rootPath == "" {
			var err error
			rootPath, err = os.Getwd()
			if err != nil {
				return err
			}
		}

		configPath := filepath.Join(rootPath, "agree.toml")
		if _, err := os.Stat(configPath); err == nil {
			return fmt.Errorf("agree.toml already exists at %s", configPath)
		} else if !os.IsNotExist(err) {
			return err
		}

		content := strings.Join([]string{
			"languages = [\"python\"]",
			"python_glob = \"**/*.py\"",
			"typescript_glob = \"**/*.{ts,tsx}\"",
			"exclude_dirs = [",
			"  \"node_modules\",",
			"  \"dist\",",
			"  \"build\",",
			"  \".git\",",
			"  \".venv\",",
			"  \"venv\",",
			"  \"__pycache__\"",
			"]",
			"always_verbose = false",
			"",
		}, "\n")

		if err := os.WriteFile(configPath, []byte(content), 0o644); err != nil {
			return err
		}

		fmt.Printf("Created %s\n", configPath)
		return nil
	},
}

func init() {
	rootCmd.AddCommand(initCmd)
}
