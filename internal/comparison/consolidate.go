package comparison

import "github.com/vebrasmusic/agree/internal/core"

func ConsolidateMaps(dto *core.AgreeDto) (*core.AgreeMultiMap, error) {
	result := make(core.AgreeMultiMap)

	// O(n^2?)
	for _, multiMap := range dto.MultiMaps {
		for entityKey, agreeSchemas := range multiMap {
			result[entityKey] = append(result[entityKey], agreeSchemas...)
		}
	}

	return &result, nil
}
