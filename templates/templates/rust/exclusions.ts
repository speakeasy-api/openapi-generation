// @ts-ignore
function setupExclusions(_sdkClassName: string) {
  if (!accountHasFeatureAccess("sdkHooks")) {
    addIgnoreOverride("^src/hooks/[^/]+\\.rs$");
  }

  addUntrackedPattern("^src/hooks/registration\\.rs$");
}
