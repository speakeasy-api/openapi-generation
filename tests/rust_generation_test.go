package main

import (
	"os"
	"os/exec"
	"path/filepath"
	"testing"
	"time"

	generationaccess "github.com/speakeasy-api/generation-context/access"
	"github.com/speakeasy-api/openapi-generation/v2/internal/generate"
	"github.com/speakeasy-api/speakeasy-client-sdk-go/v3/pkg/models/shared"
	"github.com/stretchr/testify/require"
)

func TestRustFreeAccountBuild(t *testing.T) {
	if _, err := exec.LookPath("cargo"); err != nil {
		t.Skip("requires Cargo")
	}
	const spec = `openapi: 3.0.3
info:
  title: Items
  version: 1.0.0
  description: 'Clone an item for $5.'
servers:
  - url: https://example.invalid
paths:
  /items/{id}/clone:
    post:
      operationId: clone
      tags: [items]
      parameters:
        - name: id
          in: path
          required: true
          schema: {type: string}
      requestBody:
        content:
          application/json:
            schema: {type: string, nullable: true}
      responses:
        '204': {description: Cloned}
`
	createdAt := time.Date(2025, 1, 1, 0, 0, 0, 0, time.UTC)
	ctx, err := generationaccess.WithAuthenticated(t.Context(), generationaccess.AuthenticatedInfo{
		AccountType:        shared.AccountTypeFree,
		WorkspaceCreatedAt: &createdAt,
		WorkspaceID:        "test-workspace",
		GeneratedLicense:   generationaccess.GeneratedLicenseAGPL,
	})
	require.NoError(t, err)

	dir := t.TempDir()
	schema := filepath.Join(dir, "openapi.yaml")
	require.NoError(t, os.WriteFile(schema, []byte(spec), 0o644))
	errs := generate.Generate(ctx, generate.GenerateOptions{Lang: "rust", SchemaPath: schema, OutDir: dir, Logger: logger})
	require.Empty(t, errs)
	require.NoFileExists(t, filepath.Join(dir, "src", "hooks", "registration.rs"))
}
