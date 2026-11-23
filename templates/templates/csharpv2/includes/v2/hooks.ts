function templateClientCredentialsTokenDeserializeV2(): string {
  return "global::System.Text.Json.JsonSerializer.Deserialize(responseBody, ClientCredentialsHookJsonContext.Default.TokenResponse)";
}

unregisterTemplateFunc("templateClientCredentialsTokenDeserialize");
registerTemplateFunc(
  "templateClientCredentialsTokenDeserialize",
  templateClientCredentialsTokenDeserializeV2,
);

function templateClientCredentialsHookContextV2(): string {
  const converters = [...getJsonContextConverters(), "ExpiresInJsonConverter"]
    .map((c) => `        typeof(${c})`)
    .join(",\n    ");
  const context = [
    "[global::System.Text.Json.Serialization.JsonSerializable(typeof(TokenResponse))]",
    "[global::System.Text.Json.Serialization.JsonSourceGenerationOptions(",
    "    DefaultIgnoreCondition = global::System.Text.Json.Serialization.JsonIgnoreCondition.WhenWritingNull,",
    "    GenerationMode = global::System.Text.Json.Serialization.JsonSourceGenerationMode.Metadata,",
    `    NumberHandling = global::System.Text.Json.Serialization.JsonNumberHandling.${JSON_NUMBER_HANDLING},`,
    "    Converters = new[]",
    "    {",
    converters,
    "    }",
    ")]",
    "internal partial class ClientCredentialsHookJsonContext : global::System.Text.Json.Serialization.JsonSerializerContext { }",
  ];
  return [...context, "", ...EXPIRES_IN_JSON_CONVERTER].join("\n    ");
}

const EXPIRES_IN_JSON_CONVERTER = [
  "internal sealed class ExpiresInJsonConverter : global::System.Text.Json.Serialization.JsonConverter<long?>",
  "{",
  "    public override long? Read(ref global::System.Text.Json.Utf8JsonReader reader, global::System.Type typeToConvert, global::System.Text.Json.JsonSerializerOptions options)",
  "    {",
  "        if (reader.TokenType == global::System.Text.Json.JsonTokenType.Number)",
  "        {",
  "            if (reader.TryGetInt64(out var seconds))",
  "            {",
  "                return seconds;",
  "            }",
  "            return reader.TryGetDecimal(out var exact) ? Truncate(exact) : Truncate(reader.GetDouble());",
  "        }",
  "        if (reader.TokenType == global::System.Text.Json.JsonTokenType.String)",
  "        {",
  "            var text = reader.GetString();",
  "            if (string.IsNullOrWhiteSpace(text))",
  "            {",
  "                return null;",
  "            }",
  "            if (long.TryParse(text, global::System.Globalization.NumberStyles.Integer, global::System.Globalization.CultureInfo.InvariantCulture, out var seconds))",
  "            {",
  "                return seconds;",
  "            }",
  "            if (decimal.TryParse(text, global::System.Globalization.NumberStyles.Float, global::System.Globalization.CultureInfo.InvariantCulture, out var exact))",
  "            {",
  "                return Truncate(exact);",
  "            }",
  "            if (double.TryParse(text, global::System.Globalization.NumberStyles.Float, global::System.Globalization.CultureInfo.InvariantCulture, out var approximate))",
  "            {",
  "                return Truncate(approximate);",
  "            }",
  "        }",
  '        throw new global::System.Text.Json.JsonException($"Cannot read expires_in from JSON {reader.TokenType}.");',
  "    }",
  "",
  "    public override void Write(global::System.Text.Json.Utf8JsonWriter writer, long? value, global::System.Text.Json.JsonSerializerOptions options)",
  "    {",
  "        if (value is long seconds)",
  "        {",
  "            writer.WriteNumberValue(seconds);",
  "        }",
  "        else",
  "        {",
  "            writer.WriteNullValue();",
  "        }",
  "    }",
  "",
  "    private static long Truncate(decimal seconds) => (long)decimal.Truncate(seconds);",
  "",
  "    private static long Truncate(double seconds) => checked((long)global::System.Math.Truncate(seconds));",
  "}",
];

unregisterTemplateFunc("templateClientCredentialsHookContext");
registerTemplateFunc(
  "templateClientCredentialsHookContext",
  templateClientCredentialsHookContextV2,
);
