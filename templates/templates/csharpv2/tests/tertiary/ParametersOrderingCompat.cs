#nullable enable
using System.Threading.Tasks;
using No_Security.API;
using No_Security.API.Models.Operations;

public static partial class Compat
{
    public static Task<FlatParametersOrderingResponse> FlatParametersOrderingAsync(
        IParameters parameters,
        FlatParametersOrderingRequestBody requestBody,
        string requiredHeaderParam,
        bool requiredQueryParam
    ) => parameters.FlatParametersOrderingAsync(requestBody, requiredQueryParam, requiredHeaderParam);

    public static Task<FlatParametersOrderingResponse> FlatParametersOrderingAsync(
        IParameters parameters,
        FlatParametersOrderingRequestBody requestBody,
        string requiredHeaderParam,
        bool requiredQueryParam,
        string requiredPathParam,
        bool? optionalHeaderParam,
        long? optionalQueryParam
    ) => parameters.FlatParametersOrderingAsync(
        requestBody,
        requiredQueryParam,
        requiredHeaderParam,
        requiredPathParam,
        optionalQueryParam,
        optionalHeaderParam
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
        requiredPathParam,
        requestBody,
        optionalQueryParam,
        optionalHeaderParam
    );
}
