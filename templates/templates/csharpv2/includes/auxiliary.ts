function templateAuxiliaryFile(data: any, filePath: string, outPath: string) {
  let outFile = templateStringInput(`auxPath:${outPath}`, outPath, data);
  if (outFile.trim().length == 0) {
    return;
  }

  if (filePath.endsWith(".stmpl")) {
    outFile = outFile.replace(".stmpl", "");
    templateFile(filePath, outFile, context.Global);
  } else {
    copy(filePath, outFile);
  }
}

function templateAuxiliarySourceDir(data: any, sourceDir: string) {
  getDirectoryFiles(sourceDir).map((f) => {
    if (f.includes("/Utils/Sse/") && !isFeatureUsed("serverEvents")) {
      return;
    }
    templateAuxiliaryFile(data, f, f.replace(`${sourceDir}/`, ""));
  });
}

// @ts-ignore
function templateAuxiliaryFiles(data: any, _unused: string) {
  templateAuxiliarySourceDir(data, "auxiliary/v2");
  templateFile("auxiliary/global.json.stmpl", "global.json", context.Global);

  // AOT-safe Utils cherry picked from csharp v1 templates
  const v1UtilsFiles: [string, string][] = [
    ["{{getDefaultHttpClient}}", getDefaultHttpClient()],
  ];

  [
    "Constants",
    "IOpenEnum",
    "Retries/RetryConfig",
    "Retries/BackoffStrategy",
    "Retries/Retries",
  ].map((f) => v1UtilsFiles.push([f, f]));

  if (isFeatureUsed("serverEvents")) {
    ["Sse/SseEvent", "Sse/SseParseException", "Sse/SseStreamParser"].map((f) =>
      v1UtilsFiles.push([f, f]),
    );
  }

  const v1Utils = `auxiliary/{{ getSDKTopLevelFolder }}/Utils`;
  const sdkFolder = getSDKTopLevelFolder();
  for (const [src, out] of v1UtilsFiles) {
    templateFile(
      `${v1Utils}/${src}.cs.stmpl`,
      `${sdkFolder}/Utils/${out}.cs`,
      context.Global,
    );
  }

  const v1Errors = `auxiliary/{{ getSDKTopLevelFolder }}/{{getErrorsLocation}}`;
  [
    "{{getBaseErrorClassName}}",
    "{{getDefaultErrorClassName}}",
    "ResponseValidationException",
  ].map((f) =>
    templateAuxiliaryFile(
      data,
      `${v1Errors}/${f}.cs.stmpl`,
      `{{getModelsTopLevelFolder}}/{{getErrorsLocation}}/${f}.cs.stmpl`,
    ),
  );

  templateFile(
    `${v1Utils}/OptionalNullable.cs.stmpl`,
    `${getModelsTopLevelFolder()}/OptionalNullable.cs`,
    context.Global,
  );

  if (hasAnyOpenUnion()) {
    templateFile(
      `${v1Utils}/IOpenUnion.cs.stmpl`,
      `${getModelsTopLevelFolder()}/IOpenUnion.cs`,
      context.Global,
    );
  }

  if (
    isNetstandard2() &&
    (hasAnyNullableUnionImplicitConversion() || hasAnyOpenStringEnum())
  ) {
    templateFile(
      `${v1Utils}/NotNullIfNotNullAttribute.cs.stmpl`,
      `${getModelsTopLevelFolder()}/NotNullIfNotNullAttribute.cs`,
      context.Global,
    );
  }
}

function hasAnyOpenStringEnum(): boolean {
  for (const [, models] of sequencedMapEntries(
    context.Global.AST.BucketedTypes,
  )) {
    for (const [, types] of sequencedMapEntries(models)) {
      for (const t of types) {
        if (
          t.Type == "enum" &&
          t.Enum?.Open &&
          sanitizeType(t.Enum.Type, false, "") === "string"
        ) {
          return true;
        }
      }
    }
  }
  return false;
}
