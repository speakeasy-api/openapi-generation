//go:build dotnet

package targetconfig_test

import (
	"context"
	"os"
	"os/exec"
	"path/filepath"
	"testing"

	generationaccess "github.com/speakeasy-api/generation-context/access"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

// Requires a .NET SDK matching dotnetVersion; run with -tags dotnet.
func TestCsharpv2JsonTypeInfoNamesStayUnique(t *testing.T) {
	for _, tc := range []struct {
		name      string
		spec      string
		paths     string
		typeInfos []string
	}{
		{
			name: "same last path segment",
			spec: "scalar-and-same-leaf.yaml",
			paths: `      operations: Models/V2/Shared
      shared: Models/V1/Shared
`,
			typeInfos: []string{
				`typeof(global::Widgets.Models.V1.Shared.Widget), TypeInfoPropertyName = "ModelsV1SharedWidget"`,
				`typeof(global::Widgets.Models.V2.Shared.Widget), TypeInfoPropertyName = "ModelsV2SharedWidget"`,
				`typeof(global::Widgets.Models.V1.Date.Time), TypeInfoPropertyName = "WidgetsModelsV1DateTime"`,
				`typeof(global::System.DateTime), TypeInfoPropertyName = "DateTime"`,
			},
		},
		{
			name: "single path segment",
			spec: "scalar-and-same-leaf.yaml",
			paths: `      operations: ""
      shared: ""
`,
			typeInfos: []string{
				`typeof(global::Widgets.Models.Date.Time), TypeInfoPropertyName = "WidgetsDateTime"`,
				`typeof(global::System.DateTime), TypeInfoPropertyName = "DateTime"`,
			},
		},
		{
			name: "model named like another model's fallback",
			spec: "two-models.yaml",
			typeInfos: []string{
				`typeof(global::Widgets.Models.WidgetsModelsDate.Time), TypeInfoPropertyName = "WidgetsModelsDateTime"`,
				`typeof(global::Widgets.Models.Date.Time), TypeInfoPropertyName = "WidgetsModelsDateTime2"`,
			},
		},
		{
			name: "model named like another model's fallback, with a scalar",
			spec: "two-models-scalar.yaml",
			typeInfos: []string{
				`typeof(global::Widgets.Models.WidgetsModelsDate.Time), TypeInfoPropertyName = "WidgetsModelsDateTime"`,
				`typeof(global::Widgets.Models.Date.Time), TypeInfoPropertyName = "WidgetsModelsDateTime2"`,
				`typeof(global::System.DateTime), TypeInfoPropertyName = "DateTime"`,
			},
		},
	} {
		t.Run(tc.name, func(t *testing.T) {
			spec, err := os.ReadFile(filepath.Join("testdata", "csharpv2-jsontypeinfo-names", tc.spec))
			require.NoError(t, err)

			genYaml := `csharp:
  templateVersion: v2
  packageName: Widgets
  dotnetVersion: net8.0
`
			if tc.paths != "" {
				genYaml += `  imports:
    option: openapi
    paths:
` + tc.paths
			}
			sdkDir := t.TempDir()
			target, _ := snaptest.WriteGenYaml(t, sdkDir, genYaml)

			generator, err := generate.New()
			require.NoError(t, err)
			ctx := generationaccess.WithDirect(context.Background(), generationaccess.ElectAGPL())
			require.Empty(t, generator.Generate(ctx, spec, "openapi.yaml", target, sdkDir, false, false))

			project := filepath.Join(sdkDir, "src", "Widgets")
			build := exec.Command("dotnet", "build", filepath.Join(project, "Widgets.csproj"), "-nologo", "-p:NuGetAudit=false")
			build.Dir = sdkDir
			output, err := build.CombinedOutput()
			require.NoError(t, err, string(output))

			jsonContext, err := os.ReadFile(filepath.Join(project, "Utils", "Json", "ModelsJsonContext.cs"))
			require.NoError(t, err)
			for _, typeInfo := range tc.typeInfos {
				require.Contains(t, string(jsonContext), "[JsonSerializable("+typeInfo+")]")
			}
		})
	}
}
