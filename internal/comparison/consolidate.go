package comparison

import (
	"sort"

	"github.com/vebrasmusic/agree/internal/core"
)

func ConsolidateMaps(dto *core.Dto) ([]core.Entity, error) {
	result := make(map[core.EntityKey]*core.Entity)

	// O(n^2?)
	// consolidation step, so we have giant thing of entities
	for _, multiMap := range dto.MultiMaps {
		for entityKey, agreeSchemas := range multiMap {
			ent := result[entityKey]
			if ent == nil {
				ent = &core.Entity{Name: entityKey}
				result[entityKey] = ent
			}

			for i := range agreeSchemas {
				s := &agreeSchemas[i]

				if s.AgreeType == core.AgreeTypeSource {
					ent.Source = s
				} else {
					ent.Other = append(ent.Other, *s)
				}
			}
		}
	}

	entities := []core.Entity{}
	entityKeys := make([]string, 0, len(result))
	for key := range result {
		entityKeys = append(entityKeys, string(key))
	}
	sort.Strings(entityKeys)

	for _, key := range entityKeys {
		entPointer := result[core.EntityKey(key)]
		sort.Slice(entPointer.Other, func(i, j int) bool {
			left := entPointer.Other[i]
			right := entPointer.Other[j]
			if left.StartingLineNumber != right.StartingLineNumber {
				return left.StartingLineNumber < right.StartingLineNumber
			}
			if left.FilePath != right.FilePath {
				return left.FilePath < right.FilePath
			}
			return left.Name < right.Name
		})
		entities = append(entities, *entPointer)
	}

	return entities, nil
}
