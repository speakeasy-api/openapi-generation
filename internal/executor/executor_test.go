package executor

import (
	"fmt"
	"io/fs"
	"testing"

	"github.com/stretchr/testify/require"
)

func TestResolveTemplateScriptPrefersPrimaryTemplate(t *testing.T) {
	scriptPath, jsData, err := resolveTemplateScript("csharpv2", "config.ts", templateSourceLoader)
	require.NoError(t, err)
	require.Equal(t, "templates/csharpv2/config.ts", scriptPath)
	require.NotEmpty(t, jsData)
}

func TestResolveTemplateScriptInheritsAbsentScriptFromBaseTemplate(t *testing.T) {
	scriptPath, jsData, err := resolveTemplateScript("csharpv2", "exclusions.ts", templateSourceLoader)
	require.NoError(t, err)
	require.Equal(t, "templates/csharp/exclusions.ts", scriptPath)
	require.NotEmpty(t, jsData)
}

func TestResolveTemplateScriptReportsScriptAbsentFromEveryTemplate(t *testing.T) {
	_, _, err := resolveTemplateScript("csharpv2", "absent.ts", templateSourceLoader)
	require.ErrorIs(t, err, fs.ErrNotExist)
}

func TestResolveTemplateScriptReportsPrimaryScriptCompilationError(t *testing.T) {
	const primaryPath = "templates/csharpv2/config.ts"

	var loaded []string
	load := func(scriptPath string) ([]byte, error) {
		loaded = append(loaded, scriptPath)
		if scriptPath != primaryPath {
			return templateSourceLoader(scriptPath)
		}
		_, err := transformTypeScript(scriptPath+".invalid", []byte("export const = ;"))
		require.Error(t, err)
		return nil, fmt.Errorf("unable to convert TypeScript to JavaScript: %w", err)
	}

	scriptPath, jsData, err := resolveTemplateScript("csharpv2", "config.ts", load)
	require.ErrorContains(t, err, "script compilation failed")
	require.NotErrorIs(t, err, fs.ErrNotExist)
	require.Empty(t, scriptPath)
	require.Nil(t, jsData)
	require.Equal(t, []string{primaryPath}, loaded)
}
