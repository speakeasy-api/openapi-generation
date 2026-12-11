package changelogs

import (
	"strings"
	"testing"
	"testing/fstest"

	"github.com/stretchr/testify/assert"
	"github.com/stretchr/testify/require"
)

func changelogEntry(header, body string) *fstest.MapFile {
	return &fstest.MapFile{Data: []byte("## " + header + "\n### :bug: Bug Fixes\n- " + body + "\n")}
}

func TestGetFeatureSections_OverlayTemplateVersionCollision(t *testing.T) {
	t.Parallel()

	testCases := map[string]struct {
		baseDate    string
		overlayDate string
	}{
		"base entry newer": {baseDate: "2026-11-20", overlayDate: "2026-11-05"},
		"base entry older": {baseDate: "2026-11-01", overlayDate: "2026-11-05"},
	}

	for name, tc := range testCases {
		t.Run(name, func(t *testing.T) {
			t.Parallel()

			fsys := fstest.MapFS{
				"csharp/unions-1.2.5.md":   changelogEntry("unions: 1.2.5 - 2026-10-01", "base unions 1.2.5"),
				"csharp/unions-1.2.6.md":   changelogEntry("unions: 1.2.6 - "+tc.baseDate, "base unions 1.2.6"),
				"csharpv2/unions-1.2.6.md": changelogEntry("unions: 1.2.6 - "+tc.overlayDate, "overlay unions 1.2.6"),
			}
			target := map[string]string{"unions": "1.2.6"}
			previous := map[string]string{"unions": "1.2.5"}

			base, err := getFeatureSections(fsys, "csharp", target, previous)
			require.NoError(t, err)
			require.Len(t, base, 1)
			assert.Contains(t, base[0], "base unions 1.2.6")

			overlay, err := getFeatureSections(fsys, "csharpv2", target, previous)
			require.NoError(t, err)
			require.Len(t, overlay, 1)
			assert.Contains(t, overlay[0], "overlay unions 1.2.6")

			inherited, err := getFeatureSections(fsys, "csharpv2", map[string]string{"unions": "1.2.5"}, nil)
			require.NoError(t, err)
			require.Len(t, inherited, 1)
			assert.Contains(t, inherited[0], "base unions 1.2.5")
		})
	}
}

func TestGetFeatureSections_OverlayTemplateDivergentBump(t *testing.T) {
	t.Parallel()

	fsys := fstest.MapFS{
		"csharp/unions-1.2.5.md":   changelogEntry("unions: 1.2.5 - 2026-10-01", "base unions 1.2.5"),
		"csharpv2/unions-1.2.6.md": changelogEntry("unions: 1.2.6 - 2026-11-05", "overlay unions 1.2.6"),
		"csharp/unions-1.2.6.md":   changelogEntry("unions: 1.2.6 - 2026-12-01", "shared unions fix"),
		"csharpv2/unions-1.2.7.md": changelogEntry("unions: 1.2.7 - 2026-12-01", "shared unions fix"),
	}

	base, err := getFeatureSections(fsys, "csharp", map[string]string{"unions": "1.2.6"}, map[string]string{"unions": "1.2.5"})
	require.NoError(t, err)
	require.Len(t, base, 1)
	assert.Contains(t, base[0], "## unions: 1.2.6 - 2026-12-01")

	overlay, err := getFeatureSections(fsys, "csharpv2", map[string]string{"unions": "1.2.7"}, map[string]string{"unions": "1.2.6"})
	require.NoError(t, err)
	require.Len(t, overlay, 1)
	assert.Contains(t, overlay[0], "## unions: 1.2.7 - 2026-12-01")

	overlayPrevious, err := getFeatureSections(fsys, "csharpv2", map[string]string{"unions": "1.2.6"}, map[string]string{"unions": "1.2.5"})
	require.NoError(t, err)
	require.Len(t, overlayPrevious, 1)
	assert.Contains(t, overlayPrevious[0], "overlay unions 1.2.6")
}

func TestMustGenerate_OverlayTemplateVersionCollision(t *testing.T) {
	t.Parallel()

	testCases := map[string]struct {
		baseBody         string
		overlayBody      string
		wantBaseForce    bool
		wantOverlayForce bool
	}{
		"force-gen in base entry": {
			baseBody:         "base unions 1.2.6 [force-gen]",
			overlayBody:      "overlay unions 1.2.6",
			wantBaseForce:    true,
			wantOverlayForce: false,
		},
		"force-gen in overlay entry": {
			baseBody:         "base unions 1.2.6",
			overlayBody:      "overlay unions 1.2.6 [force-gen]",
			wantBaseForce:    false,
			wantOverlayForce: true,
		},
	}

	for name, tc := range testCases {
		t.Run(name, func(t *testing.T) {
			t.Parallel()

			fsys := fstest.MapFS{
				"csharp/unions-1.2.5.md":   changelogEntry("unions: 1.2.5 - 2026-10-01", "base unions 1.2.5"),
				"csharp/unions-1.2.6.md":   changelogEntry("unions: 1.2.6 - 2026-11-20", tc.baseBody),
				"csharpv2/unions-1.2.6.md": changelogEntry("unions: 1.2.6 - 2026-11-05", tc.overlayBody),
			}
			target := map[string]string{"unions": "1.2.6"}
			previous := map[string]string{"unions": "1.2.5"}

			gotBase, err := mustGenerate(fsys, "csharp", target, previous)
			require.NoError(t, err)
			assert.Equal(t, tc.wantBaseForce, gotBase)

			gotOverlay, err := mustGenerate(fsys, "csharpv2", target, previous)
			require.NoError(t, err)
			assert.Equal(t, tc.wantOverlayForce, gotOverlay)
		})
	}
}

func TestCompileChangelog_PrefixTemplateVersionsWithoutBaseTemplate(t *testing.T) {
	t.Parallel()

	fsys := fstest.MapFS{
		"typescript/core-1.0.0.md":   changelogEntry("core: 1.0.0 - 2026-10-01", "first typescript core"),
		"typescript/core-1.0.1.md":   changelogEntry("core: 1.0.1 - 2026-11-20", "newer typescript core"),
		"typescriptv2/core-1.0.1.md": changelogEntry("core: 1.0.1 - 2026-11-05", "older typescriptv2 core"),
		"typescriptv2/core-1.0.2.md": changelogEntry("core: 1.0.2 - 2026-12-01", "typescriptv2 core"),
	}

	changelog, err := compileChangelog(fsys, "typescript")
	require.NoError(t, err)
	assert.Equal(t, 4, strings.Count(changelog, "## core: "))

	sections, err := getFeatureSections(fsys, "typescript", map[string]string{"core": "1.0.1"}, map[string]string{"core": "1.0.0"})
	require.NoError(t, err)
	require.Len(t, sections, 1)
	assert.Contains(t, sections[0], "older typescriptv2 core")

	v2Changelog, err := compileChangelog(fsys, "typescriptv2")
	require.NoError(t, err)
	assert.Equal(t, 2, strings.Count(v2Changelog, "## core: "))
	assert.NotContains(t, v2Changelog, "typescript core")
}

func TestGetFeatureSections_OverlayTemplateIgnoresBaseEntriesAboveOwnedVersion(t *testing.T) {
	t.Parallel()

	fsys := fstest.MapFS{
		"csharp/core-3.15.34.md":   changelogEntry("core: 3.15.34 - 2026-10-01", "shared history"),
		"csharp/core-3.15.35.md":   changelogEntry("core: 3.15.35 - 2026-12-10", "csharp 3.15.35"),
		"csharp/core-3.15.36.md":   changelogEntry("core: 3.15.36 - 2026-12-12", "csharp 3.15.36 [force-gen]"),
		"csharpv2/core-3.15.35.md": changelogEntry("core: 3.15.35 - 2026-12-15", "csharpv2 3.15.35"),
	}
	target := map[string]string{"core": "3.15.35"}
	previous := map[string]string{"core": "3.15.34"}

	overlay, err := getFeatureSections(fsys, "csharpv2", target, previous)
	require.NoError(t, err)
	require.Len(t, overlay, 1)
	assert.Contains(t, overlay[0], "csharpv2 3.15.35")

	overlayForce, err := mustGenerate(fsys, "csharpv2", target, previous)
	require.NoError(t, err)
	assert.False(t, overlayForce)

	overlayChangelog, err := compileChangelog(fsys, "csharpv2")
	require.NoError(t, err)
	assert.NotContains(t, overlayChangelog, "csharp 3.15.36")
	assert.Contains(t, overlayChangelog, "shared history")

	inherited, err := getFeatureSections(fsys, "csharpv2", map[string]string{"core": "3.15.34"}, nil)
	require.NoError(t, err)
	require.Len(t, inherited, 1)
	assert.Contains(t, inherited[0], "shared history")

	base, err := getFeatureSections(fsys, "csharp", map[string]string{"core": "3.15.36"}, map[string]string{"core": "3.15.34"})
	require.NoError(t, err)
	require.Len(t, base, 2)
	assert.Contains(t, base[0], "csharp 3.15.36")
	assert.Contains(t, base[1], "csharp 3.15.35")

	baseForce, err := mustGenerate(fsys, "csharp", map[string]string{"core": "3.15.36"}, map[string]string{"core": "3.15.35"})
	require.NoError(t, err)
	assert.True(t, baseForce)
}

func TestCompileChangelog_OverlayTemplateCutoffIsPerFeature(t *testing.T) {
	t.Parallel()

	fsys := fstest.MapFS{
		"csharp/core-1.0.0.md":      changelogEntry("core: 1.0.0 - 2026-10-01", "base core 1.0.0"),
		"csharp/core-1.0.1.md":      changelogEntry("core: 1.0.1 - 2026-11-01", "base core 1.0.1"),
		"csharp/unions-2.0.0.md":    changelogEntry("unions: 2.0.0 - 2026-10-01", "base unions 2.0.0"),
		"csharp/unions-2.0.1.md":    changelogEntry("unions: 2.0.1 - 2026-12-01", "base unions 2.0.1"),
		"csharpv2/core-1.0.2.md":    changelogEntry("core: 1.0.2 - 2026-11-15", "overlay core 1.0.2"),
		"csharp/retries-0.0.9.md":   changelogEntry("retries: 0.0.9 - 2026-12-05", "base retries 0.0.9"),
		"csharpv2/retries-0.0.8.md": changelogEntry("retries: 0.0.8 - 2026-11-20", "overlay retries 0.0.8"),
	}

	changelog, err := compileChangelog(fsys, "csharpv2")
	require.NoError(t, err)
	for _, kept := range []string{"base core 1.0.0", "base core 1.0.1", "overlay core 1.0.2", "base unions 2.0.0", "base unions 2.0.1", "overlay retries 0.0.8"} {
		assert.Contains(t, changelog, kept)
	}
	assert.NotContains(t, changelog, "base retries 0.0.9")

	baseChangelog, err := compileChangelog(fsys, "csharp")
	require.NoError(t, err)
	assert.Equal(t, 5, strings.Count(baseChangelog, "\n### "))
	assert.NotContains(t, baseChangelog, "overlay")
}
