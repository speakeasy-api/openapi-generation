const README_SNIPPET_SECTIONS: Record<string, { allowEmpty: boolean }> = {
  usage: { allowEmpty: false },
  security: { allowEmpty: true },
  "global-parameters": { allowEmpty: true },
  eventstream: { allowEmpty: true },
  pagination: { allowEmpty: true },
  server: { allowEmpty: true },
  retries: { allowEmpty: true },
  errors: { allowEmpty: true },
  "http-client": { allowEmpty: true },
};

const README_FENCE_OPEN = /^( *)(`{3,}|~{3,})(.*)$/;
const README_CONTAINED_FENCE_OPEN =
  /^ *(?:(?:>|[-*+]|\d+[.)]) *)+(`{3,}|~{3,})(.*)$/;
const README_CSHARP_INFO = /^(csharp|cs|c#)$/i;
const README_USING_DIRECTIVE =
  /^using (static )?[A-Za-z_][\w.]*( = [\w.<>, ]+)?;$/;
const README_TYPE_DECLARATION =
  /^(public |internal )?((abstract|partial|sealed|static) )*(class|enum|interface|record|struct) /;

// Only one file per project may hold top-level statements: each README block
// (usings, statements, then type declarations) gets its own namespace and method.
function wrapReadmeSnippet(code: string, name: string): string {
  const lines = code.split("\n");
  let bodyStart = 0;
  while (
    bodyStart < lines.length &&
    (lines[bodyStart].trim() === "" ||
      README_USING_DIRECTIVE.test(lines[bodyStart].trim()))
  ) {
    bodyStart++;
  }
  let declarationsStart = bodyStart;
  while (
    declarationsStart < lines.length &&
    !README_TYPE_DECLARATION.test(lines[declarationsStart])
  ) {
    declarationsStart++;
  }

  const statements = lines.slice(bodyStart, declarationsStart).join("\n");
  const returnType = /\bawait\b/.test(statements)
    ? "async System.Threading.Tasks.Task"
    : "void";

  return [
    ...lines.slice(0, bodyStart),
    "#nullable enable",
    `namespace ReadmeSnippets.${name}`,
    "{",
    "internal static class ReadmeSnippet",
    "{",
    `internal static ${returnType} Run()`,
    "{",
    statements,
    "}",
    "}",
    ...lines.slice(declarationsStart),
    "}",
    "",
  ].join("\n");
}

function isCsharpFenceInfo(info: string): boolean {
  return README_CSHARP_INFO.test(info.trim().split(/\s+/)[0]);
}

function extractCsharpBlocks(markdown: string, source: string): string[] {
  const lines = markdown.replace(/\r\n?/g, "\n").split("\n");
  const blocks: string[] = [];
  for (let start = 0; start < lines.length; start++) {
    const contained = README_CONTAINED_FENCE_OPEN.exec(lines[start]);
    if (contained && isCsharpFenceInfo(contained[2])) {
      throw new Error(`${source}: C# fence inside a blockquote or list marker`);
    }
    const open = README_FENCE_OPEN.exec(lines[start]);
    if (!open || (open[2][0] === "`" && open[3].includes("`"))) {
      continue;
    }
    const [, indent, fence, info] = open;
    const closing = new RegExp(`^ *${fence[0]}{${fence.length},}[ \\t]*$`);
    let end = start + 1;
    while (end < lines.length && !closing.test(lines[end])) {
      end++;
    }
    if (isCsharpFenceInfo(info)) {
      if (end === lines.length) {
        throw new Error(`${source}: unterminated C# fence`);
      }
      blocks.push(
        lines
          .slice(start + 1, end)
          .map((line) =>
            line.startsWith(indent) ? line.slice(indent.length) : line,
          )
          .join("\n") + "\n",
      );
    }
    start = end;
  }
  return blocks;
}

function writeReadmeSnippetUnits(
  markdown: string,
  source: string,
  name: string,
  allowEmpty: boolean,
  writtenPaths: Set<string>,
): void {
  const outputDir = context.Global.Config.TestProject.OutputDir;
  const blocks = extractCsharpBlocks(markdown, source);
  if (blocks.length === 0 && !allowEmpty) {
    throw new Error(`${source}: no C# code block extracted`);
  }
  blocks.forEach((code, index) => {
    const unitName = `${name}_${index}`;
    const path = `${outputDir}/Readme/${unitName}.cs`;
    if (writtenPaths.has(path)) {
      throw new Error(`${source}: duplicate testproject unit ${path}`);
    }
    writtenPaths.add(path);
    writeFile(path, wrapReadmeSnippet(code, unitName), 0o644, false);
  });
}

function templateReadmeSnippetUnits(): void {
  const sdk = context.Global.AST.MainSDK;
  const writtenPaths = new Set<string>();

  for (const section of globallyRegisteredReadmeSections) {
    const snippetSection = README_SNIPPET_SECTIONS[section.ID];
    if (!snippetSection || !section.Needed()) {
      continue;
    }
    writeReadmeSnippetUnits(
      section.Content(sdk),
      `README section ${section.ID}`,
      sanitizeClassName(section.ID),
      snippetSection.allowEmpty,
      writtenPaths,
    );
  }

  for (const job of getSDKDocsJobs(sdk)) {
    const { templateFile, context: docContext } = job.Context;
    writeReadmeSnippetUnits(
      templateString(templateFile, docContext),
      job.FileName,
      `Docs${sanitizeClassName(docContext.SDK.Type.Name)}`,
      false,
      writtenPaths,
    );
  }
}
