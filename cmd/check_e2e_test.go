package cmd

import (
	"testing"

	"github.com/fatih/color"
	"github.com/vebrasmusic/agree/internal/extraction"
	"github.com/vebrasmusic/agree/internal/testutil"
)

func TestCheckE2E_NonVerboseOutputContract(t *testing.T) {
	testutil.RequireDocker(t)

	prevNoColor := color.NoColor
	color.NoColor = true
	t.Cleanup(func() {
		color.NoColor = prevNoColor
	})

	tests := []struct {
		name       string
		buildRepo  func(t testing.TB) string
		languages  []string
		pythonGlob string
		tsGlob     string
		expected   string
	}{
		{
			name:       "python-all-correct",
			buildRepo:  testutil.MaterializePydanticRepo,
			languages:  []string{"python"},
			pythonGlob: "**/*.py",
			tsGlob:     "**/*.{ts,tsx}",
			expected: "\nAll schemas agree.\n\n" +
				"=== SUMMARY ===\n" +
				"Entity  | Schema         | Status\n" +
				"--------|----------------|-----------\n" +
				"payload | PayloadReplica | ✓\n" +
				"profile | ProfilePatch   | ✓\n",
		},
		{
			name:       "python-some-incorrect",
			buildRepo:  testutil.MaterializePydanticRepoWithMismatch,
			languages:  []string{"python"},
			pythonGlob: "**/*.py",
			tsGlob:     "**/*.{ts,tsx}",
			expected: "\nMismatches found in schemas.\n\n" +
				"=== SUMMARY ===\n" +
				"Entity  | Schema         | Status\n" +
				"--------|----------------|-----------\n" +
				"payload | PayloadReplica | ✓\n" +
				"profile | ProfilePatch   | ✗ 1\n",
		},
		{
			name:       "typescript-all-correct",
			buildRepo:  testutil.MaterializeTypeScriptRepo,
			languages:  []string{"typescript"},
			pythonGlob: "**/*.py",
			tsGlob:     "**/*.{ts,tsx}",
			expected: "\nAll schemas agree.\n\n" +
				"=== SUMMARY ===\n" +
				"Entity  | Schema         | Status\n" +
				"--------|----------------|-----------\n" +
				"payload | PayloadReplica | ✓\n" +
				"profile | ProfilePatch   | ✓\n",
		},
		{
			name:       "typescript-some-incorrect",
			buildRepo:  testutil.MaterializeTypeScriptRepoWithMismatch,
			languages:  []string{"typescript"},
			pythonGlob: "**/*.py",
			tsGlob:     "**/*.{ts,tsx}",
			expected: "\nMismatches found in schemas.\n\n" +
				"=== SUMMARY ===\n" +
				"Entity  | Schema         | Status\n" +
				"--------|----------------|-----------\n" +
				"payload | PayloadReplica | ✓\n" +
				"profile | ProfilePatch   | ✗ 1\n",
		},
		{
			name:       "mixed-language-all-correct",
			buildRepo:  testutil.MaterializeMixedLanguageRepo,
			languages:  []string{"python", "typescript"},
			pythonGlob: "**/*.py",
			tsGlob:     "**/*.{ts,tsx}",
			expected: "\nAll schemas agree.\n\n" +
				"=== SUMMARY ===\n" +
				"Entity | Schema       | Status\n" +
				"-------|--------------|-----------\n" +
				"event  | EventReplica | ✓\n",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			repoRoot := tt.buildRepo(t)

			output, err := buildCheckOutput(
				repoRoot,
				tt.languages,
				tt.pythonGlob,
				tt.tsGlob,
				nil,
				false, // non-verbose mode
				extraction.ExtractWithParsers,
			)
			if err != nil {
				t.Fatalf("build check output: %v", err)
			}

			if output != tt.expected {
				t.Fatalf("unexpected CLI check output:\n--- got ---\n%s\n--- expected ---\n%s", output, tt.expected)
			}
		})
	}
}
