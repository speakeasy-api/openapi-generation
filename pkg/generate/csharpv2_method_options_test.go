package generate

import (
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/internal/ast"
	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

const methodOptionsSpec = `openapi: 3.1.0
info:
  title: Method options
  version: 1.0.0
servers:
  - url: https://api.example.com
security:
  - basicAuth: []
components:
  securitySchemes:
    basicAuth:
      type: http
      scheme: basic
    widgetKey:
      type: apiKey
      in: header
      name: x-widget-key
paths:
  /widgets/{id}:
    put:
      operationId: putWidget
      security:
        - widgetKey: []
      parameters:
        - name: id
          in: path
          required: true
          schema:
            type: string
        - name: security
          in: query
          required: true
          schema:
            type: string
        - name: security_param
          in: query
          required: true
          schema:
            type: string
      requestBody:
        required: true
        content:
          application/json:
            schema:
              type: object
              properties:
                name:
                  type: string
                security:
                  type: string
      responses:
        "204":
          description: OK
  /health:
    get:
      operationId: getHealth
      responses:
        "204":
          description: OK
  /widgets:
    get:
      operationId: listWidgets
      x-speakeasy-group: widgets
      parameters:
        - name: limit
          in: query
          schema:
            type: integer
      responses:
        "204":
          description: OK
    post:
      operationId: pingWidgets
      x-speakeasy-group: widgets
      responses:
        "204":
          description: OK
webhooks:
  widgetCreated:
    post:
      operationId: widgetCreated
      requestBody:
        required: true
        content:
          application/json:
            schema:
              type: object
              properties:
                id:
                  type: string
      responses:
        "200":
          description: OK
`

func resolveMethodOptionsAST(t *testing.T, template string, cfg map[string]any) (*Generator, *ast.AST) {
	t.Helper()
	g, a, err := TestResolveAST(TestResolveASTInput{
		OpenAPIContents:  []byte(methodOptionsSpec),
		Template:         template,
		AdditionalConfig: &cfg,
	})
	require.NoError(t, err)
	return g, a
}

func methodOptionsSDKOperations(sdk *ast.SDK) []*ast.Operation {
	ops := append([]*ast.Operation{}, sdk.Operations...)
	for _, sub := range sdk.SubSDKs {
		ops = append(ops, methodOptionsSDKOperations(sub)...)
	}
	return ops
}

func methodOptionsOperation(t *testing.T, a *ast.AST, id string) *ast.Operation {
	t.Helper()
	for _, op := range methodOptionsSDKOperations(a.MainSDK) {
		if op.ID == id {
			return op
		}
	}
	require.FailNow(t, "operation not found", id)
	return nil
}

func methodOptionsFieldNames(op *ast.Operation) []string {
	names := make([]string, 0, len(op.Request.Field.Type.Fields))
	for _, field := range op.Request.Field.Type.Fields {
		names = append(names, field.Name)
	}
	return names
}

func hasMethodOptionsFrame(g *Generator) bool {
	for _, typeDef := range g.subsystem.Register.AllTypes() {
		for _, frame := range typeDef.ContextStack {
			if frame.Type == ast.ContextTypeRequestResponse && frame.Identifier == "options" {
				return true
			}
		}
	}
	return false
}

func TestCsharpV2MethodOptionsTargetSetup(t *testing.T) {
	for template, target := range map[string]string{
		"csharp":       "csharp",
		"csharpv2":     "csharp",
		"typescriptv2": "typescript",
		"pythonv2":     "python",
	} {
		t.Run(template, func(t *testing.T) {
			g, _ := resolveMethodOptionsAST(t, template, map[string]any{})
			assert.Equal(t, target, g.target.Target)
			assert.Equal(t, template, g.target.Template)
		})
	}
}

func TestCsharpV2MethodOptionsParamsObject(t *testing.T) {
	for name, cfg := range map[string]map[string]any{
		"missing":       {"maxMethodParams": 100},
		"empty":         {"methodSignature": "", "maxMethodParams": 100},
		"params-object": {"methodSignature": "params-object", "maxMethodParams": 100},
	} {
		t.Run(name, func(t *testing.T) {
			_, a := resolveMethodOptionsAST(t, "csharpv2", cfg)

			ops := methodOptionsSDKOperations(a.MainSDK)
			require.Len(t, ops, 4)
			requestLocation := methodOptionsOperation(t, a, "putWidget").Request.Field.Type.OutputLocation
			require.NotEmpty(t, requestLocation)
			for _, op := range ops {
				require.NotNil(t, op.MethodOptions, op.ID)
				assert.Equal(t, requestLocation, op.MethodOptions.OutputLocation, op.ID)
				if op.Request != nil {
					assert.Equal(t, "none", op.Arguments.Flattening, op.ID)
				}
			}

			assert.ElementsMatch(t,
				[]string{"id", "security", "security_param", "body"},
				methodOptionsFieldNames(methodOptionsOperation(t, a, "putWidget")))

			for webhooks := range a.Webhooks.Values() {
				for _, op := range webhooks {
					assert.Nil(t, op.MethodOptions, op.ID)
				}
			}
		})
	}
}

func TestCsharpV2MethodOptionsPositional(t *testing.T) {
	_, a := resolveMethodOptionsAST(t, "csharpv2", map[string]any{"methodSignature": "positional", "maxMethodParams": 100})

	for _, op := range methodOptionsSDKOperations(a.MainSDK) {
		assert.Nil(t, op.MethodOptions, op.ID)
	}
	put := methodOptionsOperation(t, a, "putWidget")
	assert.NotEqual(t, "none", put.Arguments.Flattening)
	assert.NotElementsMatch(t,
		[]string{"id", "security", "security_param", "body"},
		methodOptionsFieldNames(put))
}

func TestCsharpV2MethodOptionsOtherTemplates(t *testing.T) {
	for _, template := range []string{"csharp", "typescriptv2", "pythonv2"} {
		t.Run(template, func(t *testing.T) {
			g, a := resolveMethodOptionsAST(t, template, map[string]any{})
			for _, op := range methodOptionsSDKOperations(a.MainSDK) {
				assert.Nil(t, op.MethodOptions, op.ID)
			}
			assert.False(t, hasMethodOptionsFrame(g))
		})
	}
}
