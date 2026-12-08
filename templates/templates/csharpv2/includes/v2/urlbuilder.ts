function getParamAnnotation(f: FieldDef): ParamAnnotation | null {
  for (const a of f.Annotations) {
    if (a.Type().toString() === "param") return a as ParamAnnotation;
  }
  return null;
}
registerTemplateFunc("getParamAnnotation", getParamAnnotation);

function collectParamFields(
  op: Operation,
  paramType: "pathParam" | "queryParam" | "header",
): Array<{ field: FieldDef; param: ParamAnnotation }> {
  const out: Array<{ field: FieldDef; param: ParamAnnotation }> = [];
  const params = op.Request?.Params;
  if (!params) return out;
  const declared = {
    pathParam: params.PathParams,
    queryParam: params.QueryParams,
    header: params.HeaderParams,
  }[paramType];
  const declaredNames = new Set((declared ?? []).map((d) => d.Field?.Name));
  for (const f of op.Request.Field.Type.Fields ?? []) {
    if (!declaredNames.has(f.Name)) continue;
    const p = getParamAnnotation(f);
    if (p && p.ParamType === paramType) out.push({ field: f, param: p });
  }
  return out;
}

function urlBuilderJsonName(f: FieldDef): string {
  for (const a of f.Annotations) {
    if (a.Type().toString() === "json") {
      return (a as JSONAnnotation).FieldName;
    }
  }
  for (const a of f.Annotations) {
    if (a.Type().toString() === "param") {
      const p = a as ParamAnnotation;
      if (p.Name) return p.Name;
    }
  }
  return f.Name;
}

function urlBuilderObjectFieldsSorted(typeDef: TypeDef): FieldDef[] {
  const fields = [...(typeDef.Fields ?? [])];
  fields.sort((a, b) =>
    urlBuilderJsonName(a).localeCompare(urlBuilderJsonName(b)),
  );
  return fields;
}

function urlBuilderEmitObjectDict(
  dictVar: string,
  sourceExpr: string,
  objType: TypeDef,
): string[] {
  const lines: string[] = [
    `var ${dictVar} = new global::System.Collections.Generic.Dictionary<string, object?>();`,
  ];
  for (const f of urlBuilderObjectFieldsSorted(objType)) {
    const wireName = urlBuilderJsonName(f);
    const escaped = escapeString(wireName);
    const propAccess = wrappedFieldAccess(
      `${sourceExpr}.${sanitizeField(f, objType)}`,
      f,
    );
    const valueExpr = scalarValueExpr(propAccess, f);
    const assign = `${dictVar}["${escaped}"] = ${valueExpr};`;
    if (canFieldBeNull(f)) {
      lines.push(`if (${propAccess} != null) { ${assign} }`);
    } else {
      lines.push(assign);
    }
  }
  return lines;
}

function urlBuilderIsObjectParam(field: FieldDef): boolean {
  return field.Type.Type.toString() === "class";
}

function urlBuilderEmitUnionParam(
  access: string,
  unionType: TypeDef,
  append: (valueExpr: string) => string,
  unknown: (union: string) => string,
  dictVar: string,
  local: () => string,
): string[] {
  const union = local();
  const branches = unionVariants(unionType).map(({ property, variant }) => {
    const variantAccess = `${union}.${property}`;
    let body: string[];
    switch (variant.Type.toString()) {
      case "union":
        body = urlBuilderEmitUnionParam(
          variantAccess,
          variant,
          append,
          unknown,
          dictVar,
          local,
        );
        break;
      case "class":
        body = [
          ...urlBuilderEmitObjectDict(dictVar, variantAccess, variant),
          append(dictVar),
        ];
        break;
      default:
        body = [append(formValueExpr(variantAccess, variant, true))];
    }
    return `if (${variantAccess} != null)
{
${indentString(body.join("\n"), 1)}
}`;
  });
  if (unionType.IsUnionOpen) {
    branches.push(`{
    ${unknown(union)}
}`);
  }
  return [
    `var ${union} = ${access};
if (${union} != null)
{
${indentString(branches.join("\nelse "), 1)}
}`,
  ];
}

// @ts-ignore
function templateBuildURL(op: Operation): string {
  const path = collectParamFields(op, "pathParam");
  const query = collectParamFields(op, "queryParam");
  const utilsNs = getScopeNamespace("utils", true);
  const ub = `global::${utilsNs}.URLBuilder`;
  const reqAccess = isRequestOptional(op.Request) ? "request?." : "request.";

  const opPath = op.Path.split("#", 1)[0];
  const lines: string[] = [];
  if (path.length > 0) {
    lines.push(
      `var __pathParams = new global::System.Collections.Generic.Dictionary<string, string>();`,
    );
  }

  for (const { field, param } of path) {
    const propAccess = `${reqAccess}${sanitizeField(
      field,
      op.Request.Field.Type,
    )}`;
    const style = param.Style || "simple";
    const allowReserved = param.AllowReserved ? ", true" : "";
    const templateAdd = (d: string) =>
      `${ub}.AddPathParam(__pathParams, "${param.Name}", ${d}, "${style}", ${param.Explode}${allowReserved});`;
    if (param.Serialization === "json") {
      lines.push(
        `${ub}.AddPathParamJson(__pathParams, "${
          param.Name
        }", ${propAccess}, ${jsonTypeInfoRef(field.Type)});`,
      );
    } else if (urlBuilderIsObjectParam(field)) {
      const dictVar = "__paramDict";
      const dict = indentString(
        urlBuilderEmitObjectDict(dictVar, propAccess, field.Type).join("\n"),
        1,
      );
      lines.push(
        `if (${propAccess} != null) {
${dict}
    ${templateAdd(dictVar)}
} else {
    ${templateAdd("null")}
}`,
      );
    } else {
      lines.push(templateAdd(scalarValueExpr(propAccess, field)));
    }
  }
  const omitWhenEmpty = path
    .filter(({ field }) => field.Default?.Value === "")
    .map(({ param }) => `, "${escapeString(param.Name)}"`)
    .join("");
  const base = `global::${utilsNs}.Utilities.RemoveSuffix(baseUrl, "/")`;
  lines.push(
    path.length > 0
      ? `var urlString = ${base} + ${ub}.ExpandPath("${opPath}", __pathParams${omitWhenEmpty});`
      : `var urlString = ${base} + "${opPath}";`,
  );

  if (query.length > 0) {
    const allowEmptyByField = new Map<string, boolean>();
    for (const qp of op.Request?.Params?.QueryParams ?? []) {
      if (qp.Field?.Name)
        allowEmptyByField.set(qp.Field.Name, qp.AllowEmptyValue);
    }
    lines.push(
      `var __qs = new global::System.Collections.Generic.List<string>();`,
    );
    let queryUnions = 0;
    for (const { field, param } of query) {
      const propAccess = `${reqAccess}${sanitizeField(
        field,
        op.Request.Field.Type,
      )}`;
      const style = param.Style || "form";
      const allowEmpty = allowEmptyByField.get(field.Name) ? "true" : "false";
      const allowReserved = param.AllowReserved ? ", true" : "";
      const templateAppend = (d: string) =>
        `${ub}.AppendQueryParam(__qs, "${param.Name}", ${d}, "${style}", ${param.Explode}, ${allowEmpty}${allowReserved});`;
      if (param.Serialization === "json") {
        lines.push(
          `${ub}.AppendQueryParamJson(__qs, "${
            param.Name
          }", ${propAccess}, ${jsonTypeInfoRef(field.Type)});`,
        );
      } else if (urlBuilderIsObjectParam(field)) {
        const dictVar = "__paramDict";
        const dict = indentString(
          urlBuilderEmitObjectDict(dictVar, propAccess, field.Type).join("\n"),
          1,
        );
        lines.push(
          `if (${propAccess} != null) {
${dict}
    ${templateAppend(dictVar)}
}`,
        );
      } else if (isUnionType(field.Type)) {
        lines.push(
          ...urlBuilderEmitUnionParam(
            propAccess,
            field.Type,
            templateAppend,
            (union) =>
              style === "deepObject"
                ? `throw new global::System.ArgumentException("Query parameter '${escapeString(
                    param.Name,
                  )}' holds an unknown union value, which style deepObject cannot serialize.");`
                : templateAppend(unknownPrimitiveExpr(union)),
            "__paramDict",
            () => `__queryUnion${queryUnions++}`,
          ),
        );
      } else {
        lines.push(
          templateAppend(
            formValueExpr(
              propAccess,
              field.Type,
              field.Nullable || field.Optional,
            ),
          ),
        );
      }
    }
    lines.push(`urlString = ${ub}.Finalize(urlString, __qs);`);
  }

  return lines.join("\n            ");
}

unregisterTemplateFunc("templateBuildURL");
registerTemplateFunc("templateBuildURL", templateBuildURL);

// @ts-ignore
function templateApplyHeaders(op: Operation): string {
  const headers = collectParamFields(op, "header");
  if (headers.length === 0) return "";
  const utilsNs = getScopeNamespace("utils", true);
  const ub = `global::${utilsNs}.URLBuilder`;
  const reqAccess = isRequestOptional(op.Request) ? "request?." : "request.";

  const lines: string[] = [];
  let headerUnions = 0;
  for (const { field, param } of headers) {
    const propAccess = `${reqAccess}${sanitizeField(
      field,
      op.Request.Field.Type,
    )}`;
    const style = param.Style || "simple";
    const templateAppend = (d: string) =>
      `${ub}.AppendHeader(httpRequest, "${param.Name}", ${d}, "${style}", ${param.Explode});`;
    if (urlBuilderIsObjectParam(field)) {
      const dictVar = "__hdrDict";
      const dict = indentString(
        urlBuilderEmitObjectDict(dictVar, propAccess, field.Type).join("\n"),
        1,
      );
      lines.push(
        `if (${propAccess} != null) {
${dict}
    ${templateAppend(dictVar)}
}`,
      );
    } else if (isUnionType(field.Type)) {
      lines.push(
        ...urlBuilderEmitUnionParam(
          propAccess,
          field.Type,
          templateAppend,
          (union) => templateAppend(unknownPrimitiveExpr(union)),
          "__hdrDict",
          () => `__headerUnion${headerUnions++}`,
        ),
      );
    } else {
      lines.push(
        templateAppend(
          formValueExpr(
            propAccess,
            field.Type,
            field.Nullable || field.Optional,
          ),
        ),
      );
    }
  }
  return lines.join("\n            ");
}

unregisterTemplateFunc("templateApplyHeaders");
registerTemplateFunc("templateApplyHeaders", templateApplyHeaders);
