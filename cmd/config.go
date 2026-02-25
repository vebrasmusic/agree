package cmd

import (
	"errors"
	"path/filepath"
	"strings"

	"github.com/spf13/viper"
)

var (
	configFileUsed string
	configFileErr  error
)

func initConfig() {
	configFileUsed = ""
	configFileErr = nil

	viper.SetConfigName("agree")
	viper.SetConfigType("toml")
	rootPath := strings.TrimSpace(viper.GetString("root"))
	if rootPath == "" {
		rootPath = "."
	}
	if absRoot, err := filepath.Abs(rootPath); err == nil {
		rootPath = absRoot
	}
	viper.AddConfigPath(rootPath)

	viper.SetDefault("languages", []string{"python"})
	viper.SetDefault("python_glob", "**/*.py")
	viper.SetDefault("typescript_glob", "**/*.{ts,tsx}")
	viper.SetDefault("exclude_dirs", []string{})
	viper.SetDefault("always_verbose", false)

	if err := viper.ReadInConfig(); err != nil {
		var configNotFound viper.ConfigFileNotFoundError
		if errors.As(err, &configNotFound) {
			return
		}
		configFileErr = err
		return
	}

	configFileUsed = viper.ConfigFileUsed()

	if viper.InConfig("glob") && !viper.InConfig("python_glob") {
		viper.Set("python_glob", viper.GetString("glob"))
	}
}
