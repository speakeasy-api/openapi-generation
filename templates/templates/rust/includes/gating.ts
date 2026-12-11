type RustFeatureGroup = {
  Feature: string;
  Module: string;
  FieldName: string;
  Content: string;
};

type RustModelItem = {
  Path: string;
  Module: string;
  Items: string[];
};

const rustReservedFeatureNames = new Set([
  "blocking",
  "bytes",
  "chrono",
  "default",
  "full",
  "jiff",
  "native-tls",
  "rustls",
  "stream",
  "time",
]);

const rustMaxFeatures = 250;

const rustModelPathPattern = /crate::models::(?:r#)?\w+::\w+/g;
const rustErrorDecoderPattern = /crate::errors::decode_\w+/g;

function getRustFeatureGroups(sdk: SDK): RustFeatureGroup[] {
  const subSDKs = (sdk.SubSDKs ?? []).filter((subSDK) => subSDK.Type?.Name);
  const gated = subSDKs.length > 0 && subSDKs.length <= rustMaxFeatures;
  if (subSDKs.length > rustMaxFeatures) {
    logger().Warn(
      `the SDK has ${subSDKs.length} operation groups, more than the ${rustMaxFeatures} Cargo features the rust target emits; every group is always compiled`,
    );
  }

  const takenFeatures = new Set<string>();
  const takenModules = new Set<string>();

  return subSDKs.map((subSDK) => {
    const snake = sanitizeFieldName(subSDK.FieldName).replace(/^r#/, "");

    let feature = snake.replace(/_/g, "-");
    if (rustReservedFeatureNames.has(feature)) {
      feature = `${feature}-api`;
    }
    for (let i = 2; takenFeatures.has(feature); i++) {
      feature = `${snake.replace(/_/g, "-")}-${i}`;
    }
    takenFeatures.add(feature);

    let moduleName = `${snake}_group`;
    for (let i = 2; takenModules.has(moduleName); i++) {
      moduleName = `${snake}_group_${i}`;
    }
    takenModules.add(moduleName);

    return {
      Feature: gated ? feature : "",
      Module: moduleName,
      FieldName: subSDK.FieldName,
      Content: [subSDK, ...collectRustSubSDKs(subSDK)]
        .map(templateRustSubSDK)
        .join("\n"),
    };
  });
}

function rustReferencedModels(code: string): Set<string> {
  const paths = new Set<string>(code.match(rustModelPathPattern) ?? []);

  const decoders = new Map(
    getRustErrorTypes().map((error) => [error.Decoder, error.Type]),
  );
  for (const match of code.match(rustErrorDecoderPattern) ?? []) {
    const type = decoders.get(match.replace("crate::errors::", ""));
    if (type) {
      paths.add(type);
    }
  }

  return paths;
}

function rustReachableModels(
  roots: Set<string>,
  edges: Map<string, Set<string>>,
): Set<string> {
  const reached = new Set<string>();
  const queue = Array.from(roots);

  while (queue.length > 0) {
    const path = queue.pop();
    if (reached.has(path)) {
      continue;
    }
    reached.add(path);
    for (const next of edges.get(path) ?? []) {
      queue.push(next);
    }
  }

  return reached;
}

function rustCfgAttribute(features: string[]): string {
  if (features.length === 0) {
    return "";
  }
  if (features.length === 1) {
    return `#[cfg(feature = ${rustStringLiteral(features[0])})]`;
  }

  return `#[cfg(any(${features
    .map((feature) => `feature = ${rustStringLiteral(feature)}`)
    .join(", ")}))]`;
}

function computeRustModelGates(
  groups: RustFeatureGroup[],
  alwaysCompiled: string,
  models: RustModelItem[],
): Map<string, string> {
  const gates = new Map<string, string>();
  if (!groups.some((group) => group.Feature)) {
    return gates;
  }

  const edges = new Map<string, Set<string>>();
  for (const model of models) {
    edges.set(model.Path, rustReferencedModels(model.Items.join("\n")));
  }

  const reachedByGroup = groups.map((group) =>
    rustReachableModels(rustReferencedModels(group.Content), edges),
  );
  const roots = rustReferencedModels(alwaysCompiled);
  const claimed = rustReachableModels(roots, edges);
  for (const reached of reachedByGroup) {
    for (const path of reached) {
      claimed.add(path);
    }
  }
  for (const model of models) {
    if (!claimed.has(model.Path)) {
      roots.add(model.Path);
    }
  }
  const always = rustReachableModels(roots, edges);

  const featuresByModel = new Map<string, string[]>();
  groups.forEach((group, i) => {
    for (const path of reachedByGroup[i]) {
      if (always.has(path)) {
        continue;
      }
      if (!featuresByModel.has(path)) {
        featuresByModel.set(path, []);
      }
      featuresByModel.get(path).push(group.Feature);
    }
  });

  for (const [path, features] of featuresByModel) {
    gates.set(path, rustCfgAttribute(features.sort()));
  }

  return gates;
}
