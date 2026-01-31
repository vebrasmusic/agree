package extraction

import (
	"encoding/json"
	"errors"
	"fmt"
	"os/exec"
	"path/filepath"

	"github.com/vebrasmusic/agree/internal/core"
)

func ExtractPythonEntities(filePath string) (*core.AgreeMultiMap, error) {
	workDir := filepath.Clean("parsers/python")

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

	run := exec.Command("docker", "run", "--rm", "agree-python-parser")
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

	fmt.Println("Got data")
	var multiMap core.AgreeMultiMap
	err = json.Unmarshal(runOut, &multiMap)
	if err != nil {
		panic(err)
	}

	prettyJSON, _ := json.MarshalIndent(multiMap, "", "  ")
	fmt.Println(string(prettyJSON))

	return &multiMap, nil
}
