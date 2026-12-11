package snapshots

import (
	"fmt"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

func TestSnapCsharpV2ImplementationTypeVisibility(t *testing.T) {
	t.Parallel()

	shouldCompile := false

	cases := []struct {
		name          string
		schemas       string
		public        []string
		expectedLines map[string][]string
	}{
		{
			name: "no named converter",
			schemas: `    Widget:
      type: object
      required: [id]
      properties:
        id:
          type: string
        label:
          type: string
      additionalProperties:
        type: string
        format: bigint
    WidgetError:
      type: object
      required: [code]
      properties:
        code:
          type: string
`,
			expectedLines: map[string][]string{
				"Models/Components/Widget.cs": {
					"[global::System.Text.Json.Serialization.JsonIgnore]",
					"public Dictionary<string, global::System.Numerics.BigInteger>? AdditionalProperties { get; set; }",
				},
			},
		},
		{
			name: "some named converters",
			schemas: `    Widget:
      type: object
      required: [createdAt]
      properties:
        createdAt:
          type: string
          format: date-time
        note:
          type: string
          nullable: true
    WidgetError:
      type: object
      required: [code]
      properties:
        code:
          type: string
`,
			public: []string{"OptionalNullableJsonConverter<T>", "DateTimeJsonConverterFactory"},
			expectedLines: map[string][]string{
				"Models/Components/Widget.cs": {
					"[global::System.Text.Json.Serialization.JsonConverter(typeof(global::Petstore.Utils.DateTimeJsonConverterFactory))]",
					"[global::System.Text.Json.Serialization.JsonConverter(typeof(global::Petstore.Models.OptionalNullableJsonConverter<string?>))]",
				},
			},
		},
		{
			name: "every converter named",
			schemas: `    Widget:
      type: object
      required: [count, amounts, createdAt]
      properties:
        count:
          type: integer
          format: bigint
        amounts:
          type: array
          items:
            type: number
            format: decimal
        createdAt:
          type: string
          format: date-time
        note:
          type: string
          nullable: true
        limit:
          type: string
          format: bigint
          nullable: true
    WidgetError:
      type: object
      required: [code]
      properties:
        code:
          type: string
          format: decimal
`,
			public: csharpV2FieldConverters,
			expectedLines: map[string][]string{
				"Models/Components/Widget.cs": {
					"[global::System.Text.Json.Serialization.JsonConverter(typeof(global::Petstore.Utils.BigIntegerJsonConverterFactory))]",
					"[global::System.Text.Json.Serialization.JsonConverter(typeof(global::Petstore.Utils.DecimalJsonConverterFactory))]",
					"[global::System.Text.Json.Serialization.JsonConverter(typeof(global::Petstore.Utils.DateTimeJsonConverterFactory))]",
					"[global::System.Text.Json.Serialization.JsonConverter(typeof(global::Petstore.Models.OptionalNullableJsonConverter<string?>))]",
					"[global::System.Text.Json.Serialization.JsonConverter(typeof(global::Petstore.Models.OptionalNullableJsonConverter<global::System.Numerics.BigInteger?, global::Petstore.Utils.BigIntegerStringJsonConverterFactory>))]",
				},
				"Models/Errors/WidgetError.cs": {
					"[global::System.Text.Json.Serialization.JsonConverter(typeof(global::Petstore.Utils.DecimalStringJsonConverterFactory))]",
				},
			},
		},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			t.Parallel()

			snaptest.DoTestSnapshot(t, snaptest.Options{
				Spec: csharpV2ImplementationTypeVisibilitySpec + tc.schemas,
				GenYaml: `csharp:
  templateVersion: v2
  packageName: Petstore
`,
				ShouldCompile: &shouldCompile,
				AfterGenerate: func(t *testing.T, tempDir string) {
					t.Helper()
					sdkDir := filepath.Join(tempDir, "src", "Petstore")
					contains := func(rel, text string) {
						t.Helper()
						content, err := os.ReadFile(filepath.Join(sdkDir, rel))
						require.NoError(t, err)
						if !strings.Contains(string(content), text) {
							t.Errorf("%s: missing %q", rel, text)
						}
					}

					for rel, lines := range tc.expectedLines {
						for _, line := range lines {
							contains(rel, line)
						}
					}

					for _, decl := range csharpV2ImplementationTypes {
						contains(decl.file, "internal "+decl.declaration)
					}

					for _, decl := range csharpV2PublicUtilityTypes {
						contains(decl.file, "public "+decl.declaration)
					}

					for _, converter := range csharpV2FieldConverters {
						decl := csharpV2FieldConverterDeclarations[converter]
						modifier := "internal"
						if slices.Contains(tc.public, converter) {
							modifier = "public"
						}
						contains(decl.file, fmt.Sprintf("%s sealed %s", modifier, decl.declaration))
					}
				},
			})
		})
	}
}

type csharpV2TypeDeclaration struct {
	file        string
	declaration string
}

var csharpV2ImplementationTypes = []csharpV2TypeDeclaration{
	{"Utils/Utilities.cs", "class Utilities\n"},
	{"Utils/Retries/Retries.cs", "class Retries\n"},
	{"Utils/Sse/SseStreamParser.cs", "class SseStreamParser\n"},
	{"Utils/Sse/SseEvent.cs", "class SseEvent\n"},
	{"Utils/Sse/SseParseException.cs", "class SseParseException : Exception\n"},
	{"Utils/Sse/SseStreamExtensions.cs", "static class SseStreamExtensions\n"},
}

var csharpV2PublicUtilityTypes = []csharpV2TypeDeclaration{
	{"Utils/Constants.cs", "static class Constants\n"},
}

var csharpV2FieldConverters = []string{
	"OptionalNullableJsonConverter<T>",
	"OptionalNullableJsonConverter<T, TFactory>",
	"BigIntegerJsonConverterFactory",
	"BigIntegerStringJsonConverterFactory",
	"DecimalJsonConverterFactory",
	"DecimalStringJsonConverterFactory",
	"DateTimeJsonConverterFactory",
}

var csharpV2FieldConverterDeclarations = map[string]csharpV2TypeDeclaration{
	"OptionalNullableJsonConverter<T>":           {"Models/OptionalNullableJsonConverter.cs", "class OptionalNullableJsonConverter<T> :"},
	"OptionalNullableJsonConverter<T, TFactory>": {"Models/OptionalNullableJsonConverter.cs", "class OptionalNullableJsonConverter<T, TFactory> :"},
	"BigIntegerJsonConverterFactory":             {"Utils/BigIntegerJsonConverters.cs", "class BigIntegerJsonConverterFactory :"},
	"BigIntegerStringJsonConverterFactory":       {"Utils/BigIntegerJsonConverters.cs", "class BigIntegerStringJsonConverterFactory :"},
	"DecimalJsonConverterFactory":                {"Utils/DecimalJsonConverters.cs", "class DecimalJsonConverterFactory :"},
	"DecimalStringJsonConverterFactory":          {"Utils/DecimalJsonConverters.cs", "class DecimalStringJsonConverterFactory :"},
	"DateTimeJsonConverterFactory":               {"Utils/DateTimeJsonConverters.cs", "class DateTimeJsonConverterFactory :"},
}

const csharpV2ImplementationTypeVisibilitySpec = `openapi: 3.1.0
info:
  title: Validate templateVersion v2 implementation type visibility
  version: 1.0.0
servers:
  - url: https://api.example.com
paths:
  /widgets:
    post:
      operationId: createWidget
      requestBody:
        required: true
        content:
          application/json:
            schema:
              $ref: '#/components/schemas/Widget'
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Widget'
        '400':
          description: Bad request
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/WidgetError'
  /widgets/events:
    get:
      operationId: streamWidgetEvents
      responses:
        '200':
          description: OK
          content:
            text/event-stream:
              schema:
                $ref: '#/components/schemas/WidgetEvent'
components:
  schemas:
    WidgetEvent:
      type: object
      required: [data]
      properties:
        event:
          type: string
        data:
          type: string
`
