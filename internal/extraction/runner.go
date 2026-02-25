package extraction

import (
	"encoding/json"
	"errors"
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"time"

	"github.com/vebrasmusic/agree/internal/core"
)

type Language string

const (
	LanguagePython     Language = "python"
	LanguageTypeScript Language = "typescript"
)

type ParseRequest struct {
	RootPath    string
	ExcludeDirs []string
	Globs       map[Language]string
}

type parserSpec struct {
	Language      Language
	DockerImage   string
	ParserRelPath string
	Entrypoint    []string
	DefaultGlob   string
}

func getParserSpec(lang Language) (parserSpec, bool) {
	switch lang {
	case LanguagePython:
		return pythonParserSpec(), true
	case LanguageTypeScript:
		return typeScriptParserSpec(), true
	default:
		return parserSpec{}, false
	}
}

func ExtractWithParsers(req ParseRequest, langs []Language) (*core.Dto, error) {
	if req.RootPath == "" {
		return nil, fmt.Errorf("root path is required")
	}
	if len(langs) == 0 {
		return nil, fmt.Errorf("at least one language is required")
	}

	absRoot, err := filepath.Abs(req.RootPath)
	if err != nil {
		return nil, err
	}

	out := &core.Dto{MultiMaps: []core.MultiMap{}}
	for _, lang := range langs {
		spec, ok := getParserSpec(lang)
		if !ok {
			return nil, fmt.Errorf("unsupported language %q", lang)
		}

		glob := req.Globs[lang]
		if strings.TrimSpace(glob) == "" {
			glob = spec.DefaultGlob
		}

		languageDTO, err := runParserSpec(spec, absRoot, glob, req.ExcludeDirs)
		if err != nil {
			return nil, fmt.Errorf("extract %s entities: %w", lang, err)
		}
		out.MultiMaps = append(out.MultiMaps, languageDTO.MultiMaps...)
	}

	core.NormalizeDtoTypes(out)
	return out, nil
}

func runParserSpec(spec parserSpec, absRoot, globPattern string, excludeDirs []string) (*core.Dto, error) {
	workDir, err := resolveParserWorkDir(spec.ParserRelPath)
	if err != nil {
		return nil, err
	}

	imageTag := fmt.Sprintf("%s:%d", spec.DockerImage, time.Now().UnixNano())
	build := exec.Command("docker", "build", "-t", imageTag, ".")
	build.Dir = workDir

	buildOut, err := build.CombinedOutput()
	if err != nil {
		var exitErr *exec.ExitError
		if errors.As(err, &exitErr) {
			fmt.Printf("docker build failed (exit %d)\n", exitErr.ExitCode())
		} else {
			fmt.Printf("docker build failed: %v\n", err)
		}
		fmt.Printf("output:\n%s\n", string(buildOut))
		return nil, err
	}

	volumeArg := fmt.Sprintf("%s:/work", absRoot)
	runArgs := []string{"run", "--rm", "-v", volumeArg, imageTag}
	runArgs = append(runArgs, spec.Entrypoint...)
	runArgs = append(runArgs, "/work", "--glob", globPattern)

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
	if err := json.Unmarshal(runOut, &dto); err != nil {
		return nil, err
	}

	return &dto, nil
}

func resolveParserWorkDir(parserRelPath string) (string, error) {
	cwd, err := os.Getwd()
	if err != nil {
		return "", err
	}

	dir := cwd
	for {
		candidate := filepath.Join(dir, parserRelPath)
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

	return "", fmt.Errorf("could not locate %s from cwd %s", parserRelPath, cwd)
}
