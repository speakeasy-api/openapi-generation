//go:build dotnet

package targetconfig_test

import (
	"context"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	generationaccess "github.com/speakeasy-api/generation-context/access"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

var (
	awaitKeyword = regexp.MustCompile(`\bawait\b`)
	// CA2007 does not report `await foreach` or `await using`.
	awaitForeachOrUsing = regexp.MustCompile(`\bawait\s+(?:foreach|using)\b[^;{]*`)
	// CA2007 accepts ConfigureAwait(true).
	configureAwaitArgument = regexp.MustCompile(`\.\s*ConfigureAwait\s*\(([^)]*)\)`)
	namespaceDeclaration   = regexp.MustCompile(`(?m)^\s*namespace\s`)
	usingDirective         = regexp.MustCompile(`(?m)^\s*using\s+([A-Za-z_][\w.:]*)\s*;`)
)

// Requires a .NET SDK matching dotnetVersion; run with -tags dotnet.
func TestCsharpv2AwaitsUseConfigureAwaitFalse(t *testing.T) {
	spec, err := os.ReadFile(filepath.Join("testdata", "csharpv2-configure-await", "openapi.yaml"))
	require.NoError(t, err)

	for _, tc := range []struct {
		name    string
		options string
	}{
		{name: "default"},
		{name: "netstandard2.0", options: "\n  targetFramework: netstandard2.0"},
	} {
		t.Run(tc.name, func(t *testing.T) {
			sdkDir := t.TempDir()
			emitDir := t.TempDir()

			target, _ := snaptest.WriteGenYaml(t, sdkDir, `csharp:
  templateVersion: v2
  packageName: Widgets
  dotnetVersion: net8.0
  bodyVariantOverloads: true`+tc.options+`
`)

			generator, err := generate.New()
			require.NoError(t, err)
			ctx := generationaccess.WithDirect(context.Background(), generationaccess.ElectAGPL())
			require.Empty(t, generator.Generate(ctx, spec, "openapi.yaml", target, sdkDir, false, false))

			require.NoError(t, os.WriteFile(filepath.Join(sdkDir, ".editorconfig"), []byte(`root = true

[*.cs]
generated_code = false
dotnet_diagnostic.CA2007.severity = error
`), 0o644))

			build := exec.Command("dotnet", "build", filepath.Join("src", "Widgets", "Widgets.csproj"), "-nologo",
				"-p:EnableNETAnalyzers=true", "-p:EmitCompilerGeneratedFiles=true", "-p:CompilerGeneratedFilesOutputPath="+emitDir)
			build.Dir = sdkDir
			output, err := build.CombinedOutput()
			require.NoError(t, err, string(output))

			var source strings.Builder
			var findings []string
			for _, root := range []string{filepath.Join(sdkDir, "src"), emitDir} {
				err = filepath.WalkDir(root, func(path string, d fs.DirEntry, err error) error {
					if err != nil {
						return err
					}
					if d.IsDir() && (d.Name() == "bin" || d.Name() == "obj") {
						return filepath.SkipDir
					}
					if d.IsDir() || !strings.HasSuffix(path, ".cs") {
						return nil
					}
					content, err := os.ReadFile(path)
					if err != nil {
						return err
					}
					source.Write(content)
					if sdkSource := filepath.Join(sdkDir, "src", "Widgets") + string(filepath.Separator); strings.HasPrefix(path, sdkSource) {
						if loc := namespaceDeclaration.FindIndex(content); loc != nil {
							for _, directive := range usingDirective.FindAllSubmatch(content[loc[0]:], -1) {
								if !strings.HasPrefix(string(directive[1]), "global::") {
									findings = append(findings, filepath.Base(path)+": "+strings.TrimSpace(string(directive[0])))
								}
							}
						}
					}
					for _, call := range configureAwaitArgument.FindAllStringSubmatch(string(content), -1) {
						if strings.TrimSpace(call[1]) != "false" {
							findings = append(findings, filepath.Base(path)+": "+call[0])
						}
					}
					for _, statement := range awaitForeachOrUsing.FindAllString(string(content), -1) {
						if !strings.Contains(statement, ".ConfigureAwait(false)") {
							findings = append(findings, filepath.Base(path)+": "+statement)
						}
					}
					if root == emitDir {
						for _, line := range strings.Split(string(content), "\n") {
							if awaitKeyword.MatchString(line) && !strings.Contains(line, ".ConfigureAwait(false)") {
								findings = append(findings, filepath.Base(path)+": "+strings.TrimSpace(line))
							}
						}
					}
					return nil
				})
				require.NoError(t, err)
			}
			require.Empty(t, findings)

			for _, snippet := range []string{
				"await DoTokenRequestAsync(",
				"await SDKConfiguration.Client.CloneAsync(httpRequest)",
				"await retries.Run()",
				"await Task.Delay(",
				"return await CreateWidgetAsync(",
				"AsAsyncEnumerable<",
				"response.Bytes = await ",
			} {
				require.Contains(t, source.String(), snippet, "fixture no longer exercises this await site")
			}
			require.Regexp(t, `return await ListWidgetsInternalAsync\(\s*request: newRequest,[^;]*\)\s*\.ConfigureAwait\(false\);`,
				source.String(), "fixture no longer exercises the pagination await site")
		})
	}
}
