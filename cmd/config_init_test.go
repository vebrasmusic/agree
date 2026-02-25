package cmd

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/spf13/viper"
)

func TestInitConfig_DefaultsIncludeLanguageKeys(t *testing.T) {
	root := t.TempDir()

	configFileErr = nil
	configFileUsed = ""
	viper.Set("root", root)
	viper.Set("languages", nil)
	defer func() {
		viper.Set("root", "")
	}()

	initConfig()

	langs := viper.GetStringSlice("languages")
	if len(langs) != 1 || langs[0] != "python" {
		t.Fatalf("unexpected default languages: got=%v want=[python]", langs)
	}
	if viper.GetString("python_glob") != "**/*.py" {
		t.Fatalf("unexpected python_glob default: got=%q", viper.GetString("python_glob"))
	}
	if viper.GetString("typescript_glob") != "**/*.{ts,tsx}" {
		t.Fatalf("unexpected typescript_glob default: got=%q", viper.GetString("typescript_glob"))
	}
}

func TestInitCommand_WritesMultiLanguageDefaults(t *testing.T) {
	root := t.TempDir()
	viper.Set("root", root)
	defer func() {
		viper.Set("root", "")
	}()

	if err := initCmd.RunE(initCmd, nil); err != nil {
		t.Fatalf("run init command: %v", err)
	}

	configPath := filepath.Join(root, "agree.toml")
	blob, err := os.ReadFile(configPath)
	if err != nil {
		t.Fatalf("read config file: %v", err)
	}

	text := string(blob)
	expectedSnippets := []string{
		"languages = [\"python\"]",
		"python_glob = \"**/*.py\"",
		"typescript_glob = \"**/*.{ts,tsx}\"",
		"exclude_dirs = [",
		"always_verbose = false",
	}
	for _, snippet := range expectedSnippets {
		if !strings.Contains(text, snippet) {
			t.Fatalf("expected config file to contain %q, got:\n%s", snippet, text)
		}
	}
}
