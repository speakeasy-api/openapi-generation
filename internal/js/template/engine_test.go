package template

import (
	"context"
	"testing"

	"github.com/Masterminds/sprig/v3"
	"github.com/dop251/goja"
	"github.com/speakeasy-api/openapi-generation/v2/internal/configuration"
	"github.com/speakeasy-api/openapi-generation/v2/internal/subsystem"
	"github.com/speakeasy-api/openapi-generation/v2/internal/templatedir"
	"github.com/speakeasy-api/openapi-generation/v2/internal/types"
	config "github.com/speakeasy-api/sdk-gen-config"
	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

func TestNullishString(t *testing.T) {
	vm := goja.New()
	tests := []struct {
		name  string
		value goja.Value
		want  string
	}{
		{name: "null", value: goja.Null(), want: ""},
		{name: "undefined", value: goja.Undefined(), want: ""},
		{name: "empty string", value: vm.ToValue(""), want: ""},
		{name: "string", value: vm.ToValue("comment-key"), want: "comment-key"},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			assert.Equal(t, tt.want, nullishString(tt.value))
		})
	}
}

func TestGetTmplFuncsMap_UsesHermeticSprigFuncs(t *testing.T) {
	funcs := getTmplFuncsMap(context.Background(), Config{})
	hermetic := sprig.HermeticTxtFuncMap()

	for name := range sprig.TxtFuncMap() {
		_, want := hermetic[name]
		_, got := funcs[name]
		assert.Equal(t, want, got, name)
	}

	assert.Contains(t, funcs, "isFeatureUsed")
}

func TestGetSymbolCasingOverrides(t *testing.T) {
	tests := []struct {
		name string
		cfg  map[string]any
		want []string
	}{
		{
			name: "reads customCasings",
			cfg: map[string]any{
				"customCasings": map[string]any{
					"api": map[string]any{"initialism": true},
					"datakit": map[string]any{
						"pascal": "DataKit",
					},
					"exampleai": map[string]any{
						"pascal": "ExampleAI",
					},
				},
			},
			want: []string{"API", "DataKit", "ExampleAI"},
		},
		{
			name: "returns independent overrides for each config",
			cfg: map[string]any{
				"customCasings": map[string]any{
					"mcp": map[string]any{"initialism": true},
				},
			},
			want: []string{"MCP"},
		},
		{
			name: "returns empty without customCasings",
			cfg:  map[string]any{},
			want: nil,
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			cfg := configuration.New(&config.Configuration{
				Languages: map[string]config.LanguageConfig{
					"typescript": {
						Cfg: tt.cfg,
					},
				},
			}, "typescript")

			got := getSymbolCasingOverrides(Config{
				Subsystem: &subsystem.Subsystem{
					Config: cfg,
				},
			})

			assert.Equal(t, tt.want, got)
		})
	}
}

func TestLaterPassFuncs_IncludesBaseTemplateFuncs(t *testing.T) {
	assert.Equal(t, laterPassTmplFuncs["go"], laterPassFuncs("go", ""))
	assert.Equal(t, laterPassTmplFuncs["csharp"], laterPassFuncs("csharpv2", "csharp"))
	assert.Empty(t, laterPassFuncs("postman", ""))
}

func TestNew_LaterPassRendersBaseTemplateFuncs(t *testing.T) {
	ctx := context.Background()
	e := New(ctx, types.Target{Template: "csharpv2"}, Config{
		TemplateDirConfig: templatedir.Config{
			PrimaryTemplate: "csharpv2",
			BaseTemplate:    "csharp",
		},
	})
	require.NoError(t, e.Init(ctx, nil))

	_, err := e.Runtime().RunString(`var calls = 0; registerTemplateFunc("templateUsageImports", function() { calls++; return "rendered"; });`)
	require.NoError(t, err)

	got, err := e.TemplateStringInput(ctx, "usage", "{{- recurse 1 -}}\n{{\"{{\"}} templateUsageImports .Local {{\"}}\"}}", nil)
	require.NoError(t, err)
	assert.Equal(t, "rendered", got)
	assert.Equal(t, int64(1), e.Runtime().Get("calls").ToInteger())
}
