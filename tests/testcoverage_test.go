package main

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

func TestLoadTestRecords_CsharpTemplateVersions(t *testing.T) {
	t.Chdir(t.TempDir())

	writeRecord := func(sdkDir, tfm, id string) {
		dir := filepath.Join("testSDKs", sdkDir, "Tests", "bin", "Debug", tfm)
		require.NoError(t, os.MkdirAll(dir, 0o755))
		require.NoError(t, os.WriteFile(filepath.Join(dir, "test-csharp-record.txt"), []byte(id+"\n"), 0o644))
	}

	writeRecord("sdk-csharp-primary-test-report", "net8.0", "v1-primary")
	writeRecord("sdk-csharpv2-primary-test-report", "net8.0", "v2-primary")
	writeRecord("sdk-csharpv2-secondary-test-report", "net10.0", "v2-secondary")

	v1, err := loadTestRecords("csharp")
	require.NoError(t, err)
	assert.Equal(t, map[string]bool{"v1-primary": true}, v1)

	v2, err := loadTestRecords("csharpv2")
	require.NoError(t, err)
	assert.Equal(t, map[string]bool{"v2-primary": true, "v2-secondary": true}, v2)
}
