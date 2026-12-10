package main

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	generationaccess "github.com/speakeasy-api/generation-context/access"
	"github.com/speakeasy-api/openapi-generation/v2/internal/generate"
	"github.com/stretchr/testify/require"
)

func TestJavaLaxWideModelBuilderAnnotations(t *testing.T) {
	t.Parallel()

	var spec strings.Builder
	spec.WriteString(`openapi: 3.0.3
info: {title: Wide model, version: 1.0.0}
paths:
  /wide:
    get:
      operationId: getWide
      responses:
        "200":
          description: OK
          content:
            application/json:
              schema: {$ref: '#/components/schemas/Wide'}
components:
  schemas:
    Wide:
      type: object
      required: [label, nullableText]
      properties:
        label: {type: string}
        nullableText: {type: string, nullable: true}
`)
	// 251 constructor parameters switch Jackson to the generated builder.
	for i := 0; i < 249; i++ {
		fmt.Fprintf(&spec, "        field%d: {type: string}\n", i)
	}
	for _, nullFriendly := range []bool{true, false} {
		t.Run(fmt.Sprintf("nullFriendlyParameters=%t", nullFriendly), func(t *testing.T) {
			t.Parallel()

			outDir := t.TempDir()
			configDir := filepath.Join(outDir, ".speakeasy")
			require.NoError(t, os.MkdirAll(configDir, 0o755))
			config := fmt.Sprintf(`configVersion: 2.0.0
generation:
  sdkClassName: SDK
java:
  packageName: com.example.sdk
  laxMode: lax
  nullFriendlyParameters: %t
`, nullFriendly)
			require.NoError(t, os.WriteFile(filepath.Join(configDir, "gen.yaml"), []byte(config), 0o644))

			schema := filepath.Join(outDir, "openapi.yaml")
			require.NoError(t, os.WriteFile(schema, []byte(spec.String()), 0o644))
			ctx := generationaccess.WithDirect(t.Context(), generationaccess.ElectAGPL())
			require.Empty(t, generate.Generate(ctx, generate.GenerateOptions{
				Lang: "javav2", SchemaPath: schema, OutDir: outDir, SkipCompile: true, Logger: logger,
			}))

			models, err := filepath.Glob(filepath.Join(outDir, "src/main/java/com/example/sdk/models/*/Wide.java"))
			require.NoError(t, err)
			require.Len(t, models, 1)
			model, err := os.ReadFile(models[0])
			require.NoError(t, err)
			require.Regexp(t, `@Deserializers\.ZeroDefault\s+@JsonProperty\("label"\)\s+public Builder label\(`, string(model))
			require.Equal(t, 1, strings.Count(string(model), "@Deserializers.ZeroDefault"))
		})
	}
}
