#nullable enable
using System.Threading.Tasks;
using Company.Product.Feature.Subnamespace;
using Company.Product.Feature.Subnamespace.Models.Operations;

public static partial class Compat
{
    public static Task<FlatParametersOrderingResponse> FlatParametersOrderingAsync(
        IParameters parameters,
        FlatParametersOrderingRequestBody requestBody,
        string requiredHeaderParam,
        bool requiredQueryParam
    ) => parameters.FlatParametersOrderingAsync(requiredQueryParam, requiredHeaderParam, requestBody);

    public static Task<FlatParametersOrderingResponse> FlatParametersOrderingAsync(
        IParameters parameters,
        FlatParametersOrderingRequestBody requestBody,
        string requiredHeaderParam,
        bool requiredQueryParam,
        string requiredPathParam,
        bool? optionalHeaderParam,
        long? optionalQueryParam
    ) => parameters.FlatParametersOrderingAsync(
        requiredQueryParam,
        requiredHeaderParam,
        requestBody,
        new()
        {
            RequiredPathParam = requiredPathParam,
            OptionalQueryParam = optionalQueryParam,
            OptionalHeaderParam = optionalHeaderParam,
        }
    );

    public static Task<FlatParametersOrderingUsingOptionalRequestBodyResponse> FlatParametersOrderingUsingOptionalRequestBodyAsync(
        IParameters parameters,
        string requiredHeaderParam,
        bool requiredQueryParam
    ) => parameters.FlatParametersOrderingUsingOptionalRequestBodyAsync(requiredQueryParam, requiredHeaderParam);

    public static Task<FlatParametersOrderingUsingOptionalRequestBodyResponse> FlatParametersOrderingUsingOptionalRequestBodyAsync(
        IParameters parameters,
        string requiredHeaderParam,
        bool requiredQueryParam,
        string requiredPathParam,
        FlatParametersOrderingUsingOptionalRequestBodyRequestBody? requestBody,
        bool? optionalHeaderParam,
        long? optionalQueryParam
    ) => parameters.FlatParametersOrderingUsingOptionalRequestBodyAsync(
        requiredQueryParam,
        requiredHeaderParam,
        new()
        {
            RequiredPathParam = requiredPathParam,
            OptionalQueryParam = optionalQueryParam,
            OptionalHeaderParam = optionalHeaderParam,
            Body = requestBody,
        }
    );
}
