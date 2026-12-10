package features

import (
	"testing"

	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

func TestVersionsBehind(t *testing.T) {
	t.Parallel()

	testCases := map[string]struct {
		base    map[string]string
		derived map[string]string
		want    []string
	}{
		"same version":                      {base: map[string]string{"a": "1.2.5"}, derived: map[string]string{"a": "1.2.5"}},
		"derived ahead":                     {base: map[string]string{"a": "1.2.5"}, derived: map[string]string{"a": "1.2.6"}},
		"derived behind":                    {base: map[string]string{"a": "1.2.6"}, derived: map[string]string{"a": "1.2.5"}, want: []string{"a"}},
		"numeric not lexical, ahead":        {base: map[string]string{"a": "0.9.0"}, derived: map[string]string{"a": "0.10.0"}},
		"numeric not lexical, behind":       {base: map[string]string{"a": "2.83.10"}, derived: map[string]string{"a": "2.83.9"}, want: []string{"a"}},
		"missing from derived":              {base: map[string]string{"a": "1.0.0", "b": "1.0.0"}, derived: map[string]string{"a": "1.0.0"}, want: []string{"b"}},
		"derived-only feature is ignored":   {base: map[string]string{"a": "1.0.0"}, derived: map[string]string{"a": "1.0.0", "b": "0.1.0"}},
		"several behind are sorted by name": {base: map[string]string{"b": "1.0.1", "a": "1.0.1"}, derived: map[string]string{"a": "1.0.0", "b": "1.0.0"}, want: []string{"a", "b"}},
		"shorter prerelease is lower":       {base: map[string]string{"a": "1.0.0-alpha.beta"}, derived: map[string]string{"a": "1.0.0-alpha"}, want: []string{"a"}},
		"longer prerelease is higher":       {base: map[string]string{"a": "1.0.0-alpha"}, derived: map[string]string{"a": "1.0.0-alpha.beta"}},
		"numeric prerelease identifiers":    {base: map[string]string{"a": "1.0.0-rc.10"}, derived: map[string]string{"a": "1.0.0-rc.2"}, want: []string{"a"}},
		"prerelease below release":          {base: map[string]string{"a": "1.0.0"}, derived: map[string]string{"a": "1.0.0-rc.1"}, want: []string{"a"}},
		"build metadata is ignored":         {base: map[string]string{"a": "1.0.0+b2"}, derived: map[string]string{"a": "1.0.0+b1"}},
	}

	for name, tc := range testCases {
		t.Run(name, func(t *testing.T) {
			t.Parallel()

			got, err := VersionsBehind(tc.base, tc.derived)
			require.NoError(t, err)
			assert.Equal(t, tc.want, got)
		})
	}
}

func TestVersionsBehind_InvalidVersion(t *testing.T) {
	t.Parallel()

	for _, invalid := range []string{"not-a-version", "1.0.0-", "1.2.3beta", "1.02.3", "1.2", "1", "v1.2.3", "1.0.0-01"} {
		t.Run(invalid, func(t *testing.T) {
			t.Parallel()

			_, err := VersionsBehind(map[string]string{"a": "1.0.0"}, map[string]string{"a": invalid})
			require.ErrorContains(t, err, "feature a", "derived %q", invalid)

			_, err = VersionsBehind(map[string]string{"a": invalid}, map[string]string{"a": "1.0.0"})
			require.ErrorContains(t, err, "feature a", "base %q", invalid)
		})
	}
}
