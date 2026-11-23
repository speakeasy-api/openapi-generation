package snapshots

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

const csharpV2InternalsVisibleToArazzoSpec = `openapi: 3.1.0
info:
  title: Validate templateVersion v2 InternalsVisibleTo with Arazzo tests
  version: 1.0.0
servers:
  - url: https://api.example.com
paths:
  /pets:
    get:
      operationId: listPets
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Pet'
              example:
                name: Rex
components:
  schemas:
    Pet:
      type: object
      properties:
        name:
          type: string
`

func requireNoInternalsVisibleTo(t *testing.T, tempDir string) {
	t.Helper()
	require.NoError(t, filepath.WalkDir(filepath.Join(tempDir, "src"), func(p string, d os.DirEntry, err error) error {
		if err != nil || d.IsDir() || !strings.HasSuffix(p, ".cs") {
			return err
		}
		content, readErr := os.ReadFile(p)
		require.NoError(t, readErr)
		require.NotContains(t, string(content), "InternalsVisibleTo", p)
		return nil
	}))
}

// TestSnapCsharpV2InternalsVisibleTo asserts that templateVersion v2 grants
// InternalsVisibleTo("Tests") only when the SDK is generated with a test
// group, and that Tests projects generated from Arazzo workflows compile
// without it.
func TestSnapCsharpV2InternalsVisibleTo(t *testing.T) {
	t.Parallel()

	shouldCompile := false
	genYaml := `csharp:
  templateVersion: v2
  packageName: Petstore
`

	t.Run("without tests", func(t *testing.T) {
		t.Parallel()

		snaptest.DoTestSnapshot(t, snaptest.Options{
			Spec:          csharpV2TargetFrameworkSpec,
			GenYaml:       genYaml,
			ShouldCompile: &shouldCompile,
			ExcludeGlobs:  []string{"src/Petstore/AssemblyAttributes.cs"},
			AfterGenerate: requireNoInternalsVisibleTo,
		})
	})

	t.Run("arazzo tests only", func(t *testing.T) {
		t.Parallel()

		compileTests := true
		snaptest.DoTestSnapshot(t, snaptest.Options{
			Spec: csharpV2InternalsVisibleToArazzoSpec,
			GenYaml: `generation:
  tests:
    generateTests: true
    generateNewTests: true
csharp:
  templateVersion: v2
  packageName: Petstore
  preserveUnknownFields: true
`,
			ShouldCompile: &compileTests,
			ExcludeGlobs:  []string{"src/Petstore/AssemblyAttributes.cs"},
			AfterGenerate: func(t *testing.T, tempDir string) {
				t.Helper()
				requireNoInternalsVisibleTo(t, tempDir)
				tests, err := os.ReadFile(filepath.Join(tempDir, "Tests", "SDKTests.cs"))
				require.NoError(t, err)
				require.Contains(t, string(tests), "CommonHelpers.NormalizeDeclaredJson(")
			},
		})
	})

	t.Run("with test group", func(t *testing.T) {
		t.Parallel()

		snaptest.DoTestSnapshot(t, snaptest.Options{
			Spec:          csharpV2TargetFrameworkSpec,
			GenYaml:       genYaml,
			ShouldCompile: &shouldCompile,
			GenOpts: []generate.GeneratorOptions{
				generate.WithOutputTests(),
				generate.WithOutputTestGroup("primary"),
			},
			AfterGenerate: func(t *testing.T, tempDir string) {
				t.Helper()
				content, err := os.ReadFile(filepath.Join(tempDir, "src", "Petstore", "AssemblyAttributes.cs"))
				require.NoError(t, err)
				require.Contains(t, string(content), `InternalsVisibleTo("Tests")`)
			},
		})
	})
}
