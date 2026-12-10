package snapshots

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

func TestSnapCsharpV2HTTPMetadataWithoutComponentSchemas(t *testing.T) {
	t.Parallel()

	for _, componentPath := range []string{"Models/Components", "Models/Data/Entities"} {
		t.Run(componentPath, func(t *testing.T) {
			t.Parallel()

			snaptest.DoTestSnapshot(t, snaptest.Options{
				Spec: `openapi: 3.1.0
info:
  title: Response metadata
  version: 1.0.0
servers:
  - url: https://api.example.com
paths:
  /widgets:
    get:
      operationId: listWidgets
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  id:
                    type: string
  /health:
    get:
      operationId: getHealth
      tags: [health]
      responses:
        '204':
          description: OK
`,
				GenYaml: `generation:
  sdkClassName: SDK
csharp:
  templateVersion: v2
  packageName: Openapi
  dotnetVersion: net8.0
  responseFormat: envelope-http
  imports:
    paths:
      shared: ` + componentPath + `
`,
				AfterGenerate: func(t *testing.T, tempDir string) {
					t.Helper()
					for _, name := range []string{"SDK.cs", "Health.cs"} {
						content, err := os.ReadFile(filepath.Join(tempDir, "src", "Openapi", name))
						require.NoError(t, err)
						require.NotContains(t, string(content), "using Openapi."+strings.ReplaceAll(componentPath, "/", ".")+";")
						require.Contains(t, string(content), "new global::Openapi."+strings.ReplaceAll(componentPath, "/", ".")+".HTTPMetadata()")
					}
				},
			})
		})
	}
}
