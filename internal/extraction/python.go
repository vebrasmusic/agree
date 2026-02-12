package extraction

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"

	"github.com/vebrasmusic/agree/internal/core"
)

func ExtractPythonEntities(rootPath, globPattern string, excludeDirs []string) (*core.Dto, error) {
	workDir, err := resolvePythonParserWorkDir()
	if err != nil {
		return nil, err
	}

	build := exec.Command("docker", "build", "-t", "agree-python-parser", ".")
	build.Dir = workDir

	buildOut, err := build.CombinedOutput()
	if err != nil {
		// CombinedOutput includes stderr, so you can see why it failed.
		var exitErr *exec.ExitError
		if errors.As(err, &exitErr) {
			fmt.Printf("docker build failed (exit %d)\n", exitErr.ExitCode())
		} else {
			fmt.Printf("docker build failed: %v\n", err)
		}
		fmt.Printf("output:\n%s\n", string(buildOut))
		return nil, err
	}

	absRoot, err := filepath.Abs(rootPath)
	if err != nil {
		return nil, err
	}

	if globPattern == "" {
		globPattern = "**/*.py"
	}

	volumeArg := fmt.Sprintf("%s:/work", absRoot)
	runArgs := []string{
		"run", "--rm",
		"-v", volumeArg,
		"agree-python-parser",
		"python", "/app/main.py",
		"/work",
		"--glob", globPattern,
	}
	for _, dir := range excludeDirs {
		dir = strings.TrimSpace(dir)
		if dir == "" {
			continue
		}
		runArgs = append(runArgs, "--exclude-dir", dir)
	}

	run := exec.Command("docker", runArgs...)
	runOut, err := run.CombinedOutput()
	if err != nil {
		var exitErr *exec.ExitError
		if errors.As(err, &exitErr) {
			fmt.Printf("docker run failed (exit %d)\n", exitErr.ExitCode())
		} else {
			fmt.Printf("docker run failed: %v\n", err)
		}
		fmt.Printf("output:\n%s\n", string(runOut))
		return nil, err
	}

	var dto core.Dto
	err = json.Unmarshal(runOut, &dto)
	if err != nil {
		return nil, err
	}
	core.NormalizeDtoTypes(&dto)

	return &dto, nil
}

func resolvePythonParserWorkDir() (string, error) {
	cwd, err := os.Getwd()
	if err != nil {
		return "", err
	}

	dir := cwd
	for {
		candidate := filepath.Join(dir, "parsers", "python")
		dockerfilePath := filepath.Join(candidate, "Dockerfile")
		if _, statErr := os.Stat(dockerfilePath); statErr == nil {
			return candidate, nil
		}

		parent := filepath.Dir(dir)
		if parent == dir {
			break
		}
		dir = parent
	}

	return "", fmt.Errorf("could not locate parsers/python from cwd %s", cwd)
}
