//go:build dotnet

package targetconfig_test

import (
	"bytes"
	"context"
	"fmt"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	generationaccess "github.com/speakeasy-api/generation-context/access"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/generate/snapshots/snaptest"
	"github.com/stretchr/testify/require"
)

var csharpv2GeneratorFamilies = []string{
	"Attributes.AttributeInjector",
	"Security.SecurityGenerator",
	"Union.DiscriminatedUnionGenerator",
	"Union.UndiscriminatedUnionGenerator",
}

// Requires a .NET SDK matching dotnetVersion; run with -tags dotnet.
func TestCsharpv2GeneratorOutputIsFormatted(t *testing.T) {
	spec, err := os.ReadFile(filepath.Join("testdata", "csharpv2-generator-output", "openapi.yaml"))
	require.NoError(t, err)

	cases := []struct {
		name     string
		options  string
		contains []string
	}{
		{
			name:     "strict open unions",
			options:  "\n  forwardCompatibleUnionsByDefault: tagged-and-untagged",
			contains: []string{".CreateUnknown("},
		},
		{
			name:     "lenient closed unions",
			options:  "\n  forwardCompatibleUnionsByDefault: false\n  schemaValidation: lenient",
			contains: []string{"ReadVariant<", "Cannot deserialize JSON null into non-nullable union"},
		},
	}
	shared := []string{
		"return null;",
		`TryGetProperty("radius", out _)`,
		"switch (__af)",
		`$"Basic {auth}"`,
		`__q.Add("key", security.QueryKey);`,
		`request.Headers.Add("cookie", $"session={security.CookieKey}");`,
	}

	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			sdkDir := t.TempDir()
			emitDir := t.TempDir()

			target, _ := snaptest.WriteGenYaml(t, sdkDir, `csharp:
  templateVersion: v2
  packageName: Widgets
  dotnetVersion: net8.0`+tc.options+`
`)

			generator, err := generate.New()
			require.NoError(t, err)
			ctx := generationaccess.WithDirect(context.Background(), generationaccess.ElectAGPL())
			require.Empty(t, generator.Generate(ctx, spec, "openapi.yaml", target, sdkDir, false, false))

			build := exec.Command("dotnet", "build", filepath.Join("src", "Widgets", "Widgets.csproj"), "-nologo",
				"-p:EmitCompilerGeneratedFiles=true", "-p:CompilerGeneratedFilesOutputPath="+emitDir)
			build.Dir = sdkDir
			output, err := build.CombinedOutput()
			require.NoError(t, err, string(output))

			files := map[string][]string{}
			var findings []string
			var emitted strings.Builder
			err = filepath.WalkDir(filepath.Join(emitDir, "Widgets.Generators"), func(path string, d fs.DirEntry, err error) error {
				if err != nil || d.IsDir() || !strings.HasSuffix(path, ".g.cs") {
					return err
				}
				family := strings.TrimPrefix(filepath.Base(filepath.Dir(path)), "Widgets.Generators.")
				files[family] = append(files[family], path)
				source, err := os.ReadFile(path)
				if err != nil {
					return err
				}
				emitted.Write(source)
				for _, finding := range generatedSourceFindings(source) {
					findings = append(findings, filepath.Base(path)+": "+finding)
				}
				return nil
			})
			require.NoError(t, err)

			for _, family := range csharpv2GeneratorFamilies {
				require.NotEmpty(t, files[family], "no output from %s", family)
			}
			require.Empty(t, files["Serialization.SerializationGenerator"])
			require.NotContains(t, emitted.String(), "GenerateSerializer")
			require.NotContains(t, emitted.String(), "SerializationFormat")
			for _, snippet := range append(shared, tc.contains...) {
				require.Contains(t, emitted.String(), snippet, "fixture no longer exercises this generator branch")
			}
			require.Empty(t, findings)

			var templateOutput strings.Builder
			var templateFindings []string
			err = filepath.WalkDir(filepath.Join(sdkDir, "src"), func(path string, d fs.DirEntry, err error) error {
				if err != nil {
					return err
				}
				if d.IsDir() && (d.Name() == "bin" || d.Name() == "obj") {
					return filepath.SkipDir
				}
				if d.IsDir() || !strings.HasSuffix(path, ".cs") {
					return nil
				}
				source, err := os.ReadFile(path)
				if err != nil {
					return err
				}
				templateOutput.Write(source)
				for _, finding := range templateSourceFindings(source) {
					templateFindings = append(templateFindings, filepath.Base(path)+": "+finding)
				}
				return nil
			})
			require.NoError(t, err)
			require.Empty(t, templateFindings)
			for _, snippet := range []string{"implicit operator string(Status value) => value.Value;", `FormSerializer.AddScalar(__form, "text", `} {
				require.Contains(t, templateOutput.String(), snippet, "fixture no longer exercises this template branch")
			}
		})
	}
}

var (
	caseLabel         = regexp.MustCompile(`^(case\b.*|default):$`)
	embeddedStatement = regexp.MustCompile(`^(if|else if|foreach|for|while|using|lock)\b.*\)$`)
)

// generatedSourceFindings reports bytes and layout that differ from 4-space, brace-depth indented C# ending in
// one LF: a BOM, CR, a missing or repeated final LF, whitespace-only lines, consecutive blank lines, blank lines
// after `{` or before `}`, and lines whose indentation does not match their brace depth. Continuation lines
// (inside parentheses or starting with an operator) are not checked.
func generatedSourceFindings(source []byte) []string {
	var findings []string
	if bytes.HasPrefix(source, []byte{0xEF, 0xBB, 0xBF}) {
		findings = append(findings, "UTF-8 BOM")
	}
	if bytes.ContainsRune(source, '\r') {
		findings = append(findings, "CR line ending")
	}
	if !bytes.HasSuffix(source, []byte("\n")) || bytes.HasSuffix(source, []byte("\n\n")) {
		findings = append(findings, "does not end in exactly one LF")
	}

	lines := strings.Split(strings.TrimSuffix(string(source), "\n"), "\n")
	depth, parens := 0, 0
	inComment := false
	caseDepths := map[int]bool{}
	previous, previousCode := "", ""
	for i, line := range lines {
		lineNumber := i + 1
		trimmed := strings.TrimSpace(line)
		if trimmed == "" {
			switch {
			case line != "":
				findings = append(findings, fmt.Sprintf(":%d whitespace-only line", lineNumber))
			case previous == "" && i > 0:
				findings = append(findings, fmt.Sprintf(":%d consecutive blank lines", lineNumber))
			case strings.HasSuffix(previous, "{"):
				findings = append(findings, fmt.Sprintf(":%d blank line after {", lineNumber))
			}
			previous = line
			continue
		}
		if trimmed == "}" && previous == "" && i > 0 {
			findings = append(findings, fmt.Sprintf(":%d blank line before }", lineNumber))
		}

		var code string
		code, inComment = stripLiteralsAndComments(line, inComment)
		code = strings.TrimSpace(code)
		isLabel := caseLabel.MatchString(code)
		for d := range caseDepths {
			if d > depth {
				delete(caseDepths, d)
			}
		}

		expected := depth
		if strings.HasPrefix(code, "}") {
			expected--
		}
		for d := range caseDepths {
			if d < depth {
				expected++
			}
		}
		if caseDepths[depth] && !isLabel && !strings.HasPrefix(code, "}") {
			expected++
		}
		if isLabel {
			caseDepths[depth] = true
		}
		if (embeddedStatement.MatchString(previousCode) || previousCode == "else") && !strings.HasPrefix(code, "{") {
			expected++
		}

		continuation := parens > 0 || strings.HasPrefix(trimmed, "#") || hasAnyPrefix(code, "||", "&&", ".", "=>", "?", ":", "+") ||
			hasAnySuffix(strings.TrimRight(previous, " "), ",", "(", "=", "=>")
		if indent := len(line) - len(strings.TrimLeft(line, " ")); !continuation && indent != 4*expected {
			findings = append(findings, fmt.Sprintf(":%d indented %d, expected %d", lineNumber, indent, 4*expected))
		}

		depth += strings.Count(code, "{") - strings.Count(code, "}")
		parens = max(0, parens+strings.Count(code, "(")-strings.Count(code, ")"))
		previous, previousCode = line, code
	}
	return findings
}

var (
	lowerCasedParameter  = regexp.MustCompile(`\((\w+) (\w+)\) => (\w+)\.`)
	propertyPattern      = regexp.MustCompile(`\{ \w+(\.\w+)* : `)
	emptyPropertyPattern = regexp.MustCompile(`\bis \{\}`)
	splitIsPattern       = regexp.MustCompile(`\bis$`)
	gluedNullableGroup   = regexp.MustCompile(`\)\?\s*\w`)
	nullableTupleMember  = regexp.MustCompile(`^(private|public|internal|protected|static)\b.*\)\? \w+\(`)
)

func TestTemplateSourceFindingsEmptyPropertyPattern(t *testing.T) {
	cases := []struct {
		name     string
		source   string
		findings []string
	}{
		{
			name:     "compact",
			source:   "class A\n{\n    object? F(Entry entry, object value) => entry.Get is {} get ? get(value) : null;\n}\n",
			findings: []string{":3 `is {}` pattern"},
		},
		{
			name:     "split",
			source:   "class A\n{\n    object? F(Entry entry, object value) => entry.Get is\n    {\n    }\n    get ? get(value) : null;\n}\n",
			findings: []string{":3 `is {}` pattern"},
		},
		{
			name:     "glued",
			source:   "class A\n{\n    object? F(Entry entry, object value) => (entry.Get)?get(value) : null;\n}\n",
			findings: []string{":3 `is {}` pattern"},
		},
		{
			name:   "null check",
			source: "class A\n{\n    object? F(Entry entry, object value) => entry.Get != null ? entry.Get(value) : null;\n}\n",
		},
		{
			name:   "nullable tuple member",
			source: "class A\n{\n    private static (string Name, int Index)? Find(string name) => null;\n}\n",
		},
		{
			name:   "raw string",
			source: "class A\n{\n    const string Text = \"\"\"\n        x is {} y\n        \"\"\";\n}\n",
		},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			require.Equal(t, tc.findings, templateSourceFindings([]byte(tc.source)))
		})
	}
}

func templateSourceFindings(source []byte) []string {
	var findings []string
	if !bytes.HasSuffix(source, []byte("\n")) || bytes.HasSuffix(source, []byte("\n\n")) {
		findings = append(findings, "does not end in exactly one LF")
	}
	lines := strings.Split(strings.TrimSuffix(string(source), "\n"), "\n")
	lastCode := len(lines) - 1
	for lastCode > 0 && strings.TrimSpace(lines[lastCode]) == "" {
		lastCode--
	}
	inRawString := false
	for i, line := range lines {
		lineNumber := i + 1
		trimmed := strings.TrimSpace(line)
		previous := ""
		if i > 0 {
			previous = lines[i-1]
		}
		previousTrimmed := strings.TrimSpace(previous)
		if strings.Count(line, `"""`)%2 == 1 {
			inRawString = !inRawString
			continue
		}
		if inRawString {
			continue
		}
		switch {
		case trimmed == "" && line != "":
			findings = append(findings, fmt.Sprintf(":%d whitespace-only line", lineNumber))
		case trimmed == "" && i > 0 && previousTrimmed == "":
			findings = append(findings, fmt.Sprintf(":%d consecutive blank lines", lineNumber))
		case trimmed == "" && strings.HasSuffix(previousTrimmed, "{"):
			findings = append(findings, fmt.Sprintf(":%d blank line after {", lineNumber))
		case i == lastCode && trimmed == "}" && previousTrimmed == "":
			findings = append(findings, fmt.Sprintf(":%d blank line before the final }", lineNumber))
		}
		if m := lowerCasedParameter.FindStringSubmatch(line); m != nil && m[2] == m[3] && m[2] != m[1] && m[2] == strings.ToLower(m[1]) {
			findings = append(findings, fmt.Sprintf(":%d lower-cased class name as parameter", lineNumber))
		}
		next := ""
		if i+1 < len(lines) {
			next = strings.TrimSpace(lines[i+1])
		}
		if emptyPropertyPattern.MatchString(trimmed) || (splitIsPattern.MatchString(trimmed) && next == "{") ||
			(gluedNullableGroup.MatchString(trimmed) && !nullableTupleMember.MatchString(trimmed)) {
			findings = append(findings, fmt.Sprintf(":%d `is {}` pattern", lineNumber))
		}
		if propertyPattern.MatchString(line) {
			findings = append(findings, fmt.Sprintf(":%d property pattern with a space before the colon", lineNumber))
		}
		indent := len(line) - len(strings.TrimLeft(line, " "))
		previousIndent := len(previous) - len(strings.TrimLeft(previous, " "))
		if trimmed != "" && previousTrimmed != "" && !hasAnyPrefix(previousTrimmed, "//", "#") && !strings.HasPrefix(trimmed, "//") &&
			indent > previousIndent+4 {
			findings = append(findings, fmt.Sprintf(":%d indented %d past the previous line", lineNumber, indent-previousIndent))
		}
	}
	return findings
}

// stripLiteralsAndComments blanks string and char literals and drops comments so braces and parentheses
// can be counted. Generated sources have no multi-line literals.
func stripLiteralsAndComments(line string, inComment bool) (string, bool) {
	var out strings.Builder
	for i := 0; i < len(line); {
		if inComment {
			end := strings.Index(line[i:], "*/")
			if end < 0 {
				return out.String(), true
			}
			i += end + 2
			inComment = false
			continue
		}
		switch {
		case strings.HasPrefix(line[i:], "//"):
			return out.String(), false
		case strings.HasPrefix(line[i:], "/*"):
			inComment = true
			i += 2
		case line[i] == '\'':
			j := i + 1
			for j < len(line) && line[j] != '\'' {
				if line[j] == '\\' {
					j++
				}
				j++
			}
			out.WriteString("''")
			i = j + 1
		case line[i] == '"' || ((line[i] == '$' || line[i] == '@') && i+1 < len(line) && strings.ContainsRune(`"$@`, rune(line[i+1]))):
			j := i
			for j < len(line) && (line[j] == '$' || line[j] == '@') {
				j++
			}
			if j >= len(line) || line[j] != '"' {
				out.WriteByte(line[i])
				i++
				continue
			}
			verbatim := strings.Contains(line[i:j], "@")
			k := j + 1
			for k < len(line) {
				if !verbatim && line[k] == '\\' {
					k += 2
					continue
				}
				if line[k] == '"' {
					if verbatim && k+1 < len(line) && line[k+1] == '"' {
						k += 2
						continue
					}
					break
				}
				k++
			}
			out.WriteString(`""`)
			i = k + 1
		default:
			out.WriteByte(line[i])
			i++
		}
	}
	return out.String(), inComment
}

func hasAnyPrefix(s string, prefixes ...string) bool {
	for _, p := range prefixes {
		if strings.HasPrefix(s, p) {
			return true
		}
	}
	return false
}

func hasAnySuffix(s string, suffixes ...string) bool {
	for _, p := range suffixes {
		if strings.HasSuffix(s, p) {
			return true
		}
	}
	return false
}
