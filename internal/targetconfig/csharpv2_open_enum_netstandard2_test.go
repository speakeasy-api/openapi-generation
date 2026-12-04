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
func TestCsharpv2OpenStringEnumCompilesForNetstandard2(t *testing.T) {
	spec, err := os.ReadFile(filepath.Join("testdata", "csharpv2-open-enum-netstandard2", "openapi.yaml"))
	require.NoError(t, err)

	sdkDir := t.TempDir()
	target, _ := snaptest.WriteGenYaml(t, sdkDir, `csharp:
  templateVersion: v2
  packageName: Widgets
  dotnetVersion: net8.0
  targetFramework: netstandard2.0
`)

	generator, err := generate.New()
	require.NoError(t, err)
	ctx := generationaccess.WithDirect(context.Background(), generationaccess.ElectAGPL())
	require.Empty(t, generator.Generate(ctx, spec, "openapi.yaml", target, sdkDir, false, false))

	models := filepath.Join(sdkDir, "src", "Widgets", "Models")
	status, err := os.ReadFile(filepath.Join(models, "Components", "Status.cs"))
	require.NoError(t, err)
	require.Contains(t, string(status), "NotNullIfNotNull(\"value\")", "fixture no longer exercises the open string enum conversion")

	build := exec.Command("dotnet", "build", filepath.Join("src", "Widgets", "Widgets.csproj"), "-nologo",
		"-f", "netstandard2.0", "-p:NuGetAudit=false")
	build.Dir = sdkDir
	output, err := build.CombinedOutput()
	require.NoError(t, err, string(output))
	require.FileExists(t, filepath.Join(models, "NotNullIfNotNullAttribute.cs"))
}
