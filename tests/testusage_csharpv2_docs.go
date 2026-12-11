package main

import (
	"fmt"
	"html"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
)

// Global usings of an SDK-style console project with ImplicitUsings enabled.
var csharpImplicitUsings = []string{
	"System",
	"System.Collections.Generic",
	"System.IO",
	"System.Linq",
	"System.Net.Http",
	"System.Threading",
	"System.Threading.Tasks",
}

var (
	csharpDocFenceRegex       = regexp.MustCompile("^ {0,3}(`{3,}|~{3,})(.*)$")
	csharpDocSectionRegex     = regexp.MustCompile(`^## (.+?)\s*$`)
	csharpDocSignatureRegex   = regexp.MustCompile(`^public static (\S+) (\w+)\((.+) \w+\)$`)
	csharpSourceUsingRegex    = regexp.MustCompile(`(?m)^\s*(using (?:global::)?[A-Za-z_][\w.]*( = [\w.<>, ]+)?;)\s*$`)
	csharpSourceNamespaceRgx  = regexp.MustCompile(`(?m)^namespace ([\w.]+)`)
	csharpXMLCodeExampleRegex = regexp.MustCompile(`(?s)/// <code>\n(.*?)\s*/// </code>`)
	csharpXMLCommentPrefix    = regexp.MustCompile(`(?m)^\s*/// ?`)
)

// Snippets compile with the implicit usings of a console project; factory signatures compile as method group
// conversions inside the union's namespace.
func writeCsharpDocsChecks(testUsagePath, sdkDir, projectDir string) {
	sources := collectCsharpSources(projectDir)
	docsDir := filepath.Join(sdkDir, "docs")

	snippets, signatures := 0, 0
	err := filepath.Walk(docsDir, func(path string, info os.FileInfo, err error) error {
		if err != nil {
			return err
		}
		if info.IsDir() {
			if path == filepath.Join(docsDir, "sdks") {
				return filepath.SkipDir
			}
			return nil
		}
		if filepath.Ext(path) != ".md" {
			return nil
		}

		data, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		docName, _ := filepath.Rel(docsDir, strings.TrimSuffix(path, ".md"))
		text := strings.ReplaceAll(string(data), "\r\n", "\n")
		suffix, finalSection := csharpDocTemplateSuffix(strings.Split(text, "\n"))
		page := collectCsharpDocPage(suffix)

		docSnippets, docSignatures := 0, 0
		for _, block := range page.blocks {
			code := strings.TrimSpace(block.code)
			switch block.section {
			case "Example Usage":
				writeCsharpDocSnippet(testUsagePath, snippets+docSnippets, docName, code)
				docSnippets++
			case "Supported Types":
				signature := csharpDocSignatureRegex.FindStringSubmatch(code)
				if signature == nil {
					panic(fmt.Errorf("%s: unrecognized factory signature in Supported Types:\n%s", path, code))
				}
				writeCsharpDocSignatureCheck(testUsagePath, signatures+docSignatures, docName, sources, signature)
				docSignatures++
			default:
				panic(fmt.Errorf("%s: C# block in the %q section:\n%s", path, block.section, code))
			}
		}
		if finalSection == "Values" && (page.sectionBlocks["Example Usage"] != 1 || page.sectionText["Example Usage"] != 0) {
			panic(fmt.Errorf("%s: Values section without a single C# snippet under Example Usage before it", path))
		}
		if finalSection == "Supported Types" && docSignatures == 0 {
			panic(fmt.Errorf("%s: Supported Types section without a factory signature", path))
		}
		snippets += docSnippets
		signatures += docSignatures
		return nil
	})
	if err != nil {
		panic(fmt.Errorf("could not collect the model docs in %s: %w", docsDir, err))
	}

	if snippets == 0 || signatures == 0 {
		panic(fmt.Errorf("model docs in %s: %d C# snippet(s), %d factory signature(s)", docsDir, snippets, signatures))
	}

	writeCsharpXMLCodeExample(testUsagePath, sources)
	logger.Debug(fmt.Sprintf("Compiling %d model doc snippet(s), %d factory signature(s) and the JsonSerialization example", snippets, signatures))
}

type csharpDocBlock struct {
	code    string
	section string
}

type csharpDocPage struct {
	blocks        []csharpDocBlock
	sectionBlocks map[string]int
	sectionText   map[string]int
}

var csharpDocFinalSections = map[string]*regexp.Regexp{
	"Fields":          regexp.MustCompile("^(\\| Field +\\||These are the fields of `)"),
	"Values":          regexp.MustCompile(`^\| Name +\| Value +\|`),
	"Supported Types": regexp.MustCompile("^Create a `"),
}

// A model page emits the schema description verbatim, then the template-owned sections: an enum's Example Usage and
// Values, a union's Supported Types or an object's Fields. The suffix starts at the last final-section heading whose
// next line has the template's shape, extended back to the Example Usage heading for an enum.
func csharpDocTemplateSuffix(lines []string) ([]string, string) {
	for i := len(lines) - 1; i >= 0; i-- {
		heading := csharpDocSectionRegex.FindStringSubmatch(lines[i])
		if heading == nil {
			continue
		}
		shape, ok := csharpDocFinalSections[heading[1]]
		next := i + 1
		for next < len(lines) && strings.TrimSpace(lines[next]) == "" {
			next++
		}
		if !ok || next == len(lines) || !shape.MatchString(lines[next]) {
			continue
		}
		if heading[1] == "Values" {
			for j := i - 1; j >= 0; j-- {
				if strings.TrimSpace(lines[j]) == "## Example Usage" {
					return lines[j:], heading[1]
				}
			}
		}
		return lines[i:], heading[1]
	}
	return nil, ""
}

// Fenced code blocks follow CommonMark: the info string's first word selects the language, a backtick fence's info
// string has no backticks, the closing fence repeats the opening character at least as often, and an unclosed fence
// runs to the end of the document.
func collectCsharpDocPage(lines []string) csharpDocPage {
	page := csharpDocPage{sectionBlocks: map[string]int{}, sectionText: map[string]int{}}
	section := ""
	for i := 0; i < len(lines); i++ {
		if heading := csharpDocSectionRegex.FindStringSubmatch(lines[i]); heading != nil {
			section = heading[1]
			continue
		}
		open := csharpDocFenceRegex.FindStringSubmatch(lines[i])
		if open == nil || (open[1][0] == '`' && strings.Contains(open[2], "`")) {
			if strings.TrimSpace(lines[i]) != "" {
				page.sectionText[section]++
			}
			continue
		}
		closing := regexp.MustCompile("^ {0,3}" + regexp.QuoteMeta(open[1][:1]) + "{" + strconv.Itoa(len(open[1])) + ",}[ \t]*$")
		var body []string
		for i++; i < len(lines) && !closing.MatchString(lines[i]); i++ {
			body = append(body, lines[i])
		}
		language := ""
		if fields := strings.Fields(open[2]); len(fields) > 0 {
			language = strings.ToLower(fields[0])
		}
		switch language {
		case "csharp", "cs", "c#":
			page.blocks = append(page.blocks, csharpDocBlock{code: strings.Join(body, "\n"), section: section})
			page.sectionBlocks[section]++
		}
	}
	return page
}

func collectCsharpSources(projectDir string) map[string][]string {
	sources := map[string][]string{}
	err := filepath.Walk(projectDir, func(path string, info os.FileInfo, err error) error {
		if err != nil {
			return err
		}
		if info.IsDir() && (info.Name() == "bin" || info.Name() == "obj") {
			return filepath.SkipDir
		}
		if !info.IsDir() && filepath.Ext(path) == ".cs" {
			name := strings.TrimSuffix(info.Name(), ".cs")
			sources[name] = append(sources[name], path)
		}
		return nil
	})
	if err != nil {
		panic(fmt.Errorf("could not collect the C# sources in %s: %w", projectDir, err))
	}
	return sources
}

func csharpDocCheckFile(testUsagePath, kind string, index int) string {
	return fmt.Sprintf("%s/%s", testUsagePath, getOutputFile("csharpv2", fmt.Sprintf("Docs%s%d", kind, index)))
}

func writeCsharpDocSnippet(testUsagePath string, index int, docName, code string) {
	usings := map[string]bool{}
	var header strings.Builder
	for _, namespace := range csharpImplicitUsings {
		usings["using "+namespace+";"] = true
		fmt.Fprintf(&header, "using %s;\n", namespace)
	}

	lines := strings.Split(code, "\n")
	bodyStart := 0
	for ; bodyStart < len(lines); bodyStart++ {
		line := strings.TrimSpace(lines[bodyStart])
		if line != "" && !csharpUsingDirectiveRegex.MatchString(line) {
			break
		}
		if line != "" && !usings[line] {
			usings[line] = true
			header.WriteString(line + "\n")
		}
	}

	var check strings.Builder
	fmt.Fprintf(&check, "// %s\n#pragma warning disable CS0219, CS0618\n%s", docName, header.String())
	fmt.Fprintf(&check, "\ninternal static class DocsSnippet%d\n{\n    internal static void Run()\n    {\n", index)
	check.WriteString(strings.Join(lines[bodyStart:], "\n"))
	check.WriteString("\n    }\n}\n")
	writeExampleCode(csharpDocCheckFile(testUsagePath, "Snippet", index), check.String())
}

func writeCsharpDocSignatureCheck(testUsagePath string, index int, docName string, sources map[string][]string, signature []string) {
	returnType, method, paramType := signature[1], signature[2], signature[3]
	source := findCsharpDocSource(docName, returnType, sources)
	data, err := os.ReadFile(source)
	if err != nil {
		panic(err)
	}
	namespace := csharpSourceNamespaceRgx.FindStringSubmatch(string(data))
	if namespace == nil {
		panic(fmt.Errorf("no namespace in %s", source))
	}

	var check strings.Builder
	fmt.Fprintf(&check, "// %s\n#pragma warning disable CS0618\nnamespace %s\n{\n", docName, namespace[1])
	for _, using := range csharpSourceUsingRegex.FindAllStringSubmatch(string(data), -1) {
		fmt.Fprintf(&check, "    %s\n", using[1])
	}
	fmt.Fprintf(&check, "\n    internal static class DocsSignature%d\n    {\n", index)
	fmt.Fprintf(&check, "        internal static void Check() => _ = (global::System.Func<%s, %s>)%s.%s;\n", paramType, returnType, returnType, method)
	check.WriteString("    }\n}\n")
	writeExampleCode(csharpDocCheckFile(testUsagePath, "Signature", index), check.String())
}

// Model docs mirror the model folders, so the source whose path ends with the doc's path wins over a namesake.
func findCsharpDocSource(docName, className string, sources map[string][]string) string {
	candidates := sources[className]
	suffix := string(filepath.Separator) + filepath.Join(filepath.Dir(docName), className+".cs")
	for _, candidate := range candidates {
		if strings.HasSuffix(candidate, suffix) {
			return candidate
		}
	}
	if len(candidates) == 1 {
		return candidates[0]
	}
	panic(fmt.Errorf("cannot resolve the source of %s documented in %s: %v", className, docName, candidates))
}

func writeCsharpXMLCodeExample(testUsagePath string, sources map[string][]string) {
	paths := sources["JsonSerialization"]
	if len(paths) != 1 {
		panic(fmt.Errorf("expected one JsonSerialization.cs, found %v", paths))
	}
	data, err := os.ReadFile(paths[0])
	if err != nil {
		panic(err)
	}
	namespace := csharpSourceNamespaceRgx.FindStringSubmatch(string(data))
	example := csharpXMLCodeExampleRegex.FindStringSubmatch(string(data))
	if namespace == nil || example == nil {
		panic(fmt.Errorf("no namespace or <code> example in %s", paths[0]))
	}
	code := html.UnescapeString(csharpXMLCommentPrefix.ReplaceAllString(example[1], ""))

	writeExampleCode(csharpDocCheckFile(testUsagePath, "JsonSerializationExample", 0), fmt.Sprintf(`using System;
using System.Text.Json;
using System.Text.Json.Serialization;
using System.Text.Json.Serialization.Metadata;
using %s;

public sealed class DocsApplicationModel
{
    public string? Name { get; set; }
}

[JsonSerializable(typeof(DocsApplicationModel))]
internal partial class AppJsonContext : JsonSerializerContext
{
}

internal static class DocsJsonSerializationExample
{
    [System.Runtime.CompilerServices.ModuleInitializer]
    internal static void Run()
    {
%s

        var info = (JsonTypeInfo<DocsApplicationModel>)options.GetTypeInfo(typeof(DocsApplicationModel));
        var json = JsonSerializer.Serialize(new DocsApplicationModel { Name = "n" }, info);
        if (json != "{\"Name\":\"n\"}")
        {
            throw new InvalidOperationException("JsonSerialization example: " + json);
        }
    }
}
`, namespace[1], code))
}
