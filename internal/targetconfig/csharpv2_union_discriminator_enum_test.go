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
func TestCsharpv2UnionFactoryDiscriminatorEnumCompilesWhenParameterMatchesRootNamespace(t *testing.T) {
	spec, err := os.ReadFile(filepath.Join("testdata", "csharpv2-union-discriminator-enum", "openapi.yaml"))
	require.NoError(t, err)

	sdkDir := t.TempDir()
	target, _ := snaptest.WriteGenYaml(t, sdkDir, `csharp:
  templateVersion: v2
  packageName: alpha.api
  disableNamespacePascalCasingApr2024: true
  dotnetVersion: net8.0
`)

	generator, err := generate.New()
	require.NoError(t, err)
	ctx := generationaccess.WithDirect(context.Background(), generationaccess.ElectAGPL())
	require.Empty(t, generator.Generate(ctx, spec, "openapi.yaml", target, sdkDir, false, false))

	project := filepath.Join(sdkDir, "src", "alpha", "api")
	models := filepath.Join(project, "Models", "Components")

	build := exec.Command("dotnet", "build", filepath.Join(project, "alpha.api.csproj"), "-nologo", "-p:NuGetAudit=false")
	build.Dir = sdkDir
	output, err := build.CombinedOutput()
	require.NoError(t, err, string(output))

	open, err := os.ReadFile(filepath.Join(models, "OpenShape.cs"))
	require.NoError(t, err)
	require.Contains(t, string(open), "alpha.Kind = global::alpha.api.Models.Components.OpenKind.Of(", "fixture no longer exercises the open enum factory")
	closed, err := os.ReadFile(filepath.Join(models, "ClosedShape.cs"))
	require.NoError(t, err)
	require.Contains(t, string(closed), "alpha.Kind = global::alpha.api.Models.Components.ClosedKindExtension.ToEnum(", "fixture no longer exercises the closed enum factory")
}
