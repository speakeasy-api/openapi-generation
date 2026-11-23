package generate

import (
	"testing"

	"github.com/speakeasy-api/openapi-generation/v2/internal/ast"
	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

func TestCsharpV2UnserializableParamReasonChecksUnionItemMembers(t *testing.T) {
	str := &ast.TypeDef{Type: ast.DataTypeString}
	integer := &ast.TypeDef{Type: ast.DataTypeInteger}
	widget := &ast.TypeDef{Type: ast.DataTypeClass, Fields: []*ast.FieldDef{{Name: "name", Type: str}}}
	union := func(members ...*ast.TypeDef) *ast.TypeDef {
		return &ast.TypeDef{Type: ast.DataTypeUnion, AssociatedTypes: members}
	}
	list := func(item *ast.TypeDef) *ast.TypeDef { return &ast.TypeDef{Type: ast.DataTypeArray, ItemType: item} }
	dict := func(value *ast.TypeDef) *ast.TypeDef { return &ast.TypeDef{Type: ast.DataTypeMap, ItemType: value} }

	scalarUnion := union(str, integer)
	objectUnion := union(str, widget)
	listUnion := union(str, list(integer))
	discriminated := &ast.TypeDef{
		Type: ast.DataTypeUnion,
		Discriminator: &ast.Discriminator{
			TypePropertyName: "kind",
			Mapping:          ast.DiscriminatorMappings{{Name: "widget", Type: widget}},
		},
	}

	const (
		formReason = "style form list items, map values and object properties must be scalars"
		deepReason = "style deepObject values must be scalars or lists of scalars"
	)
	cases := []struct {
		name   string
		typ    *ast.TypeDef
		style  string
		reason string
	}{
		{"form list of scalar unions", list(scalarUnion), "form", ""},
		{"form list of nested scalar unions", list(union(scalarUnion, str)), "form", ""},
		{"form list of unions with an object member", list(objectUnion), "form", formReason},
		{"form list of unions with a list member", list(listUnion), "form", formReason},
		{"form list of nested unions with an object member", list(union(str, objectUnion)), "form", formReason},
		{"form list of discriminated unions", list(discriminated), "form", formReason},
		{"simple list of unions with an object member", list(objectUnion), "simple", "style simple list items, map values and object properties must be scalars"},
		{"deepObject map of scalar unions", dict(scalarUnion), "deepObject", ""},
		{"deepObject map of unions with an object member", dict(objectUnion), "deepObject", deepReason},
		{"deepObject map of unions with a list member", dict(listUnion), "deepObject", deepReason},
		{"form union with an object member", objectUnion, "form", ""},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.reason, csharpV2UnserializableParamReason(tc.typ, tc.style))
		})
	}
}

func TestCsharpV2UnserializableParamReasonRejectsCyclicUnions(t *testing.T) {
	str := &ast.TypeDef{Type: ast.DataTypeString}
	integer := &ast.TypeDef{Type: ast.DataTypeInteger}
	list := func(item *ast.TypeDef) *ast.TypeDef { return &ast.TypeDef{Type: ast.DataTypeArray, ItemType: item} }
	dict := func(value *ast.TypeDef) *ast.TypeDef { return &ast.TypeDef{Type: ast.DataTypeMap, ItemType: value} }

	self := &ast.TypeDef{Type: ast.DataTypeUnion}
	self.AssociatedTypes = []*ast.TypeDef{str, self}

	unionA := &ast.TypeDef{Type: ast.DataTypeUnion}
	unionB := &ast.TypeDef{Type: ast.DataTypeUnion, AssociatedTypes: []*ast.TypeDef{integer, unionA}}
	unionA.AssociatedTypes = []*ast.TypeDef{str, unionB}

	discriminated := &ast.TypeDef{Type: ast.DataTypeUnion}
	discriminated.Discriminator = &ast.Discriminator{
		TypePropertyName: "kind",
		Mapping:          ast.DiscriminatorMappings{{Name: "loop", Type: discriminated}},
	}

	scalarUnion := &ast.TypeDef{Type: ast.DataTypeUnion, AssociatedTypes: []*ast.TypeDef{str, integer}}
	repeated := &ast.TypeDef{Type: ast.DataTypeUnion, AssociatedTypes: []*ast.TypeDef{scalarUnion, scalarUnion}}

	const (
		formReason = "style form list items, map values and object properties must be scalars"
		deepReason = "style deepObject values must be scalars or lists of scalars"
	)
	cases := []struct {
		name   string
		typ    *ast.TypeDef
		style  string
		reason string
	}{
		{"form self-referencing union", self, "form", formReason},
		{"form mutually recursive unions", unionA, "form", formReason},
		{"form list of self-referencing unions", list(self), "form", formReason},
		{"form list of mutually recursive unions", list(unionA), "form", formReason},
		{"simple list of mutually recursive unions", list(unionB), "simple", "style simple list items, map values and object properties must be scalars"},
		{"deepObject map of self-referencing unions", dict(self), "deepObject", deepReason},
		{"deepObject map of mutually recursive unions", dict(unionA), "deepObject", deepReason},
		{"form list of a discriminated union mapping to itself", list(discriminated), "form", formReason},
		{"form list of a union repeating an acyclic member", list(repeated), "form", ""},
		{"deepObject map of a union repeating an acyclic member", dict(repeated), "deepObject", ""},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			assert.Equal(t, tc.reason, csharpV2UnserializableParamReason(tc.typ, tc.style))
		})
	}
}

const cyclicUnionParamSpec = `openapi: 3.1.0
info:
  title: Cyclic union parameters
  version: 1.0.0
servers:
  - url: https://api.example.com
paths:
  /health:
    get:
      operationId: getHealth
      parameters:
        - name: filter
          in: query
          style: deepObject
          explode: true
          schema:
            type: object
            additionalProperties:
              type: string
      responses:
        "204":
          description: OK
  /probe:
    get:
      operationId: probe
      parameters:
        - name: q
          in: query
          style: deepObject
          explode: true
          schema:
            type: object
            additionalProperties:
              $ref: "#/components/schemas/UnionA"
      responses:
        "204":
          description: OK
components:
  schemas:
    UnionA:
      oneOf:
        - type: string
        - $ref: "#/components/schemas/UnionB"
    UnionB:
      oneOf:
        - type: integer
        - $ref: "#/components/schemas/UnionA"
`

func TestCsharpV2SkipsDeepObjectMapOfCyclicUnions(t *testing.T) {
	g, a, err := TestResolveAST(TestResolveASTInput{
		OpenAPIContents: []byte(cyclicUnionParamSpec),
		Template:        "csharpv2",
	})
	require.NoError(t, err)

	ops := methodOptionsSDKOperations(a.MainSDK)
	ids := make([]string, 0, len(ops))
	for _, op := range ops {
		ids = append(ids, op.ID)
	}
	assert.Equal(t, []string{"getHealth"}, ids)

	var unionA *ast.TypeDef
	for _, typeDef := range g.subsystem.Register.AllTypes() {
		if typeDef.Type == ast.DataTypeUnion && typeDef.Name == "UnionA" {
			unionA = typeDef
		}
	}
	require.NotNil(t, unionA)
	assert.Equal(t,
		"style deepObject values must be scalars or lists of scalars",
		csharpV2UnserializableParamReason(&ast.TypeDef{Type: ast.DataTypeMap, ItemType: unionA}, "deepObject"))
}
