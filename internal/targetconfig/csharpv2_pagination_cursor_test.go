//go:build dotnet

package targetconfig_test

import (
	"context"
	"os"
	"path/filepath"
	"testing"

	generationaccess "github.com/speakeasy-api/generation-context/access"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

const csharpv2DecimalCursorSpec = `openapi: 3.1.0
info:
  title: Pages
  version: 0.0.1
servers:
  - url: https://api.example.com
paths:
  /items:
    get:
      operationId: listItems
      parameters:
        - name: cursor
          in: query
          schema:
            type: string
            format: decimal
      x-speakeasy-pagination:
        type: cursor
        inputs:
          - name: cursor
            in: parameters
            type: cursor
        outputs:
          nextCursor: $.next
      responses:
        "200":
          description: OK
          content:
            application/json:
              schema:
                type: object
                properties:
                  next:
                    type: string
                    format: decimal
`

func TestCsharpv2DecimalCursorReadsWithTheDecimalConverter(t *testing.T) {
	sdkDir := t.TempDir()
	target, _ := snaptest.WriteGenYaml(t, sdkDir, `csharp:
  templateVersion: v2
  packageName: Pages
  dotnetVersion: net8.0
`)
	generator, err := generate.New()
	require.NoError(t, err)
	ctx := generationaccess.WithDirect(context.Background(), generationaccess.ElectAGPL())
	require.Empty(t, generator.Generate(ctx, []byte(csharpv2DecimalCursorSpec), "openapi.yaml", target, sdkDir, false, false))

	sdk, err := os.ReadFile(filepath.Join(sdkDir, "src", "Pages", "SDK.cs"))
	require.NoError(t, err)
	require.Contains(t, string(sdk), "global::System.Text.Json.JsonSerializer.Deserialize(__nextCursorEl, global::Pages.Utils.Json.JsonOptions.GetTypeInfo<global::System.Decimal>())")
	require.NotContains(t, string(sdk), "GetDecimal()")
}
