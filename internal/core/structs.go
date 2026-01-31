package core

// will tighten this later
// type AgreeType string
//
// const (
// 	AgreeTypeSome   AgreeType = "some"
// 	AgreeTypeSource AgreeType = "source"
// 	AgreeType
// )

type AgreeAttribute struct {
	Name               string   `json:"name"`
	StartingLineNumber int      `json:"starting_line_number"`
	Types              []string `json:"types"`
}

type AgreeSchema struct {
	Name               string           `json:"name"`
	StartingLineNumber int              `json:"starting_line_number"`
	AgreeType          string           `json:"agree_type"` // will tighten this later
	Attributes         []AgreeAttribute `json:"attributes"`
	FilePath           string           `json:"file_path"` // maybe want pointer here? but for now, fp is NOT optional
}

type EntityKey string

type AgreeMultiMap map[EntityKey][]AgreeSchema

type AgreeDto struct {
	MultiMaps []AgreeMultiMap `json:"multi_maps"`
}
