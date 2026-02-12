package comparison

import (
	"fmt"

	"github.com/vebrasmusic/agree/internal/core"
)

func CompareEntities(entities []core.Entity) (map[string][]ComparisonResult, error) {
	results := make(map[string][]ComparisonResult)
	for _, ent := range entities {
		if !ent.Validate() {
			return nil, fmt.Errorf("cannot find source schema for entity %s", ent.Name)
		}

		source, sourceTypes := createAttrMap(*ent.Source)

		for _, otherSchema := range ent.Other {
			mismatches := make(map[MismatchReason][]Mismatch)
			other, _ := createAttrMap(otherSchema)

			// compare extra and ones that do match (from source side)
			for _, attr := range otherSchema.Attributes {
				typesSet, ok := source[attr.Name]
				if !ok {
					mismatches[MismatchExtra] = append(mismatches[MismatchExtra], Mismatch{
						Reason:         MismatchExtra,
						Attr:           attr,
						SourceSchema:   ent.Source.FilePath,
						ComparedSchema: otherSchema.FilePath,
					})
				} else {
					// compare now
					for _, t := range attr.Types {
						_, ok := typesSet[t]
						if !ok {
							// Find the source attribute for this mismatch
							var sourceAttr *core.Attribute
							for _, srcAttr := range ent.Source.Attributes {
								if srcAttr.Name == attr.Name {
									sourceAttr = &srcAttr
									break
								}
							}
							mismatches[MismatchIncorrect] = append(mismatches[MismatchIncorrect], Mismatch{
								Reason:         MismatchIncorrect,
								Attr:           attr,
								CorrectValue:   sourceTypes[attr.Name],
								SourceAttr:     sourceAttr,
								SourceSchema:   ent.Source.FilePath,
								ComparedSchema: otherSchema.FilePath,
							})
						}
					}
				}
			}

			// compare missing
			for _, attr := range ent.Source.Attributes {
				_, ok := other[attr.Name]
				if !ok {
					mismatches[MismatchMissing] = append(mismatches[MismatchMissing], Mismatch{
						Reason:         MismatchMissing,
						Attr:           attr,
						CorrectValue:   attr.Types,
						SourceAttr:     &attr,
						SourceSchema:   ent.Source.FilePath,
						ComparedSchema: otherSchema.FilePath,
					})
				}
			}

			// now we have this mismatches map, depending on the agree type can then only keep the ones we care about
			// for now, the only one that has different behavior is Some
			switch otherSchema.AgreeType {
			case core.AgreeTypeSome:
				// we can be missing, but they need to match if present so we keep incorrect
				delete(mismatches, MismatchMissing)
			}

			mismatchSlice := make([]Mismatch, 0, len(mismatches))
			reasons := []MismatchReason{MismatchMissing, MismatchExtra, MismatchIncorrect}
			for _, reason := range reasons {
				if m, ok := mismatches[reason]; ok {
					mismatchSlice = append(mismatchSlice, m...)
				}
			}

			results[string(ent.Name)] = append(results[string(ent.Name)], ComparisonResult{
				SchemaName:         otherSchema.Name,
				SchemaStartingLine: otherSchema.StartingLineNumber,
				SchemaFilePath:     otherSchema.FilePath,
				Mismatches:         mismatchSlice,
			})
		}

	}

	return results, nil
}

func createAttrMap(s core.Schema) (map[string]map[core.ParsedType]struct{}, map[string][]core.ParsedType) {
	lookupMap := make(map[string]map[core.ParsedType]struct{})
	typesMap := make(map[string][]core.ParsedType)

	for _, attr := range s.Attributes {
		set := make(map[core.ParsedType]struct{})

		for _, t := range attr.Types {
			set[t] = struct{}{}
		}

		lookupMap[attr.Name] = set
		typesMap[attr.Name] = attr.Types
	}

	return lookupMap, typesMap
}
