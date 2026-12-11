package features

import (
	"fmt"
	"slices"
	"strings"

	"golang.org/x/mod/semver"
)

// VersionsBehind returns, sorted, the features in base that derived does not
// declare or declares at a lower SemVer precedence. Both maps go from feature
// name to version.
func VersionsBehind(base, derived map[string]string) ([]string, error) {
	var behind []string

	for name, baseVersion := range base {
		derivedVersion, ok := derived[name]
		if !ok {
			behind = append(behind, name)
			continue
		}

		b, err := parseSemver(baseVersion)
		if err != nil {
			return nil, fmt.Errorf("feature %s: %w", name, err)
		}

		d, err := parseSemver(derivedVersion)
		if err != nil {
			return nil, fmt.Errorf("feature %s: %w", name, err)
		}

		if semver.Compare(d, b) < 0 {
			behind = append(behind, name)
		}
	}

	slices.Sort(behind)

	return behind, nil
}

// parseSemver accepts MAJOR.MINOR.PATCH with optional prerelease and build
// metadata, rejecting the vMAJOR and vMAJOR.MINOR shorthands golang.org/x/mod/semver allows.
func parseSemver(v string) (string, error) {
	prefixed := "v" + v
	if !semver.IsValid(prefixed) || strings.TrimSuffix(prefixed, semver.Build(prefixed)) != semver.Canonical(prefixed) {
		return "", fmt.Errorf("invalid semantic version %q", v)
	}

	return prefixed, nil
}
