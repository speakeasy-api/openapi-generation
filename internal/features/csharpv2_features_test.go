package features

import (
	"context"
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/internal/types"
	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

var csharpv2FeatureVersionDifferences = map[string]string{}

func TestCsharpv2FeatureVersionsNotBehindCsharp(t *testing.T) {
	t.Parallel()

	csharp := supportedFeatureVersions(t, "csharp")
	csharpv2 := supportedFeatureVersions(t, "csharpv2")
	require.NotEmpty(t, csharp)

	behind, err := VersionsBehind(csharp, csharpv2)
	require.NoError(t, err)

	for _, name := range behind {
		if _, ok := csharpv2FeatureVersionDifferences[name]; ok {
			continue
		}

		csharpv2Version, ok := csharpv2[name]
		if !ok {
			csharpv2Version = "missing"
		}

		assert.Failf(t, "csharpv2 feature version behind csharp",
			"feature %q: csharp %s, csharpv2 %s; a shared C# template change must bump csharpv2/features.ts too, or record an intended difference in csharpv2FeatureVersionDifferences",
			name, csharp[name], csharpv2Version)
	}

	for name := range csharpv2FeatureVersionDifferences {
		assert.Contains(t, csharp, name, "csharpv2FeatureVersionDifferences entry %q is not a csharp feature", name)
	}
}

func supportedFeatureVersions(t *testing.T, template string) map[string]string {
	t.Helper()

	f, err := New(types.NewTargetFromTemplate(template), nil)
	require.NoError(t, err)

	versions := map[string]string{}

	for name := range f.GetAvailableFeatures(context.Background()) {
		version, err := f.executor.executor.Run("getFeatureVersion", name)
		require.NoError(t, err)
		require.IsType(t, "", version, "%s feature %q", template, name)

		versions[name] = version.(string)
	}

	return versions
}
