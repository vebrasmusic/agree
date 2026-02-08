package comparison

import "github.com/vebrasmusic/agree/internal/core"

type MismatchReason int

// for now the enum of reasons. i could see this expanding in the future
const (
	MismatchMissing MismatchReason = iota
	MismatchExtra
	MismatchIncorrect
)

func (r MismatchReason) String() string {
	switch r {
	case MismatchMissing:
		return "missing"
	case MismatchExtra:
		return "extra"
	case MismatchIncorrect:
		return "incorrect"
	default:
		return "unknown"
	}
}

type Mismatch struct {
	Attr           core.Attribute
	Reason         MismatchReason
	Context        map[string]any
	CorrectValue   []string
	SourceAttr     *core.Attribute // The source attribute (for Missing/Incorrect types)
	SourceSchema   string          // File path of source schema
	ComparedSchema string          // File path of compared schema
}

// output of the CompareEntities method, contains og schema being referred and any Mismatches it may have
type ComparisonResult struct {
	SchemaName             string
	SchemaStartingLine     int
	SchemaFilePath         string
	Mismatches             []Mismatch
}
