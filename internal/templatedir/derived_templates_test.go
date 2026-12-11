package templatedir

import (
	"testing"

	"github.com/stretchr/testify/assert"
)

func TestWithDerivedTemplates(t *testing.T) {
	t.Parallel()

	available := []string{"cli", "csharp", "csharpv2", "go", "pythonv2", "typescriptv2"}

	testCases := map[string]struct {
		targets []string
		want    []string
	}{
		"base template adds the template built on it":  {targets: []string{"csharp"}, want: []string{"csharp", "csharpv2"}},
		"both named are kept once":                     {targets: []string{"csharp", "csharpv2"}, want: []string{"csharp", "csharpv2"}},
		"derived template alone does not add its base": {targets: []string{"csharpv2"}, want: []string{"csharpv2"}},
		"template without derived templates":           {targets: []string{"pythonv2", "typescriptv2"}, want: []string{"pythonv2", "typescriptv2"}},
		"search paths are not a base template":         {targets: []string{"go"}, want: []string{"go"}},
	}

	for name, tc := range testCases {
		t.Run(name, func(t *testing.T) {
			t.Parallel()

			assert.Equal(t, tc.want, WithDerivedTemplates(tc.targets, available))
		})
	}
}

func TestWithDerivedTemplates_Transitive(t *testing.T) {
	t.Parallel()

	bases := map[string]string{"widgetv2": "widget", "widgetv3": "widgetv2"}
	baseOf := func(template string) string { return bases[template] }

	got := withDerivedTemplates([]string{"widget"}, []string{"gadget", "widget", "widgetv2", "widgetv3"}, baseOf)
	assert.Equal(t, []string{"widget", "widgetv2", "widgetv3"}, got)
}
