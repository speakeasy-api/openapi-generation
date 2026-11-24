//go:build dotnet

package targetconfig_test

import (
	"context"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	generationaccess "github.com/speakeasy-api/generation-context/access"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

var csharpv2GeneratorFamilies = []string{
	"Attributes.AttributeInjector",
	"Security.SecurityGenerator",
	"Union.DiscriminatedUnionGenerator",
	"Union.UndiscriminatedUnionGenerator",
}

// Requires a .NET SDK matching dotnetVersion; run with -tags dotnet.
func TestCsharpv2GeneratorOutputBuilds(t *testing.T) {
	spec, err := os.ReadFile(filepath.Join("testdata", "csharpv2-generator-output", "openapi.yaml"))
	require.NoError(t, err)

	cases := []struct {
		name     string
		options  string
		contains []string
	}{
		{
			name:     "strict open unions",
			options:  "\n  forwardCompatibleUnionsByDefault: tagged-and-untagged",
			contains: []string{".CreateUnknown("},
		},
		{
			name:     "lenient closed unions",
			options:  "\n  forwardCompatibleUnionsByDefault: false\n  schemaValidation: lenient",
			contains: []string{"ReadVariant<", "Cannot deserialize JSON null into non-nullable union"},
		},
	}
	shared := []string{
		"return null;",
		`TryGetProperty("radius", out _)`,
		"switch (__af)",
		`$"Basic {auth}"`,
		`__q.Add("key", security.QueryKey);`,
		`request.Headers.Add("cookie", $"session={security.CookieKey}");`,
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			sdkDir := t.TempDir()
			emitDir := t.TempDir()

			target, _ := snaptest.WriteGenYaml(t, sdkDir, `csharp:
  templateVersion: v2
  packageName: Widgets
  dotnetVersion: net8.0`+tc.options+`
`)

			generator, err := generate.New()
			require.NoError(t, err)
			ctx := generationaccess.WithDirect(context.Background(), generationaccess.ElectAGPL())
			require.Empty(t, generator.Generate(ctx, spec, "openapi.yaml", target, sdkDir, false, false))

			build := exec.Command("dotnet", "build", filepath.Join("src", "Widgets", "Widgets.csproj"), "-nologo",
				"-p:EmitCompilerGeneratedFiles=true", "-p:CompilerGeneratedFilesOutputPath="+emitDir)
			build.Dir = sdkDir
			output, err := build.CombinedOutput()
			require.NoError(t, err, string(output))

			files := map[string][]string{}
			var emitted strings.Builder
			err = filepath.WalkDir(filepath.Join(emitDir, "Widgets.Generators"), func(path string, d fs.DirEntry, err error) error {
				if err != nil || d.IsDir() || !strings.HasSuffix(path, ".g.cs") {
					return err
				}
				family := strings.TrimPrefix(filepath.Base(filepath.Dir(path)), "Widgets.Generators.")
				files[family] = append(files[family], path)
				source, err := os.ReadFile(path)
				if err != nil {
					return err
				}
				emitted.Write(source)
				return nil
			})
			require.NoError(t, err)

			for _, family := range csharpv2GeneratorFamilies {
				require.NotEmpty(t, files[family], "no output from %s", family)
			}
			require.Empty(t, files["Serialization.SerializationGenerator"])
			require.NotContains(t, emitted.String(), "GenerateSerializer")
			require.NotContains(t, emitted.String(), "SerializationFormat")
			for _, snippet := range append(shared, tc.contains...) {
				require.Contains(t, emitted.String(), snippet, "fixture no longer exercises this generator branch")
			}

			var templateOutput strings.Builder
			err = filepath.WalkDir(filepath.Join(sdkDir, "src"), func(path string, d fs.DirEntry, err error) error {
				if err != nil {
					return err
				}
				if d.IsDir() && (d.Name() == "bin" || d.Name() == "obj") {
					return filepath.SkipDir
				}
				if d.IsDir() || !strings.HasSuffix(path, ".cs") {
					return nil
				}
				source, err := os.ReadFile(path)
				if err != nil {
					return err
				}
				templateOutput.Write(source)
				return nil
			})
			require.NoError(t, err)
			for _, snippet := range []string{"implicit operator string(Status value) => value.Value;", `FormSerializer.AddScalar(__form, "text", `} {
				require.Contains(t, templateOutput.String(), snippet, "fixture no longer exercises this template branch")
			}
		})
	}
}
