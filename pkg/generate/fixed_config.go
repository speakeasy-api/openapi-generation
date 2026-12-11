package generate

import (
	"context"
	"encoding/json"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strings"

	"github.com/speakeasy-api/openapi-generation/v2/internal/types"
	"github.com/speakeasy-api/openapi-generation/v2/pkg/logging"
	config "github.com/speakeasy-api/sdk-gen-config"
	"go.yaml.in/yaml/v3"
)

const fixedGenerationKeyPrefix = "generation."

func splitFixedConfig(fixed map[string]any) (languageKeys []string, generation map[string]any) {
	generation = map[string]any{}
	for key, value := range fixed {
		if strings.Contains(key, ".") {
			generation[key] = value
		} else {
			languageKeys = append(languageKeys, key)
		}
	}
	slices.Sort(languageKeys)
	return languageKeys, generation
}

type userGenerationValue struct {
	value    reflect.Value
	absentAt int
}

func applyFixedGenerationConfig(ctx context.Context, target types.Target, generation *config.Generation, fixed map[string]any, genYAML []byte) (map[string]userGenerationValue, error) {
	if len(fixed) == 0 {
		return nil, nil
	}

	var raw map[string]any
	if len(genYAML) > 0 {
		if err := yaml.Unmarshal(genYAML, &raw); err != nil {
			return nil, fmt.Errorf("failed to read gen.yaml: %w", err)
		}
	}

	keys := slices.Sorted(maps.Keys(fixed))
	userValues := make(map[string]userGenerationValue, len(fixed))
	for _, key := range keys {
		userValue, err := lookupGenerationField(generation, key)
		if err != nil {
			return nil, fmt.Errorf("unsupported fixed config key %q: %w", key, err)
		}
		userValues[key] = userValue
	}

	for _, key := range keys {
		value := fixed[key]
		if err := setGenerationField(generation, key, value); err != nil {
			return nil, fmt.Errorf("unsupported fixed config key %q: %w", key, err)
		}

		if configured, ok := lookupPath(raw, key); ok && configured != nil && !sameValue(configured, value) {
			logging.From(ctx).Warn(fmt.Sprintf("%s: %s %s is not supported by the %s template. Using %s.", target.Target, key, jsonString(configured), target.Template, jsonString(value)))
		}
	}

	return userValues, nil
}

func withUserGenerationValues(generation config.Generation, userValues map[string]userGenerationValue) config.Generation {
	type absentSection struct {
		section reflect.Value
		depth   int
	}
	var absentSections []absentSection
	copied := map[uintptr]bool{}

	for _, key := range slices.Sorted(maps.Keys(userValues)) {
		userValue := userValues[key]
		field, err := generationField(reflect.ValueOf(&generation).Elem(), key, func(section reflect.Value, depth int) bool {
			if section.IsNil() {
				return false
			}
			if !copied[section.Pointer()] {
				section.Set(deepCopy(section))
				copied[section.Pointer()] = true
			}
			if depth == userValue.absentAt {
				absentSections = append(absentSections, absentSection{section: section, depth: depth})
			}
			return true
		})
		if err != nil || !field.IsValid() {
			continue
		}

		if userValue.value.IsValid() {
			field.Set(userValue.value)
		} else {
			field.SetZero()
		}
	}

	slices.SortStableFunc(absentSections, func(a, b absentSection) int { return b.depth - a.depth })
	for _, absent := range absentSections {
		if !absent.section.IsNil() && absent.section.Elem().IsZero() {
			absent.section.SetZero()
		}
	}

	return generation
}

func deepCopy(v reflect.Value) reflect.Value {
	switch v.Kind() {
	case reflect.Pointer:
		if v.IsNil() {
			return v
		}
		c := reflect.New(v.Type().Elem())
		c.Elem().Set(deepCopy(v.Elem()))
		return c
	case reflect.Interface:
		if v.IsNil() {
			return v
		}
		c := reflect.New(v.Type()).Elem()
		c.Set(deepCopy(v.Elem()))
		return c
	case reflect.Map:
		if v.IsNil() {
			return v
		}
		c := reflect.MakeMapWithSize(v.Type(), v.Len())
		for it := v.MapRange(); it.Next(); {
			c.SetMapIndex(it.Key(), deepCopy(it.Value()))
		}
		return c
	case reflect.Slice:
		if v.IsNil() {
			return v
		}
		c := reflect.MakeSlice(v.Type(), v.Len(), v.Len())
		for i := range v.Len() {
			c.Index(i).Set(deepCopy(v.Index(i)))
		}
		return c
	case reflect.Struct:
		c := reflect.New(v.Type()).Elem()
		c.Set(v)
		for i := range c.NumField() {
			if field := c.Field(i); field.CanSet() {
				field.Set(deepCopy(v.Field(i)))
			}
		}
		return c
	default:
		return v
	}
}

func lookupGenerationField(generation *config.Generation, key string) (userGenerationValue, error) {
	absentAt := -1
	field, err := generationField(reflect.ValueOf(generation).Elem(), key, func(section reflect.Value, depth int) bool {
		if section.IsNil() {
			absentAt = depth
			return false
		}
		return true
	})
	if err != nil || absentAt >= 0 {
		return userGenerationValue{absentAt: absentAt}, err
	}

	return userGenerationValue{value: reflect.ValueOf(field.Interface()), absentAt: absentAt}, nil
}

func setGenerationField(generation *config.Generation, key string, value any) error {
	field, err := generationField(reflect.ValueOf(generation).Elem(), key, func(section reflect.Value, _ int) bool {
		if section.IsNil() {
			section.Set(reflect.New(section.Type().Elem()))
		}
		return true
	})
	if err != nil {
		return err
	}

	v := reflect.ValueOf(value)
	switch {
	case !v.IsValid():
		return errors.New("value is null")
	case v.Type().AssignableTo(field.Type()):
		field.Set(v)
	case v.Kind() == reflect.String && field.Kind() == reflect.String,
		v.CanInt() && (field.CanInt() || field.CanFloat()),
		v.CanFloat() && field.CanFloat():
		field.Set(v.Convert(field.Type()))
	default:
		return fmt.Errorf("value %v cannot be assigned to %s", value, field.Type())
	}

	return nil
}

func generationField(generation reflect.Value, key string, enterSection func(section reflect.Value, depth int) bool) (reflect.Value, error) {
	if !strings.HasPrefix(key, fixedGenerationKeyPrefix) {
		return reflect.Value{}, fmt.Errorf("only %s keys are supported", fixedGenerationKeyPrefix)
	}

	field := generation
	path := "generation"
	for depth, name := range strings.Split(strings.TrimPrefix(key, fixedGenerationKeyPrefix), ".") {
		if name == "" {
			return reflect.Value{}, fmt.Errorf("%s has an empty key", path)
		}
		if field.Kind() == reflect.Pointer {
			if !enterSection(field, depth) {
				return reflect.Value{}, nil
			}
			field = field.Elem()
		}
		if field.Kind() != reflect.Struct {
			return reflect.Value{}, fmt.Errorf("%s is not a section", path)
		}
		next, ok := fieldByYAMLName(field, name)
		if !ok {
			return reflect.Value{}, fmt.Errorf("%s has no key %s", path, name)
		}
		field = next
		path += "." + name
	}

	return field, nil
}

func fieldByYAMLName(v reflect.Value, name string) (reflect.Value, bool) {
	for i := range v.NumField() {
		tagName, options, _ := strings.Cut(v.Type().Field(i).Tag.Get("yaml"), ",")
		if tagName == "" || tagName == "-" || slices.Contains(strings.Split(options, ","), "inline") {
			continue
		}
		if tagName == name && v.Type().Field(i).IsExported() {
			return v.Field(i), true
		}
	}
	return reflect.Value{}, false
}

func lookupPath(raw map[string]any, key string) (any, bool) {
	var current any = raw
	for _, name := range strings.Split(key, ".") {
		section, ok := current.(map[string]any)
		if !ok {
			return nil, false
		}
		if current, ok = section[name]; !ok {
			return nil, false
		}
	}
	return current, true
}

func sameValue(a, b any) bool {
	return jsonString(a) == jsonString(b)
}

func jsonString(v any) string {
	data, err := json.Marshal(v)
	if err != nil {
		return fmt.Sprint(v)
	}
	return string(data)
}
