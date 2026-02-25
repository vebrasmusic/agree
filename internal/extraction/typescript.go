package extraction

import "github.com/vebrasmusic/agree/internal/core"

func ExtractTypeScriptEntities(rootPath, globPattern string, excludeDirs []string) (*core.Dto, error) {
	req := ParseRequest{
		RootPath:    rootPath,
		ExcludeDirs: excludeDirs,
		Globs: map[Language]string{
			LanguageTypeScript: globPattern,
		},
	}

	return ExtractWithParsers(req, []Language{LanguageTypeScript})
}

func typeScriptParserSpec() parserSpec {
	return parserSpec{
		Language:      LanguageTypeScript,
		DockerImage:   "agree-typescript-parser",
		ParserRelPath: "parsers/typescript",
		Entrypoint:    []string{"node", "--import", "tsx", "/app/main.ts"},
		DefaultGlob:   "**/*.{ts,tsx}",
	}
}
