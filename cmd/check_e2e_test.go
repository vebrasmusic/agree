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
		name      string
		buildRepo func(t testing.TB) string
		expected  string
	}{
		{
			name:      "all-correct",
			buildRepo: testutil.MaterializePydanticRepo,
			expected: "\nAll schemas agree.\n\n" +
				"=== SUMMARY ===\n" +
				"Entity  | Schema         | Status\n" +
				"--------|----------------|-----------\n" +
				"payload | PayloadReplica | ✓\n" +
				"profile | ProfilePatch   | ✓\n",
		},
		{
			name:      "some-incorrect",
			buildRepo: testutil.MaterializePydanticRepoWithMismatch,
			expected: "\nMismatches found in schemas.\n\n" +
				"=== SUMMARY ===\n" +
				"Entity  | Schema         | Status\n" +
				"--------|----------------|-----------\n" +
				"payload | PayloadReplica | ✓\n" +
				"profile | ProfilePatch   | ✗ 1\n",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			repoRoot := tt.buildRepo(t)

			output, err := buildCheckOutput(
				repoRoot,
				"**/*.py",
				nil,
				false, // non-verbose mode
				extraction.ExtractPythonEntities,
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
