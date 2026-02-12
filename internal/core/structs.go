package core

import (
	"encoding/json"
	"fmt"
	"strings"
	"unicode"
)

type ParsedType uint8

const (
	ParsedTypeUnknown ParsedType = iota
	ParsedTypeAny
	ParsedTypeNull
	ParsedTypeBoolean
	ParsedTypeInteger
	ParsedTypeNumber
	ParsedTypeString
	ParsedTypeBytes
	ParsedTypeDate
	ParsedTypeTime
	ParsedTypeDateTime
	ParsedTypeUUID
	ParsedTypeEnum
	ParsedTypeObject
	ParsedTypeArray
	ParsedTypeTuple
	ParsedTypeSet
)

var parsedTypeToString = map[ParsedType]string{
	ParsedTypeUnknown:  "unknown",
	ParsedTypeAny:      "any",
	ParsedTypeNull:     "null",
	ParsedTypeBoolean:  "boolean",
	ParsedTypeInteger:  "integer",
	ParsedTypeNumber:   "number",
	ParsedTypeString:   "string",
	ParsedTypeBytes:    "bytes",
	ParsedTypeDate:     "date",
	ParsedTypeTime:     "time",
	ParsedTypeDateTime: "datetime",
	ParsedTypeUUID:     "uuid",
	ParsedTypeEnum:     "enum",
	ParsedTypeObject:   "object",
	ParsedTypeArray:    "array",
	ParsedTypeTuple:    "tuple",
	ParsedTypeSet:      "set",
}

var parsedTypeMap = map[string]ParsedType{
	"any":             ParsedTypeAny,
	"unknown":         ParsedTypeUnknown,
	"none":            ParsedTypeNull,
	"null":            ParsedTypeNull,
	"nonetype":        ParsedTypeNull,
	"bool":            ParsedTypeBoolean,
	"boolean":         ParsedTypeBoolean,
	"int":             ParsedTypeInteger,
	"int8":            ParsedTypeInteger,
	"int16":           ParsedTypeInteger,
	"int32":           ParsedTypeInteger,
	"int64":           ParsedTypeInteger,
	"integer":         ParsedTypeInteger,
	"long":            ParsedTypeInteger,
	"short":           ParsedTypeInteger,
	"float":           ParsedTypeNumber,
	"float32":         ParsedTypeNumber,
	"float64":         ParsedTypeNumber,
	"double":          ParsedTypeNumber,
	"number":          ParsedTypeNumber,
	"decimal":         ParsedTypeNumber,
	"str":             ParsedTypeString,
	"string":          ParsedTypeString,
	"text":            ParsedTypeString,
	"literalstr":      ParsedTypeString,
	"bytes":           ParsedTypeBytes,
	"bytearray":       ParsedTypeBytes,
	"date":            ParsedTypeDate,
	"time":            ParsedTypeTime,
	"datetime":        ParsedTypeDateTime,
	"timestamp":       ParsedTypeDateTime,
	"uuid":            ParsedTypeUUID,
	"uuid1":           ParsedTypeUUID,
	"uuid3":           ParsedTypeUUID,
	"uuid4":           ParsedTypeUUID,
	"uuid5":           ParsedTypeUUID,
	"literal":         ParsedTypeEnum,
	"enum":            ParsedTypeEnum,
	"list":            ParsedTypeArray,
	"array":           ParsedTypeArray,
	"sequence":        ParsedTypeArray,
	"iterable":        ParsedTypeArray,
	"mutablesequence": ParsedTypeArray,
	"dict":            ParsedTypeObject,
	"mapping":         ParsedTypeObject,
	"mutablemapping":  ParsedTypeObject,
	"typeddict":       ParsedTypeObject,
	"object":          ParsedTypeObject,
	"basemodel":       ParsedTypeObject,
	"tuple":           ParsedTypeTuple,
	"set":             ParsedTypeSet,
	"frozenset":       ParsedTypeSet,
}

func (p ParsedType) String() string {
	if label, ok := parsedTypeToString[p]; ok {
		return label
	}
	return parsedTypeToString[ParsedTypeUnknown]
}

func (p ParsedType) MarshalJSON() ([]byte, error) {
	return json.Marshal(p.String())
}

func (p *ParsedType) UnmarshalJSON(data []byte) error {
	var rawString string
	if err := json.Unmarshal(data, &rawString); err == nil {
		*p = ParseParsedType(rawString)
		return nil
	}

	var rawInt uint8
	if err := json.Unmarshal(data, &rawInt); err == nil {
		candidate := ParsedType(rawInt)
		if isValidParsedType(candidate) {
			*p = candidate
		} else {
			*p = ParsedTypeUnknown
		}
		return nil
	}

	return fmt.Errorf("invalid parsed type json: %s", string(data))
}

func ParseParsedType(raw string) ParsedType {
	rawStr := strings.TrimSpace(raw)
	if rawStr == "" {
		return ParsedTypeUnknown
	}

	normalized := strings.ToLower(rawStr)
	normalized = strings.TrimPrefix(normalized, "typing.")
	normalized = strings.TrimPrefix(normalized, "builtins.")

	if mapped, ok := parsedTypeMap[normalized]; ok {
		return mapped
	}

	if strings.Contains(normalized, ".") {
		parts := strings.Split(normalized, ".")
		last := parts[len(parts)-1]
		if mapped, ok := parsedTypeMap[last]; ok {
			return mapped
		}
	}

	switch {
	case strings.Contains(normalized, "list["):
		return ParsedTypeArray
	case strings.Contains(normalized, "dict["):
		return ParsedTypeObject
	case strings.Contains(normalized, "tuple["):
		return ParsedTypeTuple
	case strings.Contains(normalized, "set["):
		return ParsedTypeSet
	}

	if startsWithUppercase(rawStr) {
		// Most unresolved user-defined classes should behave like object types.
		return ParsedTypeObject
	}

	return ParsedTypeUnknown
}

func ParseParsedTypes(rawTypes []string) []ParsedType {
	seen := make(map[ParsedType]struct{}, len(rawTypes))
	out := make([]ParsedType, 0, len(rawTypes))
	for _, raw := range rawTypes {
		parsed := ParseParsedType(raw)
		if _, ok := seen[parsed]; ok {
			continue
		}
		seen[parsed] = struct{}{}
		out = append(out, parsed)
	}
	return out
}

// will tighten this later
type AgreeType int

const (
	AgreeTypeSource AgreeType = iota
	AgreeTypeSome
	AgreeTypeAll
)

type Attribute struct {
	Name               string       `json:"name"`
	StartingLineNumber int          `json:"starting_line_number"`
	Types              []ParsedType `json:"types"`
	RawText            string       `json:"raw_text"`
}

type Schema struct {
	Name               string      `json:"name"`
	StartingLineNumber int         `json:"starting_line_number"`
	AgreeType          AgreeType   `json:"agree_type"`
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

func NormalizeParsedTypes(types []ParsedType) []ParsedType {
	seen := make(map[ParsedType]struct{}, len(types))
	out := make([]ParsedType, 0, len(types))
	for _, t := range types {
		if !isValidParsedType(t) {
			t = ParsedTypeUnknown
		}
		if _, ok := seen[t]; ok {
			continue
		}
		seen[t] = struct{}{}
		out = append(out, t)
	}
	return out
}

func NormalizeDtoTypes(dto *Dto) {
	for mapIdx := range dto.MultiMaps {
		multiMap := dto.MultiMaps[mapIdx]
		for entityKey, schemas := range multiMap {
			for schemaIdx := range schemas {
				for attrIdx := range schemas[schemaIdx].Attributes {
					schemas[schemaIdx].Attributes[attrIdx].Types = NormalizeParsedTypes(
						schemas[schemaIdx].Attributes[attrIdx].Types,
					)
				}
			}
			multiMap[entityKey] = schemas
		}
		dto.MultiMaps[mapIdx] = multiMap
	}
}

func ParsedTypesToStrings(types []ParsedType) []string {
	out := make([]string, 0, len(types))
	for _, t := range types {
		out = append(out, t.String())
	}
	return out
}

func startsWithUppercase(s string) bool {
	for _, r := range s {
		return unicode.IsUpper(r)
	}
	return false
}

func isValidParsedType(p ParsedType) bool {
	_, ok := parsedTypeToString[p]
	return ok
}
