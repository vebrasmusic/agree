package extraction

import "github.com/vebrasmusic/agree/internal/core"

func ExtractPythonEntities(rootPath, globPattern string, excludeDirs []string) (*core.Dto, error) {
	req := ParseRequest{
		RootPath:    rootPath,
		ExcludeDirs: excludeDirs,
		Globs: map[Language]string{
			LanguagePython: globPattern,
		},
	}

	return ExtractWithParsers(req, []Language{LanguagePython})
}

func pythonParserSpec() parserSpec {
	return parserSpec{
		Language:      LanguagePython,
		DockerImage:   "agree-python-parser",
		ParserRelPath: "parsers/python",
		Entrypoint:    []string{"python", "/app/main.py"},
		DefaultGlob:   "**/*.py",
	}
}
