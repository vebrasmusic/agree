package comparison

import (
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
	for _, entPointer := range result {
		entities = append(entities, *entPointer)
	}

	return entities, nil
}
