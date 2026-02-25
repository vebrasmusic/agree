package extraction

import (
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestTypeScriptParserSource_NoJavaScriptFiles(t *testing.T) {
	spec := typeScriptParserSpec()
	workDir, err := resolveParserWorkDir(spec.ParserRelPath)
	if err != nil {
		t.Fatalf("resolve typescript parser dir: %v", err)
	}

	mainTS := filepath.Join(workDir, "main.ts")
	if _, err := os.Stat(mainTS); err != nil {
		t.Fatalf("expected %s to exist: %v", mainTS, err)
	}

	disallowedExts := map[string]struct{}{
		".js":  {},
		".mjs": {},
		".cjs": {},
		".jsx": {},
	}

	err = filepath.WalkDir(workDir, func(filePath string, d fs.DirEntry, walkErr error) error {
		if walkErr != nil {
			return walkErr
		}
		if d.IsDir() {
			return nil
		}

		ext := strings.ToLower(filepath.Ext(filePath))
		if _, blocked := disallowedExts[ext]; blocked {
			relPath, relErr := filepath.Rel(workDir, filePath)
			if relErr != nil {
				relPath = filePath
			}
			return fmt.Errorf("disallowed javascript-family file in parsers/typescript: %s", relPath)
		}

		return nil
	})
	if err != nil {
		t.Fatalf("typescript parser source guard failed: %v", err)
	}
}
