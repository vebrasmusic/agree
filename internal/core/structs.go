package core

// will tighten this later
// type AgreeType string
//
// const (
// 	AgreeTypeSome   AgreeType = "some"
// 	AgreeTypeSource AgreeType = "source"
// 	AgreeType
// )

type Attribute struct {
	Name               string   `json:"name"`
	StartingLineNumber int      `json:"starting_line_number"`
	Types              []string `json:"types"`
}

type Schema struct {
	Name               string      `json:"name"`
	StartingLineNumber int         `json:"starting_line_number"`
	AgreeType          string      `json:"agree_type"` // will tighten this later
	Attributes         []Attribute `json:"attributes"`
	FilePath           string      `json:"file_path"` // maybe want pointer here? but for now, fp is NOT optional
}

type EntityKey string

type MultiMap map[EntityKey][]Schema

type Dto struct {
	MultiMaps []MultiMap `json:"multi_maps"`
}

// this is what we will marshall everything into during concatenation
type Entity struct {
	Name   EntityKey
	Source *Schema // optional, if not there tho it'll fail validation
	Other  []Schema
}

// checks if there is a source schema set for this entity
func (a *Entity) Validate() bool {
	return a.Source != nil
}
