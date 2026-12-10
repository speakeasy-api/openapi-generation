//go:build dotnet

package targetconfig_test

import (
	"context"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	generationaccess "github.com/speakeasy-api/generation-context/access"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

const csharpv2ParamSpec = `openapi: 3.1.0
info:
  title: Params
  version: 0.0.1
servers:
  - url: https://api.example.com
paths:
  /widgets:
    get:
      operationId: listWidgets
      parameters:
        - name: filter
%s
      responses:
        "200":
          description: OK
  /widget:
    get:
      operationId: getWidget
      responses:
        "200":
          description: OK
components:
  schemas:
    Widget:
      type: object
      properties:
        name:
          type: string
    WidgetRef:
      oneOf:
        - type: string
        - $ref: "#/components/schemas/Widget"
    WidgetId:
      oneOf:
        - type: string
        - type: integer
    WidgetFilter:
      type: object
      properties:
        id:
          $ref: "#/components/schemas/WidgetId"
    WidgetFilterRef:
      oneOf:
        - type: string
        - $ref: "#/components/schemas/WidgetFilter"
    WidgetTags:
      type: object
      properties:
        tags:
          type: array
          items:
            type: integer
    WidgetIdList:
      type: object
      properties:
        ids:
          type: array
          items:
            $ref: "#/components/schemas/WidgetId"
    WidgetIdMap:
      type: object
      properties:
        ids:
          type: object
          additionalProperties:
            $ref: "#/components/schemas/WidgetId"
    Gadget:
      type: object
      properties:
        size:
          type: integer
    WidgetSelector:
      x-speakeasy-unknown-values: allow
      oneOf:
        - $ref: "#/components/schemas/Widget"
        - $ref: "#/components/schemas/Gadget"
`

func TestCsharpv2SkipsOperationsWithParametersWithoutStyleSerialization(t *testing.T) {
	const (
		formReason   = `query parameter "filter": style form list items, map values and object properties must be scalars`
		headerReason = `header parameter "filter": style simple list items, map values and object properties must be scalars`
		deepReason   = `query parameter "filter": style deepObject values must be scalars or lists of scalars`
		deepNotMap   = `query parameter "filter": style deepObject applies to objects and maps only`
		notSimple    = "only simple objects supported for query"
	)
	cases := []struct {
		name   string
		param  string
		reason string
	}{
		{
			name:   "array of arrays query parameter",
			param:  paramYAML("in: query", "explode: false", "schema:", "  type: array", "  items:", "    type: array", "    items:", "      type: integer"),
			reason: formReason,
		},
		{
			name:   "array of arrays header",
			param:  paramYAML("in: header", "schema:", "  type: array", "  items:", "    type: array", "    items:", "      type: integer"),
			reason: headerReason,
		},
		{
			name:   "array of objects query parameter",
			param:  paramYAML("in: query", "schema:", "  type: array", "  items:", `    $ref: "#/components/schemas/Widget"`),
			reason: notSimple,
		},
		{
			name:   "deepObject array",
			param:  paramYAML("in: query", "style: deepObject", "schema:", "  type: array", "  items:", "    type: integer"),
			reason: deepNotMap,
		},
		{
			name:   "deepObject union with a primitive variant",
			param:  paramYAML("in: query", "style: deepObject", "schema:", `  $ref: "#/components/schemas/WidgetRef"`),
			reason: deepNotMap,
		},
		{
			name:   "deepObject map of arrays of unions",
			param:  paramYAML("in: query", "style: deepObject", "schema:", "  type: object", "  additionalProperties:", "    type: array", "    items:", `      $ref: "#/components/schemas/WidgetId"`),
			reason: deepReason,
		},
		{
			name:   "deepObject map of arrays of arrays",
			param:  paramYAML("in: query", "style: deepObject", "schema:", "  type: object", "  additionalProperties:", "    type: array", "    items:", "      type: array", "      items:", "        type: integer"),
			reason: deepReason,
		},
		{
			name:   "object with an array property, form",
			param:  paramYAML("in: query", "schema:", `  $ref: "#/components/schemas/WidgetTags"`),
			reason: formReason,
		},
		{
			name:   "object with an array property, header",
			param:  paramYAML("in: header", "schema:", `  $ref: "#/components/schemas/WidgetTags"`),
			reason: headerReason,
		},
		{
			name:   "object with a union property, form explode",
			param:  paramYAML("in: query", "schema:", `  $ref: "#/components/schemas/WidgetFilter"`),
			reason: formReason,
		},
		{
			name:   "object with a union property, form no explode",
			param:  paramYAML("in: query", "explode: false", "schema:", `  $ref: "#/components/schemas/WidgetFilter"`),
			reason: formReason,
		},
		{
			name:   "object with a union property, deepObject",
			param:  paramYAML("in: query", "style: deepObject", "schema:", `  $ref: "#/components/schemas/WidgetFilter"`),
			reason: deepReason,
		},
		{
			name:   "object with a union property, header",
			param:  paramYAML("in: header", "schema:", `  $ref: "#/components/schemas/WidgetFilter"`),
			reason: headerReason,
		},
		{
			name:   "object with an array of unions property, form",
			param:  paramYAML("in: query", "schema:", `  $ref: "#/components/schemas/WidgetIdList"`),
			reason: formReason,
		},
		{
			name:   "object with an array of unions property, deepObject",
			param:  paramYAML("in: query", "style: deepObject", "schema:", `  $ref: "#/components/schemas/WidgetIdList"`),
			reason: deepReason,
		},
		{
			name:   "object with a map of unions property, form",
			param:  paramYAML("in: query", "schema:", `  $ref: "#/components/schemas/WidgetIdMap"`),
			reason: notSimple,
		},
		{
			name:   "union with an object member that has a union property",
			param:  paramYAML("in: query", "schema:", `  $ref: "#/components/schemas/WidgetFilterRef"`),
			reason: formReason,
		},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			sdk, warnings := generateCsharpv2Params(t, "csharp:\n  templateVersion: v2", tc.param)
			require.NotContains(t, sdk, "ListWidgetsAsync")
			require.Contains(t, sdk, "GetWidgetAsync")
			require.ErrorContains(t, errors.Join(warnings...), tc.reason)
		})
	}

	t.Run("v1 keeps the operation", func(t *testing.T) {
		sdk, _ := generateCsharpv2Params(t, "csharp:", cases[0].param)
		require.Contains(t, sdk, "ListWidgetsAsync")
	})

	supported := []struct {
		name  string
		param string
	}{
		{
			name:  "union query parameter",
			param: paramYAML("in: query", "schema:", `  $ref: "#/components/schemas/WidgetRef"`),
		},
		{
			name:  "array of unions query parameter",
			param: paramYAML("in: query", "schema:", "  type: array", "  items:", `    $ref: "#/components/schemas/WidgetId"`),
		},
		{
			name:  "union header",
			param: paramYAML("in: header", "schema:", `  $ref: "#/components/schemas/WidgetRef"`),
		},
		{
			name:  "object query parameter",
			param: paramYAML("in: query", "schema:", `  $ref: "#/components/schemas/Widget"`),
		},
		{
			name:  "deepObject map of arrays",
			param: paramYAML("in: query", "style: deepObject", "schema:", "  type: object", "  additionalProperties:", "    type: array", "    items:", "      type: integer"),
		},
		{
			name:  "deepObject map of unions",
			param: paramYAML("in: query", "style: deepObject", "schema:", "  type: object", "  additionalProperties:", `    $ref: "#/components/schemas/WidgetId"`),
		},
		{
			name:  "deepObject object with an array property",
			param: paramYAML("in: query", "style: deepObject", "schema:", `  $ref: "#/components/schemas/WidgetTags"`),
		},
		{
			name:  "array of arrays query parameter with JSON content",
			param: paramYAML("in: query", "content:", "  application/json:", "    schema:", "      type: array", "      items:", "        type: array", "        items:", "          type: integer"),
		},
	}
	for _, tc := range supported {
		t.Run(tc.name, func(t *testing.T) {
			sdk, warnings := generateCsharpv2Params(t, "csharp:\n  templateVersion: v2", tc.param)
			require.Contains(t, sdk, "ListWidgetsAsync")
			require.NotContains(t, fmt.Sprint(warnings), "skipping")
		})
	}
}

func TestCsharpv2OpenUnionQueryParameterUnknownValues(t *testing.T) {
	const config = "csharp:\n  templateVersion: v2\n  forwardCompatibleUnionsByDefault: tagged-and-untagged"
	t.Run("form sends unknown primitives", func(t *testing.T) {
		sdk, _ := generateCsharpv2Params(t, config, paramYAML("in: query", "schema:", `  $ref: "#/components/schemas/WidgetSelector"`))
		require.Contains(t, sdk, "UnknownPrimitiveToString")
	})
	t.Run("deepObject rejects unknown values", func(t *testing.T) {
		sdk, _ := generateCsharpv2Params(t, config, paramYAML("in: query", "style: deepObject", "schema:", `  $ref: "#/components/schemas/WidgetSelector"`))
		require.Contains(t, sdk, `throw new global::System.ArgumentException("Query parameter 'filter' holds an unknown union value, which style deepObject cannot serialize.");`)
		require.NotContains(t, sdk, "UnknownPrimitiveToString")
	})
}

func paramYAML(lines ...string) string {
	return "          " + strings.Join(lines, "\n          ")
}

func generateCsharpv2Params(t *testing.T, csharpConfig, param string) (string, []error) {
	t.Helper()
	sdkDir := t.TempDir()
	target, _ := snaptest.WriteGenYaml(t, sdkDir, csharpConfig+`
  packageName: Widgets
  dotnetVersion: net8.0
`)
	generator, err := generate.New()
	require.NoError(t, err)
	ctx := generationaccess.WithDirect(context.Background(), generationaccess.ElectAGPL())
	spec := []byte(fmt.Sprintf(csharpv2ParamSpec, param))
	require.Empty(t, generator.Generate(ctx, spec, "openapi.yaml", target, sdkDir, false, false))
	sdk, err := os.ReadFile(filepath.Join(sdkDir, "src", "Widgets", "SDK.cs"))
	require.NoError(t, err)
	return string(sdk), generator.GetWarnings()
}
