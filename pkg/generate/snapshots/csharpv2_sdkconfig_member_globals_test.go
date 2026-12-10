package snapshots

import (
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

// TestSnapCsharpV2SDKConfigMemberGlobals asserts that templateVersion v2 compiles
// global parameters whose property names collide with methods of SDKConfig and
// SDKConfiguration or with inherited object members, in the default and
// netstandard2.0 modes.
func TestSnapCsharpV2SDKConfigMemberGlobals(t *testing.T) {
	t.Parallel()

	cases := []struct {
		name            string
		targetFramework string
	}{
		{name: "default"},
		{name: "netstandard2.0", targetFramework: "\n  targetFramework: netstandard2.0"},
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			t.Parallel()

			snaptest.DoTestSnapshot(t, snaptest.Options{
				Spec: csharpV2SDKConfigMemberGlobalsSpec,
				GenYaml: `csharp:
  templateVersion: v2
  packageName: Openapi
  dotnetVersion: net8.0` + tc.targetFramework + `
`,
				AfterGenerate: func(t *testing.T, tempDir string) {
					t.Helper()
					config, err := os.ReadFile(filepath.Join(tempDir, "src", "Openapi", "SDKConfig.cs"))
					require.NoError(t, err)
					sdk, err := os.ReadFile(filepath.Join(tempDir, "src", "Openapi", "SDK.cs"))
					require.NoError(t, err)
					for _, family := range []string{"Clone", "Create"} {
						for suffix := 0; suffix <= 3; suffix++ {
							field := family
							configField := family + "Value4"
							if suffix > 0 {
								field += "Value"
								if suffix > 1 {
									field += strconv.Itoa(suffix)
								}
								configField = field
							}
							parameter := strings.ToLower(field[:1]) + field[1:]
							require.Contains(t, string(config), "public string? "+configField+" { get; set; }")
							require.Contains(t, string(config), configField+" = null;")
							require.Contains(t, string(config), "public string? "+configField+" => _config."+configField+";")
							require.Contains(t, string(sdk), configField+" = "+parameter+",")
							require.Contains(t, string(sdk), "_sdkConfig."+configField+" = "+parameter+";")
							require.Contains(t, string(sdk), "request."+field+" ??= SDKConfiguration."+configField+";")
							require.Contains(t, string(sdk), `AppendQueryParam(__qs, "`+parameter+`", request?.`+field+",")
						}
					}
					for _, parameter := range []string{"getType", "memberwiseClone", "toString"} {
						field := strings.ToUpper(parameter[:1]) + parameter[1:] + "Value"
						require.Contains(t, string(config), "public string? "+field+" { get; set; }")
						require.Contains(t, string(config), "public string? "+field+" => _config."+field+";")
						require.Contains(t, string(sdk), "public SDKBuilder With"+field+"(string "+parameter+")")
						require.Contains(t, string(sdk), "_sdkConfig."+field+" = "+parameter+";")
						require.Contains(t, string(sdk), "request."+field+" ??= SDKConfiguration."+field+";")
						require.Contains(t, string(sdk), `AppendQueryParam(__qs, "`+parameter+`", request?.`+field+",")
					}
				},
			})
		})
	}
}

const csharpV2SDKConfigMemberGlobalsSpec = `openapi: 3.0.3
info:
  title: Global parameters named after SDKConfig members
  version: 1.0.0
servers:
  - url: https://api.example.com
x-speakeasy-globals:
  parameters:
    - name: clone
      in: query
      schema:
        type: string
    - name: cloneValue
      in: query
      schema:
        type: string
    - name: cloneValue2
      in: query
      schema:
        type: string
    - name: cloneValue3
      in: query
      schema:
        type: string
    - name: create
      in: query
      schema:
        type: string
    - name: createValue
      in: query
      schema:
        type: string
    - name: createValue2
      in: query
      schema:
        type: string
    - name: createValue3
      in: query
      schema:
        type: string
    - name: getType
      in: query
      schema:
        type: string
    - name: memberwiseClone
      in: query
      schema:
        type: string
    - name: toString
      in: query
      schema:
        type: string
paths:
  /widgets:
    get:
      operationId: listWidgets
      parameters:
        - name: clone
          in: query
          schema:
            type: string
        - name: cloneValue
          in: query
          schema:
            type: string
        - name: cloneValue2
          in: query
          schema:
            type: string
        - name: cloneValue3
          in: query
          schema:
            type: string
        - name: create
          in: query
          schema:
            type: string
        - name: createValue
          in: query
          schema:
            type: string
        - name: createValue2
          in: query
          schema:
            type: string
        - name: createValue3
          in: query
          schema:
            type: string
        - name: getType
          in: query
          schema:
            type: string
        - name: memberwiseClone
          in: query
          schema:
            type: string
        - name: toString
          in: query
          schema:
            type: string
      responses:
        '200':
          description: OK
          content:
            application/json:
              schema:
                $ref: '#/components/schemas/Widget'
components:
  schemas:
    Widget:
      type: object
      properties:
        name:
          type: string
`
