package snapshots

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

const csharpV2ArazzoTestsSpec = `openapi: 3.1.0
info:
  title: Validate templateVersion v2 Arazzo tests project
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
                type: object
                properties:
                  name:
                    type: string
              example:
                name: Rex
`

var csharpV2HarnessOnlyTestFiles = []string{
	"Tests/Compat.cs",
	"Tests/UnknownFieldsShould.cs",
	"Tests/UnknownFieldsLenientShould.cs",
}

func TestSnapCsharpV2ArazzoTestsProject(t *testing.T) {
	t.Parallel()

	shouldCompile := false
	genYaml := `generation:
  tests:
    generateTests: true
    generateNewTests: true
csharp:
  templateVersion: v2
  packageName: Petstore
  preserveUnknownFields: true
  schemaValidation: lenient
`

	t.Run("arazzo tests only", func(t *testing.T) {
		t.Parallel()

		snaptest.DoTestSnapshot(t, snaptest.Options{
			Spec:          csharpV2ArazzoTestsSpec,
			GenYaml:       genYaml,
			ShouldCompile: &shouldCompile,
			ExcludeGlobs:  csharpV2HarnessOnlyTestFiles,
			AfterGenerate: func(t *testing.T, tempDir string) {
				t.Helper()
				for _, f := range []string{"Tests/Tests.csproj", "Tests/CommonHelpers.cs", "Tests/SDKTests.cs"} {
					require.FileExists(t, filepath.Join(tempDir, f))
				}
				for _, f := range csharpV2HarnessOnlyTestFiles {
					require.NoFileExists(t, filepath.Join(tempDir, f))
				}
			},
		})
	})

	t.Run("with test group", func(t *testing.T) {
		t.Parallel()

		snaptest.DoTestSnapshot(t, snaptest.Options{
			Spec:          csharpV2ArazzoTestsSpec,
			GenYaml:       genYaml,
			ShouldCompile: &shouldCompile,
			GenOpts: []generate.GeneratorOptions{
				generate.WithOutputTests(),
				generate.WithOutputTestGroup("secondary"),
			},
			AfterGenerate: func(t *testing.T, tempDir string) {
				t.Helper()
				for _, f := range csharpV2HarnessOnlyTestFiles {
					content, err := os.ReadFile(filepath.Join(tempDir, f))
					require.NoError(t, err, f)
					require.NotEmpty(t, content, f)
				}
			},
		})
	})
}
