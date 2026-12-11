package generate

import (
	"context"
	"maps"
	"os"
	"path/filepath"
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/internal/configuration"
	"github.com/speakeasy-api/openapi-generation/v2/internal/subsystem"
	"github.com/speakeasy-api/openapi-generation/v2/internal/types"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/logging"
	config "github.com/speakeasy-api/sdk-gen-config"
	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
	"go.uber.org/zap"
	"go.uber.org/zap/zapcore"
	"go.uber.org/zap/zaptest/observer"
	"go.yaml.in/yaml/v3"
)

func TestSaveConfigOmitsFixedConfigKeys(t *testing.T) {
	t.Parallel()

	tests := []struct {
		name            string
		fixedConfigKeys []string
		wantSaved       map[string]any
	}{
		{
			name:            "fixed keys are not saved",
			fixedConfigKeys: []string{"compactOutput", "widgetMode"},
			wantSaved:       map[string]any{"packageName": "acme"},
		},
		{
			name:            "no fixed keys saves every key",
			fixedConfigKeys: nil,
			wantSaved: map[string]any{
				"packageName":   "acme",
				"widgetMode":    "strict",
				"compactOutput": true,
			},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			t.Parallel()

			outDir := t.TempDir()
			genYAMLPath := filepath.Join(outDir, ".speakeasy", "gen.yaml")
			require.NoError(t, os.MkdirAll(filepath.Dir(genYAMLPath), 0o755))
			require.NoError(t, os.WriteFile(genYAMLPath, []byte("configVersion: "+config.Version+"\n"), 0o644))

			target := types.NewTargetFromTemplate("go")
			cfg := &config.Configuration{
				ConfigVersion: config.Version,
				Languages: map[string]config.LanguageConfig{
					target.Target: {
						Version: "1.0.0",
						Cfg: map[string]any{
							"packageName":   "acme",
							"widgetMode":    "strict",
							"compactOutput": true,
						},
					},
				},
			}
			g := &Generator{
				outDir:          outDir,
				target:          target,
				subsystem:       &subsystem.Subsystem{Config: configuration.New(cfg, target.Target)},
				fixedConfigKeys: tt.fixedConfigKeys,
			}

			_, errs := g.saveConfig(context.Background())
			require.Empty(t, errs)

			data, err := os.ReadFile(genYAMLPath)
			require.NoError(t, err)
			var saved config.Configuration
			require.NoError(t, yaml.Unmarshal(data, &saved))

			assert.Equal(t, tt.wantSaved, saved.Languages[target.Target].Cfg)
			assert.Equal(t, "1.0.0", saved.Languages[target.Target].Version)
			assert.Equal(t, map[string]any{
				"packageName":   "acme",
				"widgetMode":    "strict",
				"compactOutput": true,
			}, g.subsystem.Config.Languages[target.Target].Cfg)
		})
	}
}

func TestApplyFixedGenerationConfig(t *testing.T) {
	t.Parallel()

	const key = "generation.fixes.parameterOrderingFeb2024"
	tests := []struct {
		name        string
		genYAML     string
		fixes       *config.Fixes
		wantWarning bool
	}{
		{
			name:    "missing key",
			genYAML: "generation:\n  fixes:\n    securityFeb2025: true\n",
			fixes:   &config.Fixes{SecurityFeb2025: true},
		},
		{
			name:        "conflicting value",
			genYAML:     "generation:\n  fixes:\n    parameterOrderingFeb2024: false\n    securityFeb2025: true\n",
			fixes:       &config.Fixes{SecurityFeb2025: true},
			wantWarning: true,
		},
		{
			name:    "fixed value",
			genYAML: "generation:\n  fixes:\n    parameterOrderingFeb2024: true\n    securityFeb2025: true\n",
			fixes:   &config.Fixes{ParameterOrderingFeb2024: true, SecurityFeb2025: true},
		},
		{
			name:    "absent section",
			genYAML: "generation:\n  sdkClassName: SDK\n",
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			t.Parallel()

			core, observed := observer.New(zapcore.WarnLevel)
			ctx := logging.With(context.Background(), logging.NewLoggerFromZap(zap.New(core)))
			generation := config.Generation{Fixes: tt.fixes}

			_, err := applyFixedGenerationConfig(ctx, types.NewTargetFromTemplate("go"), &generation, map[string]any{key: true}, []byte(tt.genYAML))
			require.NoError(t, err)

			require.NotNil(t, generation.Fixes)
			assert.True(t, generation.Fixes.ParameterOrderingFeb2024)
			assert.Equal(t, tt.fixes != nil, generation.Fixes.SecurityFeb2025)
			if tt.wantWarning {
				assert.Equal(t, 1, observed.FilterMessage("go: "+key+" false is not supported by the go template. Using true.").Len())
			} else {
				assert.Zero(t, observed.Len())
			}
		})
	}
}

func TestApplyFixedGenerationConfigSetsStringValues(t *testing.T) {
	t.Parallel()

	core, observed := observer.New(zapcore.WarnLevel)
	ctx := logging.With(context.Background(), logging.NewLoggerFromZap(zap.New(core)))
	generation := config.Generation{UsageSnippets: &config.UsageSnippets{SDKInitStyle: config.SDKInitStyleConstructor}}
	genYAML := "generation:\n  usageSnippets:\n    sdkInitStyle: constructor\n"

	_, err := applyFixedGenerationConfig(ctx, types.NewTargetFromTemplate("go"), &generation, map[string]any{
		"generation.usageSnippets.sdkInitStyle": "builder",
		"generation.requestBodyFieldName":       "body",
	}, []byte(genYAML))
	require.NoError(t, err)

	assert.Equal(t, config.SDKInitStyleBuilder, generation.UsageSnippets.SDKInitStyle)
	assert.Equal(t, "body", generation.RequestBodyFieldName)
	assert.Equal(t, 1, observed.FilterMessage(`go: generation.usageSnippets.sdkInitStyle "constructor" is not supported by the go template. Using "builder".`).Len())
	assert.Equal(t, 1, observed.Len())
}

func TestApplyFixedGenerationConfigRejectsUnsupportedKeys(t *testing.T) {
	t.Parallel()

	for key, value := range map[string]any{
		"generation.fixes.noSuchFix":                  true,
		"generation.noSuchSection.flag":               true,
		"generation.fixes.parameterOrderingFeb2024":   "yes",
		"generation.fixes.parameterOrderingFeb2024.x": true,
		"generation.requestBodyFieldName":             true,
		"languages.go.packageName":                    "acme",
		"generation.":                                 map[string]any{"unexpected": true},
		"generation.fixes.":                           map[string]any{"unexpected": true},
		"generation.fixes..securityFeb2025":           true,
	} {
		_, err := applyFixedGenerationConfig(context.Background(), types.NewTargetFromTemplate("go"), &config.Generation{}, map[string]any{key: value}, nil)
		assert.Error(t, err, key)
	}
}

func TestSaveConfigKeepsUserGenerationValues(t *testing.T) {
	t.Parallel()

	fixed := map[string]any{
		"generation.fixes.parameterOrderingFeb2024": true,
		"generation.sdkHooksConfigAccess":           true,
	}
	tests := []struct {
		name       string
		generation string
		wantSaved  map[string]any
		wantAbsent []string
	}{
		{
			name:       "conflicting value",
			generation: "  fixes:\n    parameterOrderingFeb2024: false\n    securityFeb2025: true\n",
			wantSaved: map[string]any{
				"generation.fixes.parameterOrderingFeb2024": false,
				"generation.fixes.securityFeb2025":          true,
			},
			wantAbsent: []string{"generation.sdkHooksConfigAccess"},
		},
		{
			name:       "fixed value",
			generation: "  fixes:\n    parameterOrderingFeb2024: true\n  sdkHooksConfigAccess: true\n",
			wantSaved: map[string]any{
				"generation.fixes.parameterOrderingFeb2024": true,
				"generation.sdkHooksConfigAccess":           true,
			},
		},
		{
			name:       "absent keys",
			wantAbsent: []string{"generation.fixes", "generation.sdkHooksConfigAccess"},
		},
	}

	for _, tt := range tests {
		t.Run(tt.name, func(t *testing.T) {
			t.Parallel()

			outDir := t.TempDir()
			genYAMLPath := filepath.Join(outDir, ".speakeasy", "gen.yaml")
			require.NoError(t, os.MkdirAll(filepath.Dir(genYAMLPath), 0o755))
			genYAML := "configVersion: " + config.Version + "\ngeneration:\n  sdkClassName: SDK\n" + tt.generation +
				"go:\n  version: 1.0.0\n  packageName: acme\ntypescript:\n  version: 2.0.0\n  packageName: acme-ts\n"
			require.NoError(t, os.WriteFile(genYAMLPath, []byte(genYAML), 0o644))

			var cfg config.Configuration
			require.NoError(t, yaml.Unmarshal([]byte(genYAML), &cfg))
			target := types.NewTargetFromTemplate("go")
			c := configuration.New(&cfg, target.Target)
			userValues, err := applyFixedGenerationConfig(context.Background(), target, &c.Generation, fixed, []byte(genYAML))
			require.NoError(t, err)
			c.Generation.BaseServerURL = "https://api.example.com"
			g := &Generator{outDir: outDir, target: target, subsystem: &subsystem.Subsystem{Config: c}, userFixedGenerationValues: userValues}

			_, errs := g.saveConfig(context.Background())
			require.Empty(t, errs)

			assert.True(t, c.Generation.Fixes.ParameterOrderingFeb2024)
			assert.True(t, c.Generation.SDKHooksConfigAccess)

			data, err := os.ReadFile(genYAMLPath)
			require.NoError(t, err)
			var saved map[string]any
			require.NoError(t, yaml.Unmarshal(data, &saved))
			want := map[string]any{
				"generation.sdkClassName":  "SDK",
				"generation.baseServerUrl": "https://api.example.com",
				"typescript":               map[string]any{"version": "2.0.0", "packageName": "acme-ts"},
			}
			maps.Copy(want, tt.wantSaved)
			for key, value := range want {
				got, _ := lookupPath(saved, key)
				assert.Equal(t, value, got, key)
			}
			for _, key := range tt.wantAbsent {
				_, ok := lookupPath(saved, key)
				assert.False(t, ok, key)
			}
		})
	}
}

func TestWithUserGenerationValuesDropsSectionAbsentBeforeEveryFixedLeaf(t *testing.T) {
	t.Parallel()

	generation := config.Generation{SDKClassName: "SDK"}
	userValues, err := applyFixedGenerationConfig(context.Background(), types.NewTargetFromTemplate("go"), &generation, map[string]any{
		"generation.fixes.parameterOrderingFeb2024": true,
		"generation.fixes.securityFeb2025":          true,
	}, nil)
	require.NoError(t, err)

	saved := withUserGenerationValues(generation, userValues)

	assert.Nil(t, saved.Fixes)
	assert.Equal(t, "SDK", saved.SDKClassName)
	require.NotNil(t, generation.Fixes)
	assert.True(t, generation.Fixes.ParameterOrderingFeb2024)
	assert.True(t, generation.Fixes.SecurityFeb2025)
}

func TestWithUserGenerationValuesCopiesFixedSections(t *testing.T) {
	t.Parallel()

	generation := config.Generation{Fixes: &config.Fixes{AdditionalProperties: map[string]any{
		"futureFlag":    false,
		"futureSection": map[string]any{"enabled": false},
		"futureList":    []any{"a"},
	}}}
	userValues, err := applyFixedGenerationConfig(context.Background(), types.NewTargetFromTemplate("go"), &generation, map[string]any{
		"generation.fixes.parameterOrderingFeb2024": true,
	}, nil)
	require.NoError(t, err)

	saved := withUserGenerationValues(generation, userValues)
	saved.Fixes.AdditionalProperties["futureFlag"] = true
	saved.Fixes.AdditionalProperties["futureSection"].(map[string]any)["enabled"] = true
	saved.Fixes.AdditionalProperties["futureList"].([]any)[0] = "b"

	assert.False(t, saved.Fixes.ParameterOrderingFeb2024)
	assert.True(t, generation.Fixes.ParameterOrderingFeb2024)
	assert.Equal(t, map[string]any{
		"futureFlag":    false,
		"futureSection": map[string]any{"enabled": false},
		"futureList":    []any{"a"},
	}, generation.Fixes.AdditionalProperties)
}
