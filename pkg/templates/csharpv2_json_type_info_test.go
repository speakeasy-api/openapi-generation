package templates

import (
	"testing"

	"github.com/dop251/goja"
	"github.com/stretchr/testify/require"
)

func loadCsharpV2JSONContext(t *testing.T, registrations string) *goja.Runtime {
	t.Helper()

	vm := loadTemplateScripts(t, "csharpv2/includes/v2/jsoncontext.ts")
	_, err := vm.RunString(`_jsonTypeInfoTypes = jsonTypeInfoTypesByName(` + registrations + `);`)
	require.NoError(t, err)
	return vm
}

func callString(t *testing.T, vm *goja.Runtime, function string, arg string) (string, error) {
	t.Helper()

	fn, ok := goja.AssertFunction(vm.Get(function))
	require.True(t, ok, "%s is not a function", function)
	result, err := fn(goja.Undefined(), vm.ToValue(arg))
	if err != nil {
		return "", err
	}
	return result.String(), nil
}

func TestCsharpV2RegisteredJSONTypeInfoType(t *testing.T) {
	t.Parallel()

	vm := loadCsharpV2JSONContext(t, `[
		{ Type: "global::Openapi.Models.Shared.Pet", Name: "SharedPet" },
		{ Type: "Openapi.Models.Shared.Pet", Name: "SharedPet" },
	]`)

	registered, err := callString(t, vm, "registeredJsonTypeInfoType", "SharedPet")
	require.NoError(t, err)
	require.Equal(t, "Openapi.Models.Shared.Pet", registered)

	_, err = callString(t, vm, "registeredJsonTypeInfoType", "SharedOwner")
	require.ErrorContains(t, err, "JsonTypeInfo SharedOwner is not registered in the JSON context")
}

func loadCsharpV2TypeInfoReferences(t *testing.T, callerScope string) *goja.Runtime {
	t.Helper()

	vm := loadTemplateScripts(t, "csharpv2/includes/v2/form.ts", "csharpv2/includes/v2/jsoncontext.ts")
	_, err := vm.RunString(`
		var context = { RecursiveComputed: ` + callerScope + ` };
		var callerScope = context.RecursiveComputed;
		var registrationWalks = [];
		getJsonContextBucketPrefix = () => "Shared";
		getJsonContextNamespace = () => "Openapi.Utils.Json";
		getModelNamespace = () => "Openapi.Models.Shared";
		getSDKNamespace = () => "Openapi";
		sanitizeClassName = (name) => name;
		collectJsonContextRegistrations = () => {
			registrationWalks.push(context.RecursiveComputed);
			context.RecursiveComputed.Imports = "System.Numerics";
			return [{ Type: "global::Openapi.Models.Shared.Pet", Name: "SharedPet" }];
		};
		function model(name) {
			return { Name: name, OutputLocation: "models/shared", Type: { toString: () => "class" } };
		}
	`)
	require.NoError(t, err)
	return vm
}

func TestCsharpV2JSONTypeInfoRefRegistration(t *testing.T) {
	t.Parallel()

	for name, callerScope := range map[string]string{
		"caller import scope": `{ Imports: "Openapi.Models.Shared" }`,
		"no caller scope":     `undefined`,
	} {
		t.Run(name, func(t *testing.T) {
			t.Parallel()

			vm := loadCsharpV2TypeInfoReferences(t, callerScope)

			ref, err := vm.RunString(`jsonTypeInfoRef(model("Pet"))`)
			require.NoError(t, err)
			require.Equal(t, "global::Openapi.Utils.Json.JsonOptions.GetTypeInfo<global::Openapi.Models.Shared.Pet>()", ref.String())

			_, err = vm.RunString(`jsonTypeInfoRef(model("Owner"))`)
			require.ErrorContains(t, err, "JsonTypeInfo SharedOwner is not registered in the JSON context")

			walks, err := vm.RunString(`registrationWalks.length === 2 && registrationWalks.every((walk) => walk !== callerScope)`)
			require.NoError(t, err)
			require.True(t, walks.ToBoolean(), "name allocation and registration each collect registrations once, outside the caller's import scope")

			restored, err := vm.RunString(`context.RecursiveComputed === callerScope &&
				(callerScope === undefined || callerScope.Imports === "Openapi.Models.Shared")`)
			require.NoError(t, err)
			require.True(t, restored.ToBoolean(), "the caller's import scope is restored unchanged")
		})
	}
}

func TestCsharpV2JSONTypeInfoNameConflict(t *testing.T) {
	t.Parallel()

	vm := loadTemplateScripts(t, "csharpv2/includes/v2/jsoncontext.ts")
	_, err := vm.RunString(`jsonTypeInfoTypesByName([
		{ Type: "Openapi.Models.Shared.Pet", Name: "SharedPet" },
		{ Type: "Openapi.Models.Operations.Pet", Name: "SharedPet" },
	]);`)
	require.ErrorContains(t, err, "JsonTypeInfo name SharedPet maps to both Openapi.Models.Shared.Pet and Openapi.Models.Operations.Pet")
}

func TestCsharpV2GlobalJSONContextType(t *testing.T) {
	t.Parallel()

	vm := loadCsharpV2JSONContext(t, `[]`)

	for input, want := range map[string]string{
		"Openapi.Models.Shared.Pet":                                                         "global::Openapi.Models.Shared.Pet",
		"global::Openapi.Models.Shared.Pet":                                                 "global::Openapi.Models.Shared.Pet",
		"System.Collections.Generic.List<global::System.DateTime?>":                         "global::System.Collections.Generic.List<global::System.DateTime?>",
		"System.Collections.Generic.Dictionary<string, global::System.Numerics.BigInteger>": "global::System.Collections.Generic.Dictionary<string, global::System.Numerics.BigInteger>",
		"System.Collections.Generic.List<global::NodaTime.LocalDate>":                       "global::System.Collections.Generic.List<global::NodaTime.LocalDate>",
		"System.Collections.Generic.IAsyncEnumerable<global::Openapi.Models.Shared.Pet>":    "global::System.Collections.Generic.IAsyncEnumerable<global::Openapi.Models.Shared.Pet>",
		"System.Collections.Generic.List<global::System.DateOnly>":                          "global::System.Collections.Generic.List<global::System.DateOnly>",
		"byte[]": "byte[]",
		"long?":  "long?",
	} {
		got, err := callString(t, vm, "globalJsonContextType", input)
		require.NoError(t, err, input)
		require.Equal(t, want, got, input)
	}

	_, err := callString(t, vm, "globalJsonContextType", "System.Collections.Generic.List<TimeOnly>")
	require.ErrorContains(t, err, "cannot qualify TimeOnly in JSON context type System.Collections.Generic.List<TimeOnly>")
}
