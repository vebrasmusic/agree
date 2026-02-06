package comparison

import (
	"fmt"

	"github.com/vebrasmusic/agree/internal/core"
)

/**
*
* {
* 	entity name: [{
* 		schema name:
* 		mismatches
* 	}]
* }
*
* **/

// will gather all related
func CompareEntities(entities []core.Entity) (map[string][]ComparisonResult, error) {
	// inputs: []Entity
	// output: map of entity name > []comparison results. we don't care about source, so won't return it
	// 1. validate, if no source then we stop here
	// first pass: pull out source hasmap.
	//
	results := make(map[string][]ComparisonResult)
	for _, ent := range entities {
		if !ent.Validate() {
			return nil, fmt.Errorf("cannot find source schema for entity %s", ent.Name)
		}

		source, sourceTypes := createAttrMap(*ent.Source)

		// in comparison here, will start aggregating all mismatches. can be done in a map of mismatchreason > array of mismatches so i can get rid of ones that don't matter
		for _, otherSchema := range ent.Other {
			mismatches := make(map[MismatchReason][]Mismatch)
			other, _ := createAttrMap(otherSchema)

			// compare extra and ones that do match (from source side)
			for _, attr := range otherSchema.Attributes {
				typesSet, ok := source[attr.Name]
				if !ok {
					mismatches[MismatchExtra] = append(mismatches[MismatchExtra], Mismatch{
						Reason: MismatchExtra, Attr: attr,
					})
				} else {
					// compare now
					for _, t := range attr.Types {
						_, ok := typesSet[t]
						if !ok {
							mismatches[MismatchIncorrect] = append(mismatches[MismatchIncorrect], Mismatch{Reason: MismatchIncorrect, Attr: attr, CorrectValue: sourceTypes[attr.Name]})
						}
					}
				}
			}

			// compare missing
			for _, attr := range ent.Source.Attributes {
				_, ok := other[attr.Name]
				if !ok {
					mismatches[MismatchMissing] = append(mismatches[MismatchMissing], Mismatch{
						Reason: MismatchMissing, Attr: attr, CorrectValue: attr.Types,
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

			// rn we have a map of MismatchReason: []Mismatch. can safely convert to slice
			mismatchSlice := make([]Mismatch, len(mismatches))
			for _, m := range mismatches {
				mismatchSlice = append(mismatchSlice, m...)
			}

			results[string(ent.Name)] = append(results[string(ent.Name)], ComparisonResult{
				SchemaName: otherSchema.Name,
				Mismatches: mismatchSlice,
			})
		}

	}

	return results, nil
}

func createAttrMap(s core.Schema) (map[string]map[string]struct{}, map[string][]string) {
	lookupMap := make(map[string]map[string]struct{})
	typesMap := make(map[string][]string)

	for _, attr := range s.Attributes {
		set := make(map[string]struct{})

		for _, t := range attr.Types {
			set[t] = struct{}{}
		}

		lookupMap[attr.Name] = set
		typesMap[attr.Name] = attr.Types
	}

	return lookupMap, typesMap
}
