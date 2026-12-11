// @ts-ignore
/**
 * Wraps `expr` in double braces: {{expr}}.
 *
 * Emits C# `$$"""..."""` interpolations in `.cs.stmpl` files, where a bare
 * `{{expr}}` would parse as a Go template action.
 *
 * Example:
 *   `.stmpl` source:  `namespace {{interp "namespaceName"}};`
 *   Generated output: `namespace {{namespaceName}};`   ← valid C# $$-interpolation
 */
function interp(expr: string): string {
  return `{{${expr}}}`;
}

registerTemplateFunc("interp", interp);
